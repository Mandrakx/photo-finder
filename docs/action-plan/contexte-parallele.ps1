function Test-PlanPathOverlap([string]$Left, [string]$Right) {
    $comparison = [StringComparison]::OrdinalIgnoreCase
    $Left.Equals($Right, $comparison) -or
        $Left.StartsWith("$Right/", $comparison) -or
        $Right.StartsWith("$Left/", $comparison)
}

function Get-PlanParallelRules {
    $config = Join-Path $PSScriptRoot 'implementation-parallele.md'
    if (!(Test-Path -LiteralPath $config -PathType Leaf)) { return }
    $rows = [ordered]@{}
    $inside = $false
    foreach ($line in [IO.File]::ReadAllLines($config)) {
        if ($line -eq '## Lots exécutables par le lanceur') { $inside = $true; continue }
        if ($inside -and $line.StartsWith('## ')) { break }
        if (!$inside -or $line -notmatch '^\| U\d') { continue }
        if ($line -notmatch '^\| (U\d{2}\.\d+) \| (.+?) \| (.+?) \| (.+?) \|$') {
            throw "Ligne de lot parallèle invalide : $line"
        }
        $id = $Matches[1]
        $dependencies = @($Matches[2] -split ',\s*' | Where-Object { $_ -ne '-' })
        $resources = @($Matches[3] -split ',\s*' | Where-Object { $_ -ne '-' })
        $paths = @($Matches[4] -split ',\s*')
        if ($rows.Contains($id) -or ($dependencies -notmatch '^(?:U\d{2}\.\d+|[A-Z]+-\d{3})$') -or
            ($resources -notmatch '^[a-z][a-z0-9-]*$') -or
            ($paths -notmatch '^(?:\.?[a-zA-Z0-9_-][a-zA-Z0-9_.-]*/)+[a-zA-Z0-9_-][a-zA-Z0-9_.-]*$') -or
            ($paths -match '^(?:docs|target|\.git|\.worktrees)/')) {
            throw "Réservation parallèle invalide pour $id."
        }
        $rows[$id] = [pscustomobject]@{ Id=$id; Dependencies=$dependencies; Resources=$resources; Paths=$paths }
    }

    $criteria = [ordered]@{}
    foreach ($line in [IO.File]::ReadAllLines($plan)) {
        if ($line -match '^  - \[[ x]\] \*\*(U\d{2}\.\d+)\*\* (.+)$') {
            if ($criteria.Contains($Matches[1])) { throw "Critère dupliqué : $($Matches[1])." }
            $criteria[$Matches[1]] = $Matches[2]
        }
    }
    $tasks = @{}
    $implementation = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'implementation-plan.md'))
    foreach ($match in [regex]::Matches($implementation, '(?m)^### ([A-Z]+-\d{3})\r?\n\r?\n- \[([ x])\] [^\r\n]+ · ([A-Z_]+)\r?$')) {
        $tasks[$match.Groups[1].Value] = $true
    }
    foreach ($row in $rows.Values) {
        if (!$criteria.Contains($row.Id) -or
            ($row.Dependencies | Where-Object { !$criteria.Contains($_) -and !$tasks.ContainsKey($_) })) {
            throw "Critère parallèle inconnu pour $($row.Id)."
        }
    }

    @{ Rows=$rows; Criteria=$criteria }
}

function Get-PlanParallelBatch($Selection, $Pending, [int]$Limit) {
    $jalons = @($Pending | ForEach-Object { $_.Matches[0].Groups['id'].Value })
    if ($jalons[0] -eq 'U00') { $jalons = @('U00') }
    $rules = Get-PlanParallelRules
    if (!$rules) { return }
    $rows = $rules.Rows
    $batch = [Collections.Generic.List[object]]::new()
    $start = [array]::IndexOf($jalons, $Selection.jalon)
    if ($start -lt 0) { return }
    foreach ($jalon in ($jalons | Select-Object -Skip $start)) {
        $ordered = @(Get-PlanOrder $jalon | ForEach-Object Id)
        if ($jalon -eq $Selection.jalon) {
            if (!$Selection.critere) { continue }
            $first = [array]::IndexOf($ordered, $Selection.critere.Id)
            if ($first -lt 0) { continue }
            $ordered = @($ordered | Select-Object -Skip $first)
        }
        foreach ($id in $ordered) {
            if ($planState -and $planState.lots[$id].etat -eq 'reporte') { continue }
            if (!$rows.Contains($id)) { break } # Frontière séquentielle du jalon.
            $row = $rows[$id]
            if ($row.Dependencies | Where-Object { $_ -notin $Selection.valides }) { continue }
            $eligible = $true
            foreach ($other in $batch) {
                if ($row.Resources | Where-Object { $_ -in $other.Resources }) { $eligible = $false; break }
                foreach ($path in $row.Paths) {
                    if ($other.Paths | Where-Object { Test-PlanPathOverlap $path $_ }) { $eligible = $false; break }
                }
                if (!$eligible) { break }
            }
            if (!$eligible) { continue }
            $batch.Add([pscustomobject]@{
                Id=$id; Paths=$row.Paths; Resources=$row.Resources; Objective=$rules.Criteria[$id]
            })
            if ($batch.Count -eq $Limit) { return $batch }
        }
    }
    if ($batch.Count -gt 1) { $batch }
}

function Invoke-PlanGit([string]$Directory, [string[]]$Arguments) {
    $output = & git -C $Directory @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Git a échoué ($LASTEXITCODE) : $($Arguments -join ' ')." }
    $output
}

function Get-PlanCandidate($Proposal) {
    $report = if ([IO.File]::Exists($Proposal.rapport)) { [IO.File]::ReadAllText($Proposal.rapport) }
    if ([string]::IsNullOrWhiteSpace($report) -or
        $report -match '(?m)^(BLOCAGE_EXTERNE|DIAGNOSTIC_REQUIS)\s*$') {
        throw "Session incomplète. Consulter $($Proposal.rapport)."
    }
    if (Invoke-PlanGit $Proposal.worktree @('status','--porcelain','--untracked-files=all')) {
        throw 'Fichiers modifiés ou non suivis après le commit.'
    }
    $rev = (Invoke-PlanGit $Proposal.worktree @('rev-list','--parents','-n','1','HEAD')) -split ' '
    if ($rev.Count -ne 2 -or $rev[1] -ne $Proposal.base) { throw 'Un seul commit directement issu de la base est attendu.' }
    if ($Proposal.commit -and $rev[0] -ne $Proposal.commit) { throw 'Le commit de la proposition a changé.' }
    $paths = @(Invoke-PlanGit $Proposal.worktree @('-c','core.quotePath=false','diff','--name-only','--no-renames',$Proposal.base,$rev[0],'--'))
    if (!$paths.Count) { throw 'Commit sans changement.' }
    foreach ($path in $paths) {
        if (!($Proposal.chemins | Where-Object {
            $path.Equals($_, [StringComparison]::OrdinalIgnoreCase) -or
                $path.StartsWith("$_/", [StringComparison]::OrdinalIgnoreCase)
        })) { throw "Fichier hors réservation : $path." }
    }
    @{ Commit=$rev[0]; Paths=$paths }
}

function Restore-PlanProposals($Previous) {
    if ($Previous.propositions) { return $Previous.propositions }
    $proposals = [ordered]@{}
    if (!$Previous -or $Previous.Contains('propositions')) { return $proposals }
    $measurements = Join-Path $logs 'mesures.jsonl'
    if (!(Test-Path -LiteralPath $measurements)) { return $proposals }
    # Les anciennes versions ne publiaient pas le SHA complet dans l'état.
    $completed = @{}
    foreach ($line in [IO.File]::ReadLines($measurements)) {
        try { $measure = $line | ConvertFrom-Json -AsHashtable } catch { continue }
        if ($measure.phase -eq 'preparation' -and $measure.code -eq 0 -and $measure.statut -eq 'proposition') {
            $completed[$measure.session] = $measure.fin
        }
    }
    foreach ($lot in $Previous.lots.Values | Where-Object { $_.phase -eq 'preparation' -and $_.etat -in @('proposition','interrompu') }) {
        $session = [IO.Path]::GetFileNameWithoutExtension($lot.rapport)
        if (!$completed[$session]) { continue }
        $lot.commit = Invoke-PlanGit $repo @('rev-parse','--verify',"$($completed[$session])^{commit}")
        $proposals[$lot.id] = $lot
    }
    $proposals
}

function Get-PlanProposalDivergence([string]$Revision) {
    foreach ($base in @($planState.propositions.Values | ForEach-Object base | Select-Object -Unique)) {
        & git -C $repo merge-base --is-ancestor $base $Revision
        if ($LASTEXITCODE -eq 1) { return "La base $base n'est plus ancêtre de $Revision." }
        if ($LASTEXITCODE -ne 0) { throw "Impossible de comparer la base $base à $Revision." }
    }
}

function Get-PlanReviewCandidates($Selection, $Pending, [string]$Revision) {
    $rules = Get-PlanParallelRules
    $jalons = @($Pending | ForEach-Object { $_.Matches[0].Groups['id'].Value })
    $changes = @{}
    foreach ($proposal in @($planState.propositions.Values | Sort-Object { [DateTimeOffset]$_.echeance })) {
        $id = $proposal.id
        if ($id -in $Selection.valides) {
            [void]$planState.propositions.Remove($id)
            Set-PlanLot $id 'revue_integration' 'valide'
            continue
        }
        $reason = $null
        try {
            $rule = if ($rules) { $rules.Rows[$id] }
            if (!$rule -or $id.Split('.')[0] -notin $jalons -or $rules.Criteria[$id] -cne $proposal.objectif) {
                throw 'Le lot ou son objectif a changé dans le plan.'
            }
            if ($jalons[0] -eq 'U00' -and $id -notlike 'U00.*') { continue }
            if ($planState.lots[$id].etat -eq 'reporte') { continue }
            $missing = @($rule.Dependencies | Where-Object { $_ -notin $Selection.valides })
            if ($missing.Count) { throw "Prérequis à valider dans Git : $($missing -join ', ')." }
            if (Compare-Object @($proposal.chemins | Sort-Object) @($rule.Paths | Sort-Object)) {
                throw 'Les chemins réservés au lot ont changé.'
            }
            $candidate = Get-PlanCandidate $proposal
            if (!$changes.ContainsKey($proposal.base)) {
                $changes[$proposal.base] = @(Invoke-PlanGit $repo @('-c','core.quotePath=false','diff','--name-only','--no-renames',$proposal.base,$Revision,'--'))
            }
            $overlap = @($changes[$proposal.base] | Where-Object {
                $path = $_
                $proposal.chemins | Where-Object { Test-PlanPathOverlap $path $_ }
            })
            if ($overlap.Count) { throw "Chevauchement depuis $($proposal.base) : $($overlap -join ', ')." }
        } catch { $reason = $_.Exception.Message }
        if ($reason) {
            [void]$planState.propositions.Remove($id)
            Set-PlanLot $id 'revue_integration' 'ecarte' @{ erreur=$reason; worktree=$proposal.worktree; rapport=$proposal.rapport; commit=$proposal.commit }
            Write-Warning "$id · proposition écartée. $reason Worktree conservé : $($proposal.worktree)."
            continue
        }
        Set-PlanLot $id 'preparation' 'proposition' @{ base=$proposal.base; commit=$candidate.Commit; chemins=$proposal.chemins
            worktree=$proposal.worktree; rapport=$proposal.rapport }
        [pscustomobject]@{
            Id=$id
            Brief="$id · $($candidate.Commit) · dossiers/fichiers : $($candidate.Paths -join ', ') · base : $($proposal.base) · réservation : $($proposal.chemins -join ', ') · worktree : $($proposal.worktree) · rapport : $($proposal.rapport)"
        }
    }
}

function Add-PlanPreparationMeasure($Run, [string]$Base, [string]$Level, $Code) {
    $outPath = [IO.Path]::ChangeExtension($Run.Report, '.stdout.log')
    $status = $planState.lots[$Run.Lot.Id].etat
    $reportState = Get-ReportState $Run.Report
    $entry = [ordered]@{ session=[IO.Path]::GetFileNameWithoutExtension($Run.Report); phase='preparation'
        jalon=$Run.Lot.Id.Split('.')[0]; lot=$Run.Lot.Id; objectif=$Run.Lot.Objective
        depart=(& git -C $repo rev-parse --short $Base); fin=(& git -C $Run.Tree rev-parse --short HEAD)
        moteur=$Moteur; modele=$model; effort=$Level; code=$Code; rapport=$reportState; statut=$status; valides=@()
        usage=(Get-SessionEvents $outPath).usage }
    Add-Content -LiteralPath (Join-Path $logs 'mesures.jsonl') -Value ($entry | ConvertTo-Json -Compress -Depth 4)
    Add-Content -LiteralPath (Join-Path $logs 'sessions.log') -Encoding utf8 -Value "[$([DateTimeOffset]::UtcNow.ToString('o'))] $($Run.Lot.Id) · préparation terminée · $($engine.Nom) $model $Level · code $Code · rapport $reportState · statut $status · worktree $($Run.Tree)"
}

function Get-PlanParallelUnavailableReason {
    if (Invoke-PlanGit $repo @('status','--porcelain','--untracked-files=all')) {
        return 'checkout modifié'
    }
    if (Get-Content -LiteralPath (Join-Path $PSScriptRoot 'agent-coordination.md') |
        Where-Object { $_ -match '^\|.*\|\s*IN_PROGRESS\b' } | Select-Object -First 1) {
        return 'réservation active dans le registre'
    }
}

function Invoke-PlanParallelBatch($Batch, [string]$Level) {
    $unavailable = Get-PlanParallelUnavailableReason
    if ($unavailable) { throw "Préparation parallèle indisponible : $unavailable." }
    $base = Invoke-PlanGit $repo @('rev-parse','HEAD')
    $wave = [guid]::NewGuid().ToString('N').Substring(0,12)
    $runs = [Collections.Generic.List[object]]::new()
    try {
        foreach ($lot in $Batch) {
            if (Test-PlanStop) { throw "Arrêt demandé pendant la préparation de la vague. Worktrees conservés." }
            $name = "parallel-$($lot.Id.ToLowerInvariant())-$wave"
            $branch = "task/$name"
            $tree = Join-Path $repo ".worktrees/$name"
            Invoke-PlanGit $repo @('worktree','add','-b',$branch,$tree,$base) | Out-Null
            $report = Join-Path $logs "$name.md"
            $info = New-PlanStartInfo $tree $report $Level
            # Un dossier Cargo par emplacement de la vague : distinct entre préparations simultanées, réutilisé d'une vague à l'autre.
            $cargoDir = Join-Path $repo "target/parallele-$($runs.Count + 1)"
            $info.Environment['CARGO_TARGET_DIR'] = $cargoDir
            $info.Environment['CUDA_VISIBLE_DEVICES'] = '-1'
            $tracking = Join-Path $planState.historique "$name-controles"
            $info.Environment['PHOTO_FINDER_PLAN_CONTROLES'] = $tracking
            $info.Environment['PHOTO_FINDER_PLAN_ARRET'] = $stopFile
            $outPath = [IO.Path]::ChangeExtension($report, '.stdout.log')
            $errPath = [IO.Path]::ChangeExtension($report, '.stderr.log')
            $end = [DateTimeOffset]::UtcNow.AddMinutes(30)
            $mission = @"
Prépare une proposition isolée pour $($lot.Id), depuis $tree, base $base.
Résultat attendu : $($lot.Objective)
Chemins d'écriture réservés, par fichier ou sous-arbre : $($lot.Paths -join ', ').
Réservation valable jusqu'à $($end.ToString('u')). Priorité au résultat et à sa recette ciblée.
Respecte AGENTS.md. Aucun original ni dossier source ne doit être écrit. Utilise des données synthétiques ou copies isolées et un profil de recette local à ce worktree.
Les produits Cargo sont écrits dans $cargoDir (CARGO_TARGET_DIR). Cette vague est réservée aux contrôles CPU sans interface Windows au premier plan. Documente les recettes matérielles ou WebView qui doivent attendre A0.
Si un changement hors réservation est nécessaire, arrête et explique la dépendance dans le rapport. Ne change ni les fichiers de suivi ni d'autres worktrees. Aucun push, aucune intégration, aucune délégation ni lanceur imbriqué.
Après les tests ciblés, crée un seul commit identifié $($lot.Id) dans la branche $branch. Décris résultats, commandes, limites et effet sur l'intégrité des originaux dans le rapport. A0 effectuera la revue et l'intégration.
"@
            $run = [pscustomobject]@{
                Lot=$lot; Tree=$tree; Report=$report; Deadline=$end; Process=$null; Out=$null; Err=$null; Streams=$null; Tracking=$tracking
            }
            $runs.Add($run)
            Set-PlanLot $lot.Id 'preparation' 'reserve' @{ objectif=$lot.Objective; chemins=$lot.Paths
                base=$base; worktree=$tree; debut=[DateTimeOffset]::UtcNow.ToString('o'); echeance=$end.ToString('o')
                rapport=$report; stdout=$outPath; stderr=$errPath; controles=$tracking; commit=$null; erreur=$null }
            $run.Out = Open-PlanProcessLog $outPath
            $run.Err = Open-PlanProcessLog $errPath
            $run.Process = [Diagnostics.Process]::Start($info)
            $run.Streams = [Threading.Tasks.Task]::WhenAll(
                $run.Process.StandardOutput.BaseStream.CopyToAsync($run.Out),
                $run.Process.StandardError.BaseStream.CopyToAsync($run.Err)
            )
            $run.Process.StandardInput.WriteLine($mission)
            $run.Process.StandardInput.Close()
            Set-PlanLot $lot.Id 'preparation' 'en_cours'
            Write-Host "$($lot.Id) · préparation $Moteur démarrée · échéance $($end.ToLocalTime().ToString('HH:mm:ss')) · $(Format-PlanElapsed $clock.Elapsed) écoulées depuis le démarrage"
            Add-Content -LiteralPath (Join-Path $logs 'sessions.log') -Value "[$([DateTimeOffset]::UtcNow.ToString('o'))] $($lot.Id) · préparation $branch · base $base · échéance $end · chemins $($lot.Paths -join ', ') · stdout $outPath · stderr $errPath" -Encoding utf8
        }
        $heartbeat = [Diagnostics.Stopwatch]::StartNew()
        $pendingRuns = @($runs)
        while ($pendingRuns.Count) {
            if (Test-PlanStop) { throw "Arrêt demandé pendant la revue de la vague. Worktrees et journaux conservés." }
            foreach ($run in $pendingRuns) {
                if (Test-PlanStop) { throw "Arrêt demandé pendant la préparation de la vague. Worktrees et journaux conservés." }
                if (!$run.Process.HasExited -and [DateTimeOffset]::UtcNow -lt $run.Deadline) { continue }
                try {
                    if (!$run.Process.HasExited) {
                        $run.Process.Kill($true)
                        $run.Process.WaitForExit()
                        throw 'Budget de 30 min atteint.'
                    }
                    $run.Streams.GetAwaiter().GetResult() | Out-Null
                    # Fermer les journaux pour lire le rapport Claude depuis stdout.
                    $run.Out.Dispose(); $run.Err.Dispose()
                    Write-AgentReport ([IO.Path]::ChangeExtension($run.Report, '.stdout.log')) $run.Report
                    if ($run.Process.ExitCode -ne 0) { throw "Session incomplète. Consulter $($run.Report)." }
                    $proposal = @{ id=$run.Lot.Id; base=$base; chemins=$run.Lot.Paths; objectif=$run.Lot.Objective; echeance=$run.Deadline.ToString('o')
                        rapport=$run.Report; worktree=$run.Tree }
                    $proposal.commit = (Get-PlanCandidate $proposal).Commit
                    $planState.propositions[$run.Lot.Id] = $proposal
                    Set-PlanLot $run.Lot.Id 'preparation' 'proposition' @{ commit=$proposal.commit }
                    Write-Host "$($run.Lot.Id) · proposition prête pour la revue A0"
                } catch {
                    Set-PlanLot $run.Lot.Id 'preparation' 'ecarte' @{ erreur=$_.Exception.Message; code=$run.Process.ExitCode }
                    Write-Warning "$($run.Lot.Id) · proposition écartée. $_ Worktree conservé : $($run.Tree)."
                }
            }
            $pendingRuns = @($pendingRuns | Where-Object { $planState.lots[$_.Lot.Id].etat -eq 'en_cours' })
            if ($pendingRuns.Count -and $heartbeat.Elapsed.TotalSeconds -ge 30) {
                Publish-PlanState
                $states = foreach ($run in $runs) {
                    $status = switch ($planState.lots[$run.Lot.Id].etat) {
                        'proposition' { 'proposition prête' }
                        'ecarte' { 'proposition écartée' }
                        default { 'préparation en cours' }
                    }
                    "$($run.Lot.Id) $status"
                }
                Write-Host "$(Format-PlanElapsed $clock.Elapsed) écoulées depuis le démarrage · $($states -join ' · ') · total depuis le démarrage : $($planState.valides.Count) tâche(s) validée(s)"
                $heartbeat.Restart()
            }
            if ($pendingRuns.Count) { Start-Sleep -Milliseconds 250 }
        }
    } finally {
        foreach ($run in $runs) {
            if ($run.Process) {
                if (Test-PlanStop) {
                    try { Stop-TrackedPlanControls $run.Tracking }
                    catch { Set-PlanLot $run.Lot.Id 'preparation' 'en_cours' @{ erreurNettoyage=$_.Exception.Message } }
                }
                if (!$run.Process.HasExited) { $run.Process.Kill($true); $run.Process.WaitForExit() }
                $code = $run.Process.ExitCode
                $run.Process.Dispose()
            }
            if ($run.Out) { $run.Out.Dispose() }
            if ($run.Err) { $run.Err.Dispose() }
            # Mesurer après fermeture des journaux, sans masquer une erreur de la vague.
            if ($run.Process) {
                try { Add-PlanPreparationMeasure $run $base $Level $code }
                catch { Write-Warning "$($run.Lot.Id) · mesure de la préparation impossible. $_" }
            }
        }
    }
    $base
}
