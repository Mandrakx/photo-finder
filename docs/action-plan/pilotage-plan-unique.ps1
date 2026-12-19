function Open-PlanProcessLog([string]$Path) {
    # Laisser le lecteur suivre les petits événements du CLI pendant le lot.
    [IO.FileStream]::new($Path, 'Create', 'Write', 'Read', 1)
}

function Write-PlanJson([string]$Path, $Value) {
    [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($Path))
    $temporary = "$Path.$([guid]::NewGuid().ToString('N')).tmp"
    try {
        [IO.File]::WriteAllText($temporary, ($Value | ConvertTo-Json -Depth 16 -Compress))
        [IO.File]::Move($temporary, $Path, $true)
    } finally {
        [IO.File]::Delete($temporary)
    }
}

function Read-PlanJson([string]$Path) {
    if (![IO.File]::Exists($Path)) { return }
    $stream = [IO.File]::Open($Path, 'Open', 'Read', ([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    try {
        $reader = [IO.StreamReader]::new($stream)
        $reader.ReadToEnd() | ConvertFrom-Json -AsHashtable
    } finally { $stream.Dispose() }
}

function Get-PlanRequests {
    foreach ($file in (Get-ChildItem (Join-Path $logs 'demandes') -Filter '*.json' -File -ErrorAction SilentlyContinue | Sort-Object Name)) {
        $request = Read-PlanJson $file.FullName
        $request.decision = Read-PlanJson (Join-Path $logs "decisions/$($request.id).json")
        $request
    }
}

function Get-PlanCriteria([string[]]$Lines) {
    foreach ($line in $Lines) {
        if ($line -match '^  - \[([ x])\] \*\*(U\d{2}\.\d+)\*\* (.+)$') {
            [pscustomobject]@{ Id=$Matches[2]; Done=$Matches[1] -eq 'x'; Objective=$Matches[3] }
        }
    }
}

function Get-PlanDependencyRow([string]$Id) {
    $rulesPath = Join-Path $PSScriptRoot 'implementation-parallele.md'
    if (!(Test-Path -LiteralPath $rulesPath)) { return }
    Select-String -LiteralPath $rulesPath -Pattern "^\| $([regex]::Escape($Id)) \|" | Select-Object -First 1
}

function Get-PlanDependencies([string]$Id) {
    $rule = Get-PlanDependencyRow $Id
    if ($rule) { $rule.Line.Split('|')[2].Trim() -split ',\s*' | Where-Object { $_ -ne '-' } }
}

function Get-PlanTaskCards([string]$Revision) {
    $implementation = if ($Revision) {
        $encoding = [Console]::OutputEncoding
        try {
            [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
            (& git -C $repo show "${Revision}:docs/action-plan/implementation-plan.md") -join "`n"
            if ($LASTEXITCODE) { throw 'Fiches V1 intégrées indisponibles.' }
        } finally { [Console]::OutputEncoding = $encoding }
    } else { Get-Content -LiteralPath (Join-Path $PSScriptRoot 'implementation-plan.md') -Raw }
    $cards = @{}
    foreach ($section in [regex]::Matches([string]$implementation, '(?ms)^### ([A-Z]+-\d{3})\r?\n(.*?)(?=^#{1,3} |\z)')) {
        $id = $section.Groups[1].Value
        $body = $section.Groups[2].Value.Trim()
        $record = [regex]::Match($body, '(?m)^- \[([ x])\] \*\*(.+?)\*\* [^\r\n]+ ([A-Z_]+)\r?$')
        $status = $record.Groups[3].Value
        if (!$record.Success -or $cards.ContainsKey($id) -or ($record.Groups[1].Value -eq 'x') -ne ($status -eq 'DONE')) {
            throw "Fiche V1 invalide ou dupliquée : $id."
        }
        $prerequisites = [regex]::Match($body, '(?m)^  - Prérequis — ([^\r\n]+)')
        $dependencies = @([regex]::Matches($prerequisites.Groups[1].Value, '\[((?:V2-)?[A-Z]+-\d{3})\]') |
            ForEach-Object { $_.Groups[1].Value })
        $cards[$id] = [pscustomobject]@{
            Id=$id; Objective=$record.Groups[2].Value; Status=$status; Dependencies=$dependencies; Body=$body
        }
    }
    $cards
}

function Get-ValidatedTaskIds([string]$Revision) {
    (Get-PlanTaskCards $Revision).Values | Where-Object Status -eq 'DONE' | ForEach-Object Id
}

function Find-PlanPrerequisite([string[]]$Ids, $Cards, $Criteria, [string[]]$Validated, [string[]]$Unavailable,
        [Collections.Generic.HashSet[string]]$Visited) {
    foreach ($id in $Ids) {
        if ($id -in $Validated -or $id -in $Unavailable -or !$Visited.Add($id)) { continue }
        $card = $Cards[$id]
        $criterion = $Criteria[$id]
        if ($card -and $card.Status -in @('TODO','REVIEW')) { $dependencies = $card.Dependencies }
        elseif ($criterion) { $dependencies = @(Get-PlanDependencies $id) }
        else { continue }
        $missing = @($dependencies | Where-Object { $_ -notin $Validated })
        if (!$missing.Count) { return @{ fiche=$card; critere=$criterion } }
        $ready = Find-PlanPrerequisite $missing $Cards $Criteria $Validated $Unavailable $Visited
        if ($ready) { return $ready }
    }
}

function Get-PlanOrder([string]$Jalon) {
    $criteria = @(Get-PlanCriteria ([IO.File]::ReadAllLines($plan)) |
        Where-Object { !$_.Done -and $_.Id.StartsWith("$Jalon.") })
    $preferred = @()
    $done = @(Get-PlanCriteria ([IO.File]::ReadAllLines($plan)) | Where-Object Done).Id
    $done += @(Get-ValidatedTaskIds)
    foreach ($request in (Get-PlanRequests)) {
        if ($request.decision.etat -ne 'acceptee') { continue }
        if ($request.type -eq 'ajout' -and !$request.prioritaire) { continue }
        $ids = @($request.criteres | Where-Object { $_ -in $criteria.Id })
        $preferred = @($ids) + @($preferred | Where-Object { $_ -notin $ids })
    }
    $preferred = @(foreach ($criterion in $preferred) {
        $dependencies = @(Get-PlanDependencies $criterion)
        if (!($dependencies | Where-Object { $_ -notin $done })) { $criterion }
    })
    foreach ($id in @($preferred) + @($criteria.Id | Where-Object { $_ -notin $preferred })) {
        $criteria | Where-Object Id -eq $id
    }
}

function Publish-PlanState([string]$Event) {
    $planState.actualise = [DateTimeOffset]::UtcNow.ToString('o')
    if ($Event) {
        $record = @{ evenement=$Event; date=$planState.actualise; etat=$planState.etat
            lots=@($planState.lots.Values); erreur=$planState.erreur; revision=$planState.revision }
        $eventFile = "$([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfffffff'))-$([guid]::NewGuid().ToString('N')).json"
        Write-PlanJson (Join-Path $logs "executions/$($planState.id)/$eventFile") $record
    }
    Write-PlanJson (Join-Path $logs 'etat.json') $planState
}

function Set-PlanLot([string]$Id, [string]$Phase, [string]$Status, [hashtable]$Details = @{}) {
    if (!$planState.lots.Contains($Id)) { $planState.lots[$Id] = @{ id=$Id; debut=[DateTimeOffset]::UtcNow.ToString('o') } }
    $lot = $planState.lots[$Id]
    $lot.phase = $Phase
    $lot.etat = $Status
    foreach ($key in $Details.Keys) { $lot[$key] = $Details[$key] }
    Publish-PlanState "$Id $Phase $Status"
}

function Get-PlanStatus {
    $state = Read-PlanJson (Join-Path $logs 'etat.json')
    if (!$state) { $state = @{ version=1; etat='indetermine'; lots=@{} } }
    if ($state.etat -eq 'en_cours') {
        $process = Get-Process -Id $state.pid -ErrorAction SilentlyContinue
        try {
            $recent = ([DateTimeOffset]::UtcNow - [DateTimeOffset]$state.actualise).TotalSeconds -le 90
            if (!$process -or !$recent -or $process.StartTime.ToUniversalTime().Ticks -ne $state.demarragePid) {
                $state.etat = 'indetermine'
                $state.motif = "Dernier état publié par le lanceur. Vérifier les lots avant la reprise."
            } elseif (Test-Path -LiteralPath $stopFile) { $state.etat = 'arret_demande' }
            elseif (Test-Path -LiteralPath $pauseFile) { $state.etat = 'pause_demandee' }
        } catch { $state.etat = 'indetermine' }
    }
    $state.demandes = @(Get-PlanRequests)
    foreach ($lot in $state.lots.Values) {
        if (!$lot.controles) { continue }
        $lot.suiviControles = @(Get-ChildItem -LiteralPath $lot.controles -File -Filter '*.json' -ErrorAction SilentlyContinue |
            ForEach-Object { Read-PlanJson $_.FullName })
        foreach ($control in $lot.suiviControles) {
            if ($control.etat -ne 'en_cours') { continue }
            if ($state.etat -in @('arretee','erreur','terminee','en_attente')) { $control.etat = 'interrompu' }
            elseif ($state.etat -eq 'indetermine') { $control.etat = 'indetermine' }
            else { $lot.phase = 'controle' }
        }
    }
    $first = @(Get-Pending | Select-Object -First 1)
    $state.attente = @(if ($first.Count) {
        Get-PlanOrder $first[0].Matches[0].Groups['id'].Value | Where-Object {
            $state.lots[$_.Id].etat -notin @('reserve','en_cours','proposition')
        }
    })
    $state
}

function Stop-TrackedPlanControls([string]$Directory) {
    foreach ($file in (Get-ChildItem -LiteralPath $Directory -Filter '*.json' -File -ErrorAction SilentlyContinue)) {
        $control = Read-PlanJson $file.FullName
        if ($control.etat -ne 'en_cours' -or !$control.pid) { continue }
        $native = Get-Process -Id $control.pid -ErrorAction SilentlyContinue
        if (!$native) { continue }
        try {
            if ($native.StartTime.ToUniversalTime().Ticks -eq $control.demarragePid -and !$native.HasExited) {
                $native.Kill($true)
                if (!$native.WaitForExit(5000)) { throw "Contrôle toujours actif : $($control.pid)." }
            }
        } catch {
            if (!$native.HasExited) { throw }
        } finally { $native.Dispose() }
    }
}

function Submit-PlanRequest([string]$Path) {
    $request = Read-PlanJson $Path
    if (!$request -or $request.type -notin @('priorite','ajout')) { throw 'Type de demande attendu : priorite ou ajout.' }
    $ids = @($request.criteres)
    if (!$ids.Count -or ($ids -notmatch '^U(?:0[1-9]|1[0-2])\.\d+$') -or
        @($ids | Sort-Object -Unique).Count -ne $ids.Count) { throw 'Identifiants de critères invalides ou dupliqués.' }
    if ($request.type -eq 'ajout' -and ($ids.Count -ne 1 -or
        [string]::IsNullOrWhiteSpace($request.objectif) -or [string]::IsNullOrWhiteSpace($request.validation) -or
        !$request.ContainsKey('prerequis') -or !$request.ContainsKey('prioritaire'))) {
        throw 'Pour un ajout, renseigner un critère, objectif, validation, prerequis et prioritaire.'
    }
    $state = Get-PlanStatus
    $engaged = @()
    if ($state.etat -in @('en_cours','pause_demandee','arret_demande','indetermine')) {
        $engaged = @($ids | Where-Object { $_ -in $state.lots.Keys })
    }
    $known = @(Get-PlanCriteria ([IO.File]::ReadAllLines($plan)))
    $request.version = 1
    $request.date = [DateTimeOffset]::UtcNow.ToString('o')
    $request.id = "$([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfffffff'))-$([guid]::NewGuid().ToString('N'))"
    $request.engages = $engaged
    $request.existants = @($ids | Where-Object { $_ -in $known.Id })
    Write-PlanJson (Join-Path $logs "demandes/$($request.id).json") $request
    @{ id=$request.id; etat='recue'; date=$request.date } | ConvertTo-Json -Compress
}

function Submit-PlanReview([string]$Id, [string]$Decision, [string]$Reason) {
    if ($Id -notmatch '^\d{21}-[0-9a-f]{32}$' -or [string]::IsNullOrWhiteSpace($Reason)) { throw 'Identifiant et motif requis.' }
    $request = @(Get-PlanRequests | Where-Object id -eq $Id)
    if (!$request.Count -or $request[0].decision) { throw 'Demande inconnue ou déjà traitée.' }
    $reviewId = "$([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfffffff'))-$([guid]::NewGuid().ToString('N'))"
    Write-PlanJson (Join-Path $logs "avis/$Id/$reviewId.json") @{ etat=$Decision; motif=$Reason }
    "Avis A0 enregistré pour $Id. Application à la prochaine frontière."
}

function Invoke-PlanRequests {
    foreach ($request in (Get-PlanRequests)) {
        if ($request.decision) { continue }
        $file = Get-ChildItem (Join-Path $logs "avis/$($request.id)") -Filter '*.json' -File -ErrorAction SilentlyContinue |
            Sort-Object Name | Select-Object -First 1
        if (!$file -and !$request.engages.Count -and !($request.type -eq 'ajout' -and $request.existants.Count)) { break }
        $review = if ($file) { Read-PlanJson $file.FullName } else { @{ etat='refusee'; motif='' } }
        $ids = @($request.criteres)
        $invalid = if ($request.engages.Count -or ($ids | Where-Object { $_ -in $planState.lots.Keys -and $planState.lots[$_].etat -in @('reserve','en_cours','proposition') })) {
            'Critère déjà engagé. Soumettre une nouvelle demande après sa libération si nécessaire.'
        } elseif ($request.type -eq 'ajout' -and $request.existants.Count) { 'Identifiant déjà utilisé au dépôt.' }
        if (!$invalid -and $review.etat -eq 'acceptee') {
            $committed = & git -C $repo show HEAD:docs/action-plan/plan-action-unique.md
            if ($LASTEXITCODE) { throw 'Plan intégré indisponible pour la revue des demandes.' }
            $all = @(Get-PlanCriteria $committed)
            $open = @($all | Where-Object { !$_.Done })
            $validated = @($all | Where-Object Done).Id + @(Get-ValidatedTaskIds)
            $registry = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'agent-coordination.md')
            foreach ($criterion in $ids) {
                if ($criterion -notin $open.Id -or $registry -match "^\|\s*$( [regex]::Escape($criterion) )\s*\|.*\|\s*IN_PROGRESS\b") {
                    $invalid = "Critère absent du plan intégré, terminé ou réservé : $criterion."
                    break
                }
            }
            if (!$invalid -and $request.type -eq 'priorite') {
                foreach ($criterion in $ids) {
                    $missing = @(Get-PlanDependencies $criterion | Where-Object { $_ -notin $validated })
                    if ($missing.Count) {
                        $review.etat = 'differee'
                        $review.motif = "Prérequis de ${criterion} à valider : $($missing -join ', ')."
                        break
                    }
                }
            }
            if (!$invalid -and $request.type -eq 'ajout') {
                $marker = [regex]::Escape("Demande $($request.id)")
                $criterionId = [regex]::Escape($ids[0])
                if (-not ($committed -match "^  - \[ \] \*\*$criterionId\*\* .*?$marker")) {
                    $invalid = 'Inscription versionnée de la demande manquante.'
                }
                foreach ($dependency in $request.prerequis) {
                    if ($dependency -notin $validated) {
                        $invalid = "Prérequis de la nouvelle action non validé : $dependency."
                        break
                    }
                }
            }
        }
        if ($invalid) { $review.etat = 'refusee'; $review.motif = $invalid }
        $review.date = [DateTimeOffset]::UtcNow.ToString('o')
        $review.revision = (& git -C $repo rev-parse HEAD)
        Write-PlanJson (Join-Path $logs "decisions/$($request.id).json") $review
        Publish-PlanState "demande $($request.id) $($review.etat)"
    }
}
