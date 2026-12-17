#Requires -Version 7.0
# Recette locale sans Edgee ni appel au modèle. Git travaille dans un dépôt jetable.
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'reprise-implementation.ps1')
. (Join-Path $PSScriptRoot 'suivi-implementation.ps1')
$launcher = Join-Path $PSScriptRoot 'lancer-implementation.ps1'
function Assert-LaunchCondition($Condition, [string]$Message) {
    if (!$Condition) { throw $Message }
}
function Assert-LaunchFailure([scriptblock]$Action, [string]$Pattern) {
    try { & $Action | Out-Null } catch {
        if ($_.Exception.Message -notmatch $Pattern) { throw }
        return
    }
    throw "Échec attendu : $Pattern"
}
$preview = (& $launcher -Minutes 60 -Simulation) -join "`n"
foreach ($item in 'gpt-6.2-astra','model_reasoning_effort=medium','Réserve de 12 minutes','--approve-for-me','sandbox_workspace_write.writable_roots','Reprise après ID') {
    Assert-LaunchCondition ($preview.Contains($item)) "Simulation incomplète : $item"
}
$shortPreview = (& (Join-Path $PSScriptRoot 'lancer-priorites.ps1') -Apercu) -join "`n"
foreach ($prompt in $preview, $shortPreview) {
    Assert-LaunchCondition ($prompt.Contains('Audit des licences en pause')) 'Pause des licences absente.'
}
$fixture = Join-Path ([IO.Path]::GetTempPath()) ('photo-finder-lon-' + [guid]::NewGuid().ToString('N'))
$dir = New-Item -ItemType Directory -Path "$fixture/docs/action-plan"
$oldOutput = [Console]::OutputEncoding
Push-Location -LiteralPath $fixture
try {
    [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
    git init -q
    if ($LASTEXITCODE) { throw 'Création du dépôt impossible.' }
    git config --local user.name 'Recette LON'
    git config --local user.email 'recette@example.invalid'
    $todo = 'docs/action-plan/todo-priorites.md'
    $plan = 'docs/action-plan/implementation-plan.md'
    '# TODO' | Set-Content $todo
    "### OBJ-001`n`n- [ ] Objet · TODO`n### INT-015`n`n- [ ] Recherche · TODO" | Set-Content $plan
    git add -- $todo $plan
    git commit -q -m 'Initial'
    if ($LASTEXITCODE) { throw 'Commit de départ impossible.' }
    $initial = Get-ImplementationState
    $state = @{ Count=0; Messages=@() }
    $publish = { param($message) $state.Messages += $message }
    $fields = "MOTIF: vérifié`nTESTS: test local`nLIMITES: aucune`nSUITE: continuer"
    $session = {
        param($number, $previous, $base)
        $state.Count++
        $report = "session-$number.md"
        if ($number -eq 1) {
            @'
- [x] **OBJ-001-A** Recette
### Reprise après OBJ-001-A
- Fichiers — test
- Tests — test local réussi
- Limites — aucune
- Suite — OBJ-001-B
'@ | Add-Content $todo
            # La copie Windows est en CRLF, le blob Git en LF.
            $windowsTodo = (Get-Content $todo) -join "`r`n"
            [IO.File]::WriteAllText((Resolve-Path $todo).Path, $windowsTodo + "`r`n")
            git add -- $todo
            git commit -q -m 'OBJ-001-A Premier jalon'
            if ($LASTEXITCODE) { throw 'Commit de recette impossible.' }
            "STATUT: JALON_VALIDE`nJALON: OBJ-001-A`nCOMMIT: $(git rev-parse HEAD)`n$fields" | Set-Content $report
        } else {
            Assert-LaunchCondition ($number -eq 2 -and $previous -eq 'OBJ-001-A') 'Contexte précédent incorrect.'
            Assert-LaunchCondition ((Get-Content $todo -Raw).Contains('Suite — OBJ-001-B')) 'Reprise absente.'
            "STATUT: A_REPRENDRE`n$fields" | Set-Content $report
        }
        [pscustomobject]@{ Report=$report; Code=0 }
    }
    $code = Invoke-ImplementationLoop $session { $true } $publish 'V1'
    Assert-LaunchCondition ($code -eq 0 -and $state.Count -eq 2) 'Deux sessions attendues.'
    $after = Get-ImplementationState
    Assert-LaunchFailure { Test-ImplementationReport $after 'session-1.md' V1 } 'nouveau HEAD'
    Assert-LaunchFailure { Test-ImplementationReport $after 'absent.md' V1 } 'absent'
    "STATUT: BLOQUE`n$fields" | Set-Content 'stop.md'
    $stop = { [pscustomobject]@{ Report='stop.md'; Code=0 } }
    Assert-LaunchCondition ((Invoke-ImplementationLoop $stop { $true } $publish V1) -eq 2) 'Code BLOQUE'
    "STATUT: OBJECTIF_ATTEINT`n$fields" | Set-Content 'stop.md'
    Assert-LaunchFailure { Test-ImplementationReport $after 'stop.md' V1 } 'non validé'
    "STATUT: BLOQUE`nSTATUT: BLOQUE`n$fields" | Set-Content 'stop.md'
    Assert-LaunchFailure { Test-ImplementationReport $after 'stop.md' V1 } 'ambigu'
    $errorRun = { [pscustomobject]@{ Report='stop.md'; Code=17 } }
    Assert-LaunchCondition ((Invoke-ImplementationLoop $errorRun { $true } $publish V1) -eq 17) 'Code Edgee'
    Assert-LaunchCondition ((Invoke-ImplementationLoop { throw 'Session hors budget' } { $false } $publish V1) -eq 0) 'Budget'
    $valid = Get-Content $todo -Raw
    $valid.Replace('- Tests — test local réussi','- Tests — ') | Set-Content $todo
    Assert-LaunchFailure { Test-ImplementationReport $initial 'session-1.md' V1 } 'reprise'
    $valid | Set-Content $todo
    "### INT-015`n`n- [x] Recherche · DONE" | Set-Content $plan
    git add -- $plan
    git commit -q -m 'INT-015 Terminer'
    "STATUT: OBJECTIF_ATTEINT`n$fields" | Set-Content 'stop.md'
    Assert-LaunchCondition ((Invoke-ImplementationLoop $stop { $true } $publish INT-015) -eq 0) 'Objectif'
    $prior = Get-ImplementationState
    $null = New-Item -ItemType Directory -Path 'worker/semantic/notices'
    'Exemple' | Set-Content 'worker/semantic/notices/test.txt'
    git add -- worker/semantic/notices/test.txt
    git commit -q -m 'INT-015-C Exemple de notice'
    if ($LASTEXITCODE) { throw 'Commit de recette impossible.' }
    "STATUT: JALON_VALIDE`nJALON: INT-015-C`nCOMMIT: $(git rev-parse HEAD)`n$fields" | Set-Content 'audit.md'
    Assert-LaunchFailure { Test-ImplementationReport $prior 'audit.md' V1 } 'Audit des licences en pause'
    $null = New-Item -ItemType Directory -Path 'target/priorites'
    Copy-Item -LiteralPath $launcher -Destination $dir.FullName
    foreach ($file in 'reprise-implementation.ps1','suivi-implementation.ps1') {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot $file) -Destination $dir.FullName
    }
    $lock = [IO.File]::Open((Join-Path $fixture 'target/priorites/session.lock'),'CreateNew','ReadWrite','None')
    try {
        Assert-LaunchFailure { & ./docs/action-plan/lancer-implementation.ps1 -VerifierAcces } 'Verrou indisponible'
    } finally { $lock.Dispose() }
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $writer = [IO.StringWriter]::new()
    $terminal = [Console]::Out
    try {
        [Console]::SetOut($writer)
        $progress = [SuiviPhotoFinder]::new('Session 1', [TimeSpan]::FromMilliseconds(40), $timer)
        try {
            Start-Sleep -Milliseconds 160
            $progress.Publier('Session 2')
        } finally { $progress.Dispose() }
    } finally { [Console]::SetOut($terminal) }
    Assert-LaunchCondition ($writer.ToString().Contains('Point de progression — Session 1')) 'Progression silencieuse'
    Write-Output "Recette hors ligne réussie. Dépôt de test $fixture"
} finally {
    [Console]::OutputEncoding = $oldOutput
    Pop-Location
}
