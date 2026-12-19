#Requires -Version 7.2
[CmdletBinding(DefaultParameterSetName='Execution')]
param(
    [Parameter(ParameterSetName='Simulation')][switch]$Simulation,
    [Parameter(Mandatory,ParameterSetName='Pause')][switch]$Pause,
    [Parameter(Mandatory,ParameterSetName='Arret')][switch]$Arreter,
    [Parameter(Mandatory,ParameterSetName='Etat')][switch]$Etat,
    [Parameter(ParameterSetName='Etat')][switch]$Json,
    [Parameter(Mandatory,ParameterSetName='Demande')][string]$Demande,
    [Parameter(Mandatory,ParameterSetName='Avis')][string]$Avis,
    [Parameter(Mandatory,ParameterSetName='Avis')][ValidateSet('acceptee','differee','refusee')][string]$Decision,
    [Parameter(Mandatory,ParameterSetName='Avis')][string]$Motif,
    [Parameter(ParameterSetName='Execution')][switch]$Reprendre,
    [Parameter(ParameterSetName='Simulation')]
    [Parameter(ParameterSetName='Execution')][switch]$Parallele,
    [Parameter(ParameterSetName='Simulation')]
    [Parameter(ParameterSetName='Execution')][string]$RuntimeModeles,
    [ValidateSet('auto','low','medium','high')][string]$Effort = 'auto',
    [ValidateSet('codex','claude')][string]$Moteur = 'codex',
    [string]$Modele
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$OutputEncoding = [Text.UTF8Encoding]::new($false)
$clock = [Diagnostics.Stopwatch]::StartNew()
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$plan = Join-Path $PSScriptRoot 'plan-action-unique.md'

function Format-PlanElapsed([TimeSpan]$Elapsed) {
    '{0:00}:{1:00}:{2:00}' -f [Math]::Floor($Elapsed.TotalHours), $Elapsed.Minutes, $Elapsed.Seconds
}

function Get-Jalons {
    $rows = @(Select-String -LiteralPath $plan -Pattern '^- \[(?<etat>[ x])\] \*\*(?<id>U\d{2}) —')
    $ids = @($rows | ForEach-Object { $_.Matches[0].Groups['id'].Value })
    $standard = (1..12 | ForEach-Object { 'U{0:D2}' -f $_ }) -join ','
    if (($ids -join ',') -notin @($standard, "U00,$standard")) {
        throw 'Plan incomplet ou ordre des jalons invalide.'
    }
    $rows
}

function Get-Pending {
    Get-Jalons | Where-Object { $_.Matches[0].Groups['etat'].Value -eq ' ' }
}

function Get-CompletedActions {
    $rows = & git -C $repo show HEAD:docs/action-plan/agent-coordination.md
    if ($LASTEXITCODE -ne 0) { throw 'Impossible de lire le registre des actions intégrées.' }
    foreach ($row in $rows) {
        if ($row -match '^\|\s*(U\d{2}-[\w-]+)\s*\|.*\|\s*DONE\b[^|]*\|\s*$') { $Matches[1] }
    }
}

function Get-ValidatedResult([string]$Id) {
    if ($Id -notmatch '^U\d{2}$') {
        Get-ValidatedTaskIds 'HEAD' | Where-Object { $_ -eq $Id }
        return
    }
    $rows = & git -C $repo show HEAD:docs/action-plan/plan-action-unique.md
    if ($LASTEXITCODE -ne 0) { throw 'Impossible de lire les critères intégrés.' }
    $criteria = @($rows -match "^  - \[[ x]\] \*\*$Id\.\d+\*\*")
    if ($criteria.Count) {
        foreach ($row in $criteria) {
            if ($row -match "^  - \[x\] \*\*($Id\.\d+)\*\*") { $Matches[1] }
        }
    } else {
        Get-CompletedActions | Where-Object { $_ -like "$Id-*" }
    }
    # Sans « — » : la sortie de Git est décodée avec la page de code de la console.
    if ($rows -match "^- \[x\] \*\*$Id\b") { $Id }
}

function Get-ValidatedResults([string[]]$Ids) {
    foreach ($id in $Ids) { Get-ValidatedResult $id }
}

. (Join-Path $PSScriptRoot 'contexte-lot.ps1')
. (Join-Path $PSScriptRoot 'contexte-parallele.ps1')
$logs = Join-Path $repo 'target/plan-unique'
$modelRuntime = if ($RuntimeModeles) { $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($RuntimeModeles) }
    else { Join-Path $logs 'modeles-u06.2/worker-runtime' }

function Get-ModelPrerequisiteErrors([string]$LotId, [switch]$Rapide) {
    if ($LotId -ne 'U06.2') { return }
    if ((Split-Path $modelRuntime -Leaf) -ne 'worker-runtime') {
        'Le répertoire du runtime doit se nommer worker-runtime.'
        return
    }
    $models = [ordered]@{ scrfd = 'SCRFD (det_10g.onnx ou équivalent)'; arcface = 'ArcFace (w600k_r50.onnx ou équivalent)' }
    $manifestPath = Join-Path $modelRuntime 'modeles-recette.json'
    $errors = @(
        foreach ($kind in $models.Keys) {
            if (!(Test-Path -LiteralPath (Join-Path $modelRuntime "$kind/model.onnx") -PathType Leaf)) {
                "Modèle $($models[$kind]) absent : $kind/model.onnx."
            }
        }
        foreach ($file in 'python.exe','yunet/model.onnx','modeles-recette.json') {
            if (!(Test-Path -LiteralPath (Join-Path $modelRuntime $file) -PathType Leaf)) { "Fichier absent : $file." }
        }
    )
    if ($errors.Count) { return $errors }

    try { $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json -AsHashtable }
    catch { return "Manifeste illisible : $manifestPath. $($_.Exception.Message)" }
    $errors = @(
        foreach ($kind in $models.Keys) {
            $entry = if ($manifest -is [System.Collections.IDictionary]) { $manifest[$kind] }
            if ($entry -isnot [System.Collections.IDictionary] -or $entry.sha256 -isnot [string] -or
                $entry.sha256 -notmatch '^[0-9a-f]{64}$' -or $entry.provenance -isnot [string] -or
                [string]::IsNullOrWhiteSpace($entry.provenance) -or $entry.usage -isnot [string] -or
                [string]::IsNullOrWhiteSpace($entry.usage)) {
                "Entrée $kind incomplète dans modeles-recette.json (sha256, provenance, usage)."
                continue
            }
            if ($Rapide) {
                $modelPath = Join-Path $modelRuntime "$kind/model.onnx"
                if ((Get-Item -LiteralPath $modelPath).Length -le 0) { "Modèle $kind vide : $kind/model.onnx." }
                continue
            }
            $actual = (Get-FileHash -LiteralPath (Join-Path $modelRuntime "$kind/model.onnx") -ErrorAction Stop).Hash
            $fixture = Join-Path $repo "worker/faces/fixtures/${kind}_rgb_probe.onnx"
            if ((Test-Path -LiteralPath $fixture -PathType Leaf) -and $actual -eq (Get-FileHash -LiteralPath $fixture).Hash) {
                "Modèle $kind synthétique : un modèle entraîné est requis."
            } elseif ($actual -ne $entry.sha256) {
                "SHA-256 différent du manifeste pour $kind/model.onnx."
            }
        }
    )
    if ($errors.Count) { return $errors }

    if ($Rapide) { return }

    $probe = @'
import sys
from pathlib import Path
from types import SimpleNamespace

runtime = Path(sys.argv[1])
sys.path.insert(0, str(runtime / "worker"))
from PIL import Image, ImageDraw
from faces.stdio_scrfd import ScrfdDetector
from faces.stdio_arcface import ArcFaceEncoder, TEMPLATE

with Image.new("RGB", (112, 112), (63, 117, 153)) as image:
    ImageDraw.Draw(image).rectangle((25, 30, 82, 91), fill=(190, 132, 93))
    item = SimpleNamespace(input_ref="probe", item_id="probe")
    detector = ScrfdDetector(runtime / "scrfd/model.onnx", "probe", image)
    detector.infer_batch("scrfd", "", [item])
    points = [[x / 112, y / 112] for x, y in TEMPLATE]
    encoder = ArcFaceEncoder(runtime / "arcface/model.onnx", "probe", image, {"probe": points})
    result = encoder.infer_batch("arcface", "", [item])["probe"]
    if not isinstance(result, dict) or "embedding" not in result:
        raise ValueError("ArcFace doit produire 512 composantes finies et un vecteur non nul.")
'@
    $probeOutput = $probe | & (Join-Path $modelRuntime 'python.exe') -B - $modelRuntime 2>&1
    if ($LASTEXITCODE -ne 0) {
        "Vérification Python/OpenCV des modèles échouée (code $LASTEXITCODE). $($probeOutput -join ' ')"
    }
}

$pauseFile = Join-Path $logs 'pause'
$stopFile = Join-Path $logs 'arret'
. (Join-Path $PSScriptRoot 'pilotage-plan-unique.ps1')

function Show-StartupDiagnostics([string]$ModeName) {
    Write-Host "Contrôle rapide · mode $ModeName · moteur $Moteur · PowerShell $($PSVersionTable.PSVersion)"
    try {
        $branch = & git -C $repo branch --show-current 2>$null
        if ($LASTEXITCODE -eq 0) {
            if ($branch -eq 'main') { Write-Host '[OK] Branche main.' }
            else { Write-Host "[À VÉRIFIER] Branche '$branch' ; l’exécution du plan exige main." }
        } else { Write-Host '[À VÉRIFIER] Git ne permet pas de lire la branche.' }

        $changes = @(& git -C $repo status --porcelain --untracked-files=normal 2>$null)
        if ($LASTEXITCODE -eq 0) {
            if ($changes.Count) { Write-Host "[À VÉRIFIER] Checkout avec $($changes.Count) changement(s) ; les vagues parallèles exigent un checkout propre." }
            else { Write-Host '[OK] Checkout propre.' }
        } else { Write-Host '[À VÉRIFIER] État du checkout indisponible.' }
    } catch { Write-Host "[À VÉRIFIER] Contrôle Git incomplet : $($_.Exception.Message)" }

    $engine = @{
        codex = @{ Nom='Codex'; Exe='codex.exe'; Shim='codex.cmd'; Js='node_modules/@openai/codex/bin/codex.js'; Modele='gpt-6.2-sol' }
        claude = @{ Nom='Claude'; Exe='claude.exe'; Shim='claude.cmd'; Js='node_modules/@anthropic-ai/claude-code/cli.js'; Modele='claude-sonnet-5-5' }
    }[$Moteur]
    $cli = Get-Command $engine.Exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    $shim = if (!$cli) { Get-Command $engine.Shim -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1 }
    $entry = if ($shim) { Join-Path (Split-Path $shim.Source) $engine.Js }
    if ($cli -or ($entry -and (Test-Path -LiteralPath $entry) -and
            ((Test-Path -LiteralPath (Join-Path (Split-Path $shim.Source) 'node.exe')) -or
             (Get-Command node.exe -CommandType Application -ErrorAction SilentlyContinue)))) {
        Write-Host "[OK] Client $($engine.Nom) détecté. L’accès au compte et au modèle sera vérifié par le client au lancement."
    } else { Write-Host "[BLOQUANT POUR EXÉCUTION] Client $($engine.Nom) ou son installation Node introuvable." }

    $lockPath = Join-Path $repo 'target/priorites/session.lock'
    if (Test-Path -LiteralPath $lockPath -PathType Leaf) {
        try {
            $probeLock = [IO.File]::Open($lockPath, 'Open', 'Read', 'None')
            $probeLock.Dispose()
            Write-Host '[OK] Verrou libre (un fichier de verrou existe).'
        } catch [IO.IOException] { Write-Host '[BLOQUANT POUR EXÉCUTION] Une session détient le verrou du lanceur.' }
        catch { Write-Host "[À VÉRIFIER] État du verrou indisponible : $($_.Exception.Message)" }
    } else { Write-Host '[OK] Aucun verrou de session.' }
    if (Test-Path -LiteralPath $stopFile) { Write-Host "[BLOQUANT POUR EXÉCUTION] Un marqueur d'arrêt demande une inspection avant reprise." }
    elseif (Test-Path -LiteralPath $pauseFile) {
        if ($Reprendre) { Write-Host '[INFO] Une pause est enregistrée ; -Reprendre la retirera avant le prochain lot.' }
        else { Write-Host '[INFO] Une pause est enregistrée ; reprendre avec -Reprendre pour lancer un lot.' }
    }
    else { Write-Host '[OK] Aucun marqueur pause ou arrêt.' }

    try {
        $pending = @(Get-Pending)
        if (!$pending.Count) { Write-Host '[INFO] Tous les jalons du plan sont cochés.'; return }
        $id = $pending[0].Matches[0].Groups['id'].Value
        $brief = Get-LotBrief $id
        Write-Host "[INFO] Premier jalon ouvert : $id · $($brief.objectif)"
        if ($brief.id -eq 'U06.2') {
            $issues = @(Get-ModelPrerequisiteErrors $brief.id -Rapide)
            if ($issues.Count) {
                $issueSummary = [string]::Join(' ', [string[]]$issues)
                Write-Host "[BLOQUANT POUR U06.2] $issueSummary"
            }
            else { Write-Host "[INFO] Fichiers non vides et structure du manifeste U06.2 présents ; empreintes et sonde Python/OpenCV seront vérifiées avant le lot." }
        }
    } catch { Write-Host "[À VÉRIFIER] Lecture du prochain lot incomplète : $($_.Exception.Message)" }
}

try { Show-StartupDiagnostics $PSCmdlet.ParameterSetName }
catch { Write-Host "[À VÉRIFIER] Contrôle rapide interrompu sans bloquer le mode demandé : $($_.Exception.Message)" }

if ($Etat) {
    $snapshot = Get-PlanStatus
    if ($Json) { $snapshot | ConvertTo-Json -Depth 16 }
    else {
        "Lanceur : $($snapshot.etat) · $($snapshot.moteur) $($snapshot.modele) · $($snapshot.actualise) · $($snapshot.revision)"
        if ($snapshot.motif) { $snapshot.motif }
        foreach ($lot in $snapshot.lots.Values) {
            "$($lot.id) · $($lot.phase) · $($lot.etat) · $($lot.objectif) · $($lot.worktree)"
            if ($lot.motif) { "  $($lot.motif)" }
            if ($lot.debloque) { "  Prérequis de $($lot.debloque)" }
        }
        foreach ($item in $snapshot.attente) { "$($item.Id) · en attente · $($item.Objective)" }
        foreach ($request in $snapshot.demandes) {
            $status = if ($request.decision) { $request.decision.etat } else { 'recue' }
            "$($request.id) · $($request.type) · $status · $($request.decision.motif)"
        }
        if ($snapshot.erreur) { $snapshot.erreur | ConvertTo-Json -Depth 8 }
        if ($snapshot.historique) { "Historique : $($snapshot.historique)" }
    }
    return
}
if ($Demande) { Submit-PlanRequest ((Resolve-Path -LiteralPath $Demande).Path); return }
if ($Avis) { Submit-PlanReview $Avis $Decision $Motif; return }
if ($Arreter) {
    [void][IO.Directory]::CreateDirectory($logs)
    [IO.File]::WriteAllText($stopFile,"Arrêt demandé à $([DateTimeOffset]::UtcNow.ToString('o')). Vérifier les travaux interrompus avant reprise.")
    Write-Output 'Arrêt demandé. Les processus en cours vont être interrompus et les travaux conservés.'
    return
}
function Test-PlanStop { Test-Path -LiteralPath $stopFile }

function Find-PlanRunnableLot($Pending, [string]$Revision, [switch]$Simulation) {
    $committed = & git -C $repo show "${Revision}:docs/action-plan/plan-action-unique.md"
    if ($LASTEXITCODE) { throw 'Plan intégré indisponible pour vérifier les prérequis.' }
    $cards = Get-PlanTaskCards $Revision
    $criteriaById = @{}
    $validated = @(foreach ($criterion in (Get-PlanCriteria $committed)) {
        $criteriaById[$criterion.Id] = $criterion
        if ($criterion.Done) { $criterion.Id }
    }) + @($cards.Values | Where-Object Status -eq 'DONE' | ForEach-Object Id)
    $lots = if ($planState) { $planState.lots } else { @{} }
    $unavailable = @($lots.Values | Where-Object etat -eq 'reporte' | ForEach-Object id)
    $unavailable += @(foreach ($line in (Get-Content -LiteralPath (Join-Path $PSScriptRoot 'agent-coordination.md'))) {
        if ($line -match '^\|\s*([^|\s]+)\s*\|.*\|\s*IN_PROGRESS\b') { $Matches[1] }
    })
    $earlierWaiting = $false
    foreach ($row in $Pending) {
        $jalon = $row.Matches[0].Groups['id'].Value
        $criteria = @(Get-PlanOrder $jalon)
        if (!$criteria.Count) {
            # Un jalon déjà détaillé peut avoir besoin d'une session de clôture.
            if (!$earlierWaiting -and $jalon -notin $unavailable) {
                return @{ jalon=$jalon; critere=$null; valides=$validated }
            }
            $earlierWaiting = $true
            continue
        }
        foreach ($criterion in $criteria) {
            if ($criterion.Id -in $unavailable) { $earlierWaiting = $true; continue }
            if ($earlierWaiting -and !(Get-PlanDependencyRow $criterion.Id)) { continue }
            $missing = @(Get-PlanDependencies $criterion.Id | Where-Object { $_ -notin $validated })
            if (!$missing.Count) { return @{ jalon=$jalon; critere=$criterion; valides=$validated } }
            $reason = "Prérequis à valider dans Git : $($missing -join ', ')."
            if (!$Simulation -and $lots[$criterion.Id].motif -ne $reason) {
                Set-PlanLot $criterion.Id 'prerequis' 'en_attente' @{ objectif=$criterion.Objective; motif=$reason }
                Write-Warning "$($criterion.Id) · $reason"
            }
            $visited = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
            [void]$visited.Add($criterion.Id)
            $ready = Find-PlanPrerequisite $missing $cards $criteriaById $validated $unavailable $visited
            if ($ready) {
                $ready.jalon = if ($ready.critere) { ($ready.critere.Id -split '\.',2)[0] } else { $jalon }
                $ready.valides = $validated
                $ready.debloque = $criterion.Id
                return $ready
            }
            $earlierWaiting = $true
        }
    }
}

function Defer-PlanLot([string]$Reason) {
    Set-PlanLot $lotId $phase 'reporte' @{ objectif=$brief.objectif; motif=$Reason; code=$exitCode
        rapport=$report; stdout=$outPath; stderr=$errPath; debloque=$next.debloque }
    Write-Warning "$lotId · reporté pour cette exécution · $Reason"
}

if ($Pause) {
    [void][IO.Directory]::CreateDirectory($logs)
    [IO.File]::WriteAllText($pauseFile,'Pause demandée')
    Write-Output 'Pause enregistrée. Le lot en cours peut terminer.'
    return
}
if ($Simulation) {
    $pending = @(Get-Pending)
    $pending.Line
    if ($pending.Count) {
        $preview = Find-PlanRunnableLot $pending 'HEAD' -Simulation
        if (!$preview) {
            Write-Output 'Aucun lot disponible avec les prérequis connus.'
            return
        }
        $id = if ($preview.fiche) { $preview.fiche.Id } else { $preview.jalon }
        $brief = Get-LotBrief $id $preview.critere $preview.fiche
        if ($preview.debloque) {
            Write-Output "Mission de prérequis prioritaire : $($brief.id) · pour $($preview.debloque)"
        }
        if ($Parallele) {
            $batch = @(Get-PlanParallelBatch $preview $pending 3)
            if ($batch.Count) {
                Write-Output "Vague proposée (conditions Git et réservations vérifiées à l'exécution) :"
                foreach ($lot in $batch) { Write-Output ("  {0} · {1}" -f $lot.Id, ($lot.Paths -join ', ')) }
            } else { Write-Output 'Lot séquentiel : aucune vague compatible déclarée.' }
        }
        if ($brief.id -eq 'U06.2') {
            $issues = @(Get-ModelPrerequisiteErrors $brief.id)
            if ($issues.Count) { Write-Output "U06.2 bloqué · $modelRuntime"; $issues }
            else { Write-Output "U06.2 · modèles vérifiés dans $modelRuntime" }
        }
        $brief
    }
    return
}
if (!(Get-Pending)) { return }
# La mesure du progrès lit HEAD : elle n'a de sens que sur la branche où A0 intègre.
$branche = & git -C $repo branch --show-current
if ($branche -ne 'main') { throw "Lancer depuis le checkout de main (branche actuelle : '$branche')." }
$engine = @{
    codex = @{ Nom='Codex'; Exe='codex.exe'; Shim='codex.cmd'; Js='node_modules/@openai/codex/bin/codex.js'; Modele='gpt-6.2-sol' }
    claude = @{ Nom='Claude'; Exe='claude.exe'; Shim='claude.cmd'; Js='node_modules/@anthropic-ai/claude-code/cli.js'; Modele='claude-sonnet-5-5' }
}[$Moteur]
$cli = Get-Command $engine.Exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
$cliPrefix = @()
if ($cli) {
    $executable = $cli.Source
} else {
    # L’installation npm fournit un shim .cmd. Appeler son point d’entrée avec Node
    # conserve les arguments distincts et les trois flux redirigés du processus.
    $shim = Get-Command $engine.Shim -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    $entry = if ($shim) { Join-Path (Split-Path $shim.Source) $engine.Js }
    if (!$entry -or !(Test-Path -LiteralPath $entry)) {
        throw "Client $($engine.Nom) introuvable : $($engine.Exe) ou $($engine.Shim) avec $($engine.Js) attendu dans le PATH. Aucun autre moteur n'est utilisé à sa place."
    }
    $cliPrefix = @((Get-Item -LiteralPath $entry).FullName)
    $executable = Join-Path (Split-Path $shim.Source) 'node.exe'
    if (!(Test-Path -LiteralPath $executable)) {
        $executable = (Get-Command node.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
    }
}
$model = if ($Modele) { $Modele } else { $engine.Modele }
$niveau = if ($Effort -eq 'auto') { 'medium' } else { $Effort }
function New-PlanStartInfo([string]$Directory, [string]$Report, [string]$Level) {
    $info = [Diagnostics.ProcessStartInfo]::new($executable)
    $info.WorkingDirectory = $Directory
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.StandardInputEncoding = $OutputEncoding
    $info.Environment['PYTEST_ADDOPTS'] = ($env:PYTEST_ADDOPTS + ' -p no:cacheprovider').Trim()
    $arguments = if ($Moteur -eq 'claude') {
        # Le rapport est extrait de l'événement result par Write-AgentReport.
        @('-p','--output-format','stream-json','--verbose','--model',$model,'--effort',$Level,'--permission-mode','auto')
    } else {
        @('exec','--json','--model',$model,'-c','model_provider="openai"','-c',"model_reasoning_effort=`"$Level`"",
            '--approve-for-me','--cd',$Directory,'--output-last-message',$Report,'-')
    }
    foreach ($arg in ($cliPrefix + $arguments)) { $info.ArgumentList.Add($arg) }
    $info
}
$coord = Join-Path $repo 'target/priorites'
[void][IO.Directory]::CreateDirectory($logs)
[void][IO.Directory]::CreateDirectory($coord)
$lockPath = Join-Path $coord 'session.lock'
try { $lock = [IO.File]::Open($lockPath, 'OpenOrCreate', 'ReadWrite', 'None') }
catch [IO.IOException] { throw "Une autre exécution du lanceur détient le verrou $lockPath." }
$planState = $null
try {
    if (Test-PlanStop) { throw "Arrêt précédent ou demandé : vérifier les worktrees et intégrations interrompus, puis retirer explicitement $stopFile avant reprise." }
    $previousState = Read-PlanJson (Join-Path $logs 'etat.json')
    $proposals = Restore-PlanProposals $previousState
    $runId = [guid]::NewGuid().ToString('N')
    $planState = [ordered]@{ version=1; id=$runId; moteur=$Moteur; modele=$model; pid=$PID; demarragePid=(Get-Process -Id $PID).StartTime.ToUniversalTime().Ticks
        etat='en_cours'; revision=(& git -C $repo rev-parse HEAD); lots=[ordered]@{}; propositions=$proposals; valides=@(); erreur=$null
        historique=(Join-Path $logs "executions/$runId") }
    Publish-PlanState 'demarrage'
    if ($Reprendre -and (Test-Path -LiteralPath $pauseFile)) { Remove-Item -LiteralPath $pauseFile }
    $retry = 0
    $diagnostic = $false
    $nextMinute = 1
    $stagnations = 0
    $previousLot = $null
    $batchKey = $null
    $waveBase = $null
    while ($true) {
        if (Test-PlanStop) { throw "Arrêt demandé. Travaux conservés ; vérifier les worktrees avant reprise. Signal : $stopFile" }
        if (Test-Path -LiteralPath $pauseFile) { $planState.etat='en_pause'; Write-Output 'Plan en pause. Reprise avec -Reprendre.'; break }
        Invoke-PlanRequests
        $gitDir = & git -C $repo rev-parse --absolute-git-dir
        if ($LASTEXITCODE) { throw 'Répertoire Git indisponible.' }
        $operations = @('MERGE_HEAD','CHERRY_PICK_HEAD','REVERT_HEAD','rebase-merge','rebase-apply','sequencer' |
            Where-Object { Test-Path -LiteralPath (Join-Path $gitDir $_) })
        $unmerged = & git -C $repo ls-files -u
        if ($LASTEXITCODE) { throw "État de l’index Git indisponible." }
        $revision = & git -C $repo rev-parse HEAD
        if ($LASTEXITCODE) { throw 'Révision Git indisponible.' }
        $reviewPending = $waveBase -or $planState.propositions.Count
        $checkoutIssue = if ($operations.Count) { "Opération Git en cours ($($operations -join ', '))." }
            elseif ($unmerged) { "Conflits non résolus dans l’index Git." }
            elseif ($reviewPending) {
                if ((Invoke-PlanGit $repo @('branch','--show-current')) -ne 'main') { 'Le checkout principal ne pointe plus sur main.' }
                else {
                    $unavailable = Get-PlanParallelUnavailableReason
                    if ($unavailable) { "Revue suspendue ($unavailable)." }
                    else { Get-PlanProposalDivergence $revision }
                }
            }
        if ($checkoutIssue) {
            if (!$reviewPending) { throw "$checkoutIssue Examiner les travaux avant de reprendre." }
            $planState.etat = 'en_pause'
            $planState.motif = "$checkoutIssue Propositions conservées. Après vérification, relancer avec -Reprendre -Parallele."
            $planState.revision = $revision
            [IO.File]::WriteAllText($pauseFile, $planState.motif)
            Write-Warning $planState.motif
            break
        }
        $pending = @(Get-Pending)
        if (!$pending.Count) { break }
        $next = Find-PlanRunnableLot $pending $revision
        if (!$next) {
            if (!(Get-Pending)) { break }
            $planState.etat = 'en_attente'
            $waiting = @($planState.lots.Values | Where-Object { $_.etat -in @('reporte','en_attente') })
            $planState.motif = "Aucun lot disponible avec les prérequis connus. Lots en attente ou reportés : $($waiting.id -join ', ')."
            Write-Output $planState.motif
            break
        }
        $id = if ($next.fiche) { $next.fiche.Id } else { $next.jalon }
        $brief = Get-LotBrief $id $next.critere $next.fiche
        $lotId = $brief.id
        if ($next.debloque -and $lotId -ne $previousLot) {
            Write-Host "$lotId · mission de prérequis prioritaire · pour $($next.debloque)"
        }
        if ($lotId -ne $previousLot) {
            $retry = $stagnations = 0
            $diagnostic = $false
            if ($Effort -eq 'auto' -and (!$previousLot -or $id -ne ($previousLot -split '\.',2)[0] -or
                    $planState.lots[$previousLot].etat -eq 'reporte')) { $niveau = 'medium' }
            $previousLot = $lotId
        }
        $planState.revision = $brief.revision
        $phase = 'prerequis'
        $report = $outPath = $errPath = $exitCode = $null
        $issues = @(Get-ModelPrerequisiteErrors $lotId)
        if ($issues.Count) {
            Defer-PlanLot "Prérequis de $lotId non satisfaits dans $modelRuntime`n$($issues -join "`n")"
            continue
        }
        $modelBrief = ''
        if ($lotId -eq 'U06.2') {
            Write-Output "U06.2 · modèles vérifiés dans $modelRuntime"
            $modelBrief = "Runtime local des modèles U06.2 vérifié : $modelRuntime. Utilise des copies annotées adaptées aux poids entraînés."
        }
        $report = Join-Path $logs ("{0}-{1}-{2}.md" -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'), $PID, $id)
        $parallelBrief = ''
        $rejectedBrief = ''
        $batch = @()
        $parallelUnavailable = $null
        $tracked = @($id)
        if ($Parallele) {
            $candidates = @(if ($planState.propositions.Count) { Get-PlanReviewCandidates $next $pending $revision })
            if ($waveBase -and $waveBase -ne $revision) {
                Write-Host "main a avancé de $($waveBase.Substring(0,7)) à $($revision.Substring(0,7)) · $($candidates.Count) proposition(s) à revoir."
            }
            if (!$waveBase -and !$candidates.Count) { $batch = @(Get-PlanParallelBatch $next $pending 3) }
            if ($batch.Count) {
                $parallelUnavailable = Get-PlanParallelUnavailableReason
                if ($parallelUnavailable) { $batch = @() }
            }
            if ($batch.Count) {
                $key = "$revision $($batch.Id -join ' ')"
                if ($key -ne $batchKey) {
                    Write-Output ("Préparation en parallèle · {0}" -f ($batch.Id -join ', '))
                    $waveBase = Invoke-PlanParallelBatch $batch $niveau
                    $batchKey = $key
                    continue
                }
            }
            $rejected = @($planState.lots.Values | Where-Object etat -eq 'ecarte' |
                ForEach-Object { "$($_.id) · écartée : $($_.erreur) · worktree : $($_.worktree) · rapport : $($_.rapport)" })
            if ($rejected.Count) {
                $rejectedBrief = "Préparations écartées par le lanceur, branches et worktrees conservés. Ne les reprends qu'après revue complète :`n$($rejected -join "`n")"
            }
            if ($candidates.Count) {
                $tracked = @($tracked + @($candidates.Id | ForEach-Object { ($_ -split '\.', 2)[0] }) | Select-Object -Unique)
                $parallelBrief = @"
Préparations issues de la vague, contrôlées par le lanceur (un commit par worktree, fichiers réservés) :
$($candidates.Brief -join "`n")
Tu es seul à intégrer. Lis le diff et utilise le rapport comme preuve à vérifier. Juste avant chaque intégration, vérifie que main est propre, que la base de cette proposition est toujours ancêtre de HEAD et que les chemins réservés ne recoupent aucun changement entre la base et HEAD. Relis le critère, ses prérequis et le registre courants. Si un contrôle échoue, conserve le worktree et consigne le motif pour ce lot. Intègre les propositions indépendantes dans l'ordre fourni, une à la fois, avec la suite et la recette applicables. Si l'application du commit échoue, arrête cette intégration, conserve la branche et consigne le blocage. Coche seulement les résultats validés. Traite d’abord l’objectif courant s’il n’a pas de proposition recevable, puis poursuis la revue des autres lots. Les préparations issues d’autres jalons gardent leurs propres critères et preuves.
"@
            }
            if ($reviewPending -and ((Invoke-PlanGit $repo @('rev-parse','HEAD')) -ne $revision -or
                (Invoke-PlanGit $repo @('status','--porcelain','--untracked-files=all')))) {
                continue
            }
        }
        if (Test-PlanStop) { throw "Arrêt demandé avant la session A0. Travaux et journaux conservés : $logs" }
        if (Test-Path -LiteralPath $pauseFile) { continue }
        $before = @(Get-ValidatedResults $tracked)
        $phase = if ($next.fiche) { 'prerequis_v1' } elseif ($parallelBrief) { 'revue_integration' } else { 'realisation_integration' }
        foreach ($proposal in $planState.lots.Values | Where-Object etat -eq 'proposition') {
            $proposal.phase = 'revue_integration'
            $proposal.etat = 'en_cours'
        }
        $prerequisiteBrief = if ($next.debloque) {
            "Cette mission est le prérequis $lotId du lot $($next.debloque). Pour cet objectif prioritaire, livre le prérequis. La recette du lot dépendant garde sa propre session."
        }
        if ($next.fiche) {
            $prerequisiteBrief += " Pour valider $lotId, consigne les preuves dans docs/action-plan/implementation-plan.md, coche la fiche en DONE et actualise le compteur V1 après revue. Intègre le suivi et les preuves sur main."
        }
        $mission = @"
Tu es A0. Livre le résultat observable ci-dessous en une session, de la modification aux tests et à l’intégration locale sur main. Respecte AGENTS.md, les prérequis, le budget et les réservations. Reprends le worktree existant. Sources photo strictement en lecture seule. Pas de lanceur imbriqué.
Objectif courant (prioritaire sur les anciennes passations) : $($brief.objectif)
$prerequisiteBrief
Prérequis des fiches citées : $($brief.prerequis)
$modelBrief
Révision : $($brief.revision)
Dernières preuves du jalon : $($brief.preuves)
Réservations actives : $($brief.reservations)
Dernière passation : $($brief.passation)
$parallelBrief
$rejectedBrief
Consulte les sections utiles du plan, des dépendances et des exigences. Groupe les modifications et mesures du même résultat. Utilise "$PSScriptRoot/controler-lot.ps1" pour exécuter les commandes de test depuis le checkout concerné (-Phase Cible, Integration ou Recette, -Commande et -Arguments). Pendant le développement, cible le comportement changé et corrige les tests rouges ici. À l’intégration, exécute une fois la suite applicable et la recette explicite, y compris les tests ignorés requis. Si les entrées externes et l’environnement sont entièrement identifiés, passe leur signature à -ContexteStable. Utilise -Rejouer pour les répétitions exigées. Lis le détail du journal seulement si nécessaire.
Intègre le produit et les preuves, consigne SHA, résultat, limites et point de reprise dans le plan et libère la réservation. Coche seulement après validation. Rapport bref. Si un prérequis externe empêche tout progrès utile sur ce lot, termine avec BLOCAGE_EXTERNE sur une ligne puis la preuve du blocage et sa condition de reprise. Si une action locale autorisée peut lever l'obstacle, exécute-la dans le lot. Termine les parties indépendantes et consigne les limites de validation. Le lanceur peut poursuivre les autres lots déclarés disponibles. Si une correction ciblée échoue encore et qu’un diagnostic complexe est nécessaire, termine avec DIAGNOSTIC_REQUIS sur une ligne puis le test, le diff et les hypothèses éliminées. Pour le prochain lot du même jalon, indique EFFORT_SUIVANT=low sur une ligne seulement pour une modification locale bornée avec test connu, ou EFFORT_SUIVANT=medium pour les changements transversaux.
"@
        $startInfo = New-PlanStartInfo $repo $report $niveau
        $process = $null
        $outPath = [IO.Path]::ChangeExtension($report, '.stdout.log')
        $errPath = [IO.Path]::ChangeExtension($report, '.stderr.log')
        $controlTracking = Join-Path $planState.historique "$([IO.Path]::GetFileNameWithoutExtension($report))-controles"
        $startInfo.Environment['PHOTO_FINDER_PLAN_CONTROLES'] = $controlTracking
        $startInfo.Environment['PHOTO_FINDER_PLAN_ARRET'] = $stopFile
        $preparation = if ($parallelBrief -and $lotId -in $candidates.Id) { $planState.propositions[$lotId] }
        $waveBase = $null
        $planState.erreur = $null
        Set-PlanLot $lotId $phase 'en_cours' @{ objectif=$brief.objectif; base=$brief.revision; worktree=$repo
            chemins=@(); reservations=$brief.reservations; rapport=$report; stdout=$outPath; stderr=$errPath
            controles=$controlTracking; preparation=$preparation; motif=$null; debloque=$next.debloque }
        $outputLog = $errorLog = $null
        try {
            $outputLog = Open-PlanProcessLog $outPath
            $errorLog = Open-PlanProcessLog $errPath
            $process = [Diagnostics.Process]::Start($startInfo)
            $stdout = $process.StandardOutput.BaseStream.CopyToAsync($outputLog)
            $stderr = $process.StandardError.BaseStream.CopyToAsync($errorLog)
            $process.StandardInput.WriteLine($mission)
            $process.StandardInput.Close()
            $mode = if ($parallelBrief) { 'revue des propositions' }
                elseif ($parallelUnavailable) { "mode séquentiel, $parallelUnavailable" }
                elseif ($Parallele -and !$batch.Count) { 'mode séquentiel, moins de deux lots compatibles' }
                elseif ($Parallele) { 'mode séquentiel, aucune proposition recevable' }
                else { 'mode séquentiel' }
            Write-Host "$lotId · session $Moteur démarrée · $mode · total depuis le démarrage : $($planState.valides.Count) tâche(s) validée(s) · $(Format-PlanElapsed $clock.Elapsed) écoulées depuis le démarrage"
            do {
                if (Test-PlanStop) { throw "Arrêt demandé pendant $id. Travaux et journaux conservés : $report" }
                $waitMs = [Math]::Min(1000, [Math]::Max(0, $nextMinute * 60000 - $clock.ElapsedMilliseconds))
                $exited = $process.WaitForExit([int]$waitMs)
                if ($clock.Elapsed.TotalMinutes -ge $nextMinute) {
                    $elapsed = $clock.Elapsed
                    $done = @(Get-ValidatedResults $tracked | Where-Object { $_ -notin $before })
                    $total = @($planState.valides + $done | Sort-Object -Unique).Count
                    Write-Output "$(Format-PlanElapsed $elapsed) écoulées depuis le démarrage · $lotId en cours · total depuis le démarrage : $total tâche(s) validée(s)"
                    $nextMinute = [Math]::Floor($clock.Elapsed.TotalMinutes) + 1
                    Publish-PlanState
                }
            } until ($exited)
            # Le processus peut finir pendant une demande d’arrêt.
            if (Test-PlanStop) { throw "Arrêt demandé à la fin de $lotId. Travaux et journaux conservés : $report" }
            [Threading.Tasks.Task]::WhenAll($stdout, $stderr).GetAwaiter().GetResult() | Out-Null
            $exitCode = $process.ExitCode
        } finally {
            if ($process) {
                try { if (Test-PlanStop) { Stop-TrackedPlanControls $controlTracking } }
                finally {
                    if (!$process.HasExited) { $process.Kill($true); $process.WaitForExit() }
                    $process.Dispose()
                }
            }
            if ($outputLog) { $outputLog.Dispose() }
            if ($errorLog) { $errorLog.Dispose() }
        }
        Write-AgentReport $outPath $report
        $reportState = Get-ReportState $report
        $summary = "$id · $($engine.Nom) $model $niveau · code $exitCode · rapport $reportState ($report) · stdout $outPath · stderr $errPath"
        Add-Content -LiteralPath (Join-Path $logs 'sessions.log') -Value "[$([DateTimeOffset]::UtcNow.ToString('o'))] $summary" -Encoding utf8
        $events = Get-SessionEvents $outPath
        $after = @(Get-ValidatedResults $tracked)
        $newResults = @($after | Where-Object { $_ -notin $before })
        $entry = [ordered]@{ session=[IO.Path]::GetFileNameWithoutExtension($report); phase=$phase; jalon=$next.jalon; lot=$lotId; debloque=$next.debloque
            objectif=$brief.objectif; depart=$brief.revision; fin=(& git -C $repo rev-parse --short HEAD)
            moteur=$Moteur; modele=$model; effort=$niveau; code=$exitCode; rapport=$reportState; valides=$newResults
            usage=$events.usage }
        Add-Content -LiteralPath (Join-Path $logs 'mesures.jsonl') -Value ($entry | ConvertTo-Json -Compress -Depth 4)
        $planState.revision = $entry.fin
        $planState.valides = @($planState.valides + $newResults | Sort-Object -Unique)
        foreach ($validated in $newResults) { [void]$planState.propositions.Remove($validated) }
        foreach ($finished in @($planState.lots.Values | Where-Object etat -eq 'en_cours')) {
            $finished.etat = if ($finished.id -in $newResults) { 'valide' } else { 'non_valide' }
        }
        Publish-PlanState 'session terminee'
        if ($exitCode -ne 0) {
            $reason = if ($events.erreur) { $events.erreur } else { (Get-Content -LiteralPath $errPath -Tail 8) -join ' ' }
            if ($retry -eq 0 -and $reason -match '(?i)\b(429|502|503|504|529)\b|overloaded|connection reset|stream disconnected|temporarily unavailable') {
                $retry++
                $planState.erreur = @{lot=$lotId; phase=$phase; code=$exitCode; motif=$reason; decision='relance'; stdout=$outPath; stderr=$errPath; rapport=$report}
                Publish-PlanState 'incident transitoire'
                Write-Warning "$summary · incident transitoire, une nouvelle tentative"
                Start-Sleep -Seconds 2
                continue
            }
            throw "$summary · $reason"
        }
        Write-Output $summary
        if ($newResults.Count) {
            foreach ($validated in $newResults) { Write-Host "Tâche terminée et intégrée : $validated" }
            Write-Host "Total depuis le démarrage : $($planState.valides.Count) tâche(s) validée(s)"
        } else {
            Write-Host "Session terminée pour $lotId ; aucun nouveau résultat n’est validé dans Git."
        }
        $retry = 0
        if ($reportState -ne 'présent') {
            $reason = "Passation manquante. Voir $outPath et $errPath."
            if ($lotId -in $newResults) { Write-Warning "$lotId · $reason" }
            else { Defer-PlanLot $reason }
            continue
        }
        $result = Get-Content -LiteralPath $report -Raw
        $blocked = [regex]::Match($result, '(?m)^BLOCAGE_EXTERNE[^\S\r\n]*\r?$(?:\s*([^\r\n]+))?')
        if ($blocked.Success) {
            $cause = $blocked.Groups[1].Value.Trim()
            if ($lotId -notin $newResults) { Defer-PlanLot "Blocage signalé. $cause Voir $report." }
            continue
        }
        if ($result -match '(?m)^DIAGNOSTIC_REQUIS\s*$') {
            if ($diagnostic -or $Effort -ne 'auto') {
                if ($lotId -notin $newResults) { Defer-PlanLot "Diagnostic à reprendre. Voir $report." }
                continue
            }
            $diagnostic = $true
            $niveau = 'high'
            continue
        }
        $diagnostic = $false
        if ($Effort -eq 'auto') {
            $niveau = if ($result -match '(?m)^EFFORT_SUIVANT=low\s*$') { 'low' } else { 'medium' }
        }
        if ($newResults.Count) {
            $stagnations = 0
        } elseif (++$stagnations -ge 3) {
            Defer-PlanLot "Trois sessions sans nouveau résultat validé. Voir $report."
        }
    }
    if ($planState.etat -eq 'en_cours') { $planState.etat = 'terminee' }
} catch {
    if ($planState) {
        $planState.etat = if (Test-PlanStop) { 'arretee' } else { 'erreur' }
        $planState.erreur = @{motif=$_.Exception.Message; lot=$lotId; phase=$phase; code=$exitCode; decision=$planState.etat
            stdout=$outPath; stderr=$errPath; rapport=$report; date=[DateTimeOffset]::UtcNow.ToString('o')}
        foreach ($interrupted in $planState.lots.Values | Where-Object { $_.etat -in @('en_cours','reserve','proposition') }) {
            $interrupted.etat = 'interrompu'
        }
    }
    throw
} finally {
    try { if ($planState) { Publish-PlanState 'sortie' } }
    finally { $lock.Dispose() }
}
