#Requires -Version 7.0
# Recette locale du lanceur Claude sans appel au modèle. Git travaille dans un dépôt jetable.
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'reprise-implementation.ps1')
. (Join-Path $PSScriptRoot 'reprise-claude.ps1')
function Assert-Wave($Condition, [string]$Message) { if (!$Condition) { throw $Message } }
function Assert-WaveFailure([scriptblock]$Action, [string]$Pattern) {
    try { & $Action | Out-Null } catch {
        if ($_.Exception.Message -notmatch $Pattern) { throw }
        return
    }
    throw "Échec attendu : $Pattern"
}
$preview = (& (Join-Path $PSScriptRoot 'lancer-implementation-claude.ps1') -Minutes 120 -Simulation) -join "`n"
foreach ($item in 'claude -p','--permission-mode auto','--model claude-sonnet-5-5','--effort medium','effort medium)','Bash(git push*)','## Vagues parallèles',
    'Critères de sortie','Audit des licences en pause','cherry-pick --no-commit','git worktree remove','0027-proportionate-security','JALONS:','au plus 4 tâches','réserve 20 min') {
    Assert-Wave ($preview.Contains($item)) "Simulation incomplète : $item"
}
$focused = (& (Join-Path $PSScriptRoot 'lancer-implementation-claude.ps1') -Objectif INT-015 -Agents 2 -Edgee -Simulation) -join "`n"
Assert-Wave ($focused.Contains('## File de travail INT-015') -and $focused.Contains('edgee launch claude')) 'Mode INT-015'

$fixture = Join-Path ([IO.Path]::GetTempPath()) ('photo-finder-vague-' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path "$fixture/docs/action-plan"
$oldOutput = [Console]::OutputEncoding
Push-Location -LiteralPath $fixture
try {
    [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
    git init -q
    git config --local user.name 'Recette vague'
    git config --local user.email 'recette@example.invalid'
    $todo = 'docs/action-plan/todo-priorites.md'
    $plan = 'docs/action-plan/implementation-plan.md'
    '# TODO' | Set-Content $todo
    "### OBJ-001`n`n- [ ] Objet · TODO`n### OBJ-002`n`n- [ ] Multi · TODO`n### DIST-010`n`n- [ ] Livrer · TODO" | Set-Content $plan
    git add -- $todo $plan
    git commit -q -m 'Initial'
    $fields = "MOTIF: vérifié`nTESTS: test local`nLIMITES: aucune`nSUITE: continuer"
    function Add-Milestone([string]$Id) {
        "- [x] **$Id** Jalon`n### Reprise après $Id`n- Fichiers — f`n- Tests — ok`n- Limites — aucune`n- Suite — s" | Add-Content $todo
        git add -- $todo
        git commit -q -m "$Id Jalon"
        if ($LASTEXITCODE) { throw 'Commit de recette impossible.' }
        git rev-parse HEAD
    }
    $before = Get-ImplementationState
    $a = Add-Milestone OBJ-001-A
    $b = Add-Milestone OBJ-002
    "STATUT: VAGUE_VALIDEE`nJALONS: OBJ-001-A $a; OBJ-002 $b`n$fields" | Set-Content ok.md
    $wave = Test-WaveReport $before ok.md V1
    Assert-Wave ($wave.Status -eq 'VAGUE_VALIDEE' -and ($wave.Ids -join ',') -eq 'OBJ-001-A,OBJ-002') 'Vague à deux jalons refusée'
    "STATUT: VAGUE_VALIDEE`nJALONS: OBJ-001-A $a`n$fields" | Set-Content bad.md
    Assert-WaveFailure { Test-WaveReport $before bad.md V1 } 'JALONS annonce 1'
    "STATUT: VAGUE_VALIDEE`nJALONS: OBJ-002 $b; OBJ-001-A $a`n$fields" | Set-Content bad.md
    Assert-WaveFailure { Test-WaveReport $before bad.md V1 } 'SHA de OBJ-002'
    foreach ($invalid in "OBJ-001-A SRC-001 $a", "OBJ-001-A $($a.Substring(0, 7))", "OBJ-001-A $a (intégré)") {
        "STATUT: VAGUE_VALIDEE`nJALONS: $invalid; OBJ-002 $b`n$fields" | Set-Content bad.md
        Assert-WaveFailure { Test-WaveReport $before bad.md V1 } 'entrée 1 invalide'
    }
    'Résumé narratif, les jalons sont intégrés.' | Set-Content prose.md
    Assert-WaveFailure { Test-WaveReport $before prose.md V1 } 'Champ STATUT'
    $recovery = Test-WaveReport $before prose.md V1 -AllowGitRecovery
    Assert-Wave ($recovery.Recovered -and ($recovery.Ids -join ',') -eq 'OBJ-001-A,OBJ-002') 'Reprise Git refusée'
    'STATUT: VAGUE_VALIDEE' | Set-Content bad.md
    Assert-WaveFailure { Test-WaveReport $before bad.md V1 -AllowGitRecovery } 'Champ MOTIF'
    $after = Get-ImplementationState
    Assert-WaveFailure { Test-WaveReport $after prose.md V1 -AllowGitRecovery } 'sans commit'
    "STATUT: A_REPRENDRE`nJALONS: aucun`n$fields" | Set-Content idle.md
    Assert-Wave ((Test-WaveReport $after idle.md V1).Ids.Count -eq 0) 'Vague sans commit'
    "STATUT: VAGUE_VALIDEE`nJALONS: aucun`n$fields" | Set-Content bad.md
    Assert-WaveFailure { Test-WaveReport $after bad.md V1 } 'sans commit'
    "STATUT: OBJECTIF_ATTEINT`nJALONS: aucun`n$fields" | Set-Content bad.md
    Assert-WaveFailure { Test-WaveReport $after bad.md V1 } 'non validé'
    $merge = Get-ImplementationState
    git switch -q -c task/x
    $null = Add-Milestone OBJ-002-B
    git switch -q -
    git merge -q --no-ff -m 'OBJ-002-B Fusion' task/x
    "STATUT: VAGUE_VALIDEE`nJALONS: OBJ-002-B $(git rev-parse HEAD)`n$fields" | Set-Content bad.md
    Assert-WaveFailure { Test-WaveReport $merge bad.md V1 } 'fusion'
    $audit = Get-ImplementationState
    $null = New-Item -ItemType Directory -Path 'worker/semantic/notices'
    'x' | Set-Content 'worker/semantic/notices/n.txt'
    git add -- worker
    $null = Add-Milestone OBJ-002-C
    "STATUT: VAGUE_VALIDEE`nJALONS: OBJ-002-C $(git rev-parse HEAD)`n$fields" | Set-Content bad.md
    Assert-WaveFailure { Test-WaveReport $audit bad.md V1 } 'licences'
    $state = @{ Count = 0 }
    $session = {
        param($number, $previous, $base)
        $state.Count++
        if ($number -eq 1) {
            $sha = Add-Milestone OBJ-002-D
            'Claude a terminé le jalon.' | Set-Content loop.md
        } else {
            Assert-Wave ($previous -eq 'OBJ-002-D') 'Jalons précédents non transmis'
            "STATUT: A_REPRENDRE`nJALONS: aucun`n$fields" | Set-Content loop.md
        }
        [pscustomobject]@{ Report='loop.md'; Code=0; CanRecover=$true }
    }
    $code = Invoke-WaveLoop $session { $true } { param($m) } V1
    Assert-Wave ($code -eq 0 -and $state.Count -eq 2) 'Deux vagues attendues'
    "STATUT: BLOQUE`nJALONS: aucun`n$fields" | Set-Content stop.md
    Assert-Wave ((Invoke-WaveLoop { [pscustomobject]@{ Report='stop.md'; Code=0 } } { $true } { param($m) } V1) -eq 2) 'Code BLOQUE'
    Assert-Wave ((Invoke-WaveLoop { [pscustomobject]@{ Report='stop.md'; Code=9 } } { $true } { param($m) } V1) -eq 9) 'Code Claude'
    Write-Output "Recette du lanceur Claude réussie. Dépôt de test $fixture"
} finally {
    [Console]::OutputEncoding = $oldOutput
    Pop-Location
}
