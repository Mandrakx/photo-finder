#Requires -Version 7.0
<#
.SYNOPSIS
Enchaîne les lots P0 à P3 du plan Look & Feel avec Codex via Edgee.
.DESCRIPTION
Chaque lot validé est committé sur task/look-and-feel. Relancer la même commande
reprend au premier lot sans commit de validation, en conservant ses fichiers.
.EXAMPLE
pwsh -NoProfile -File docs/action-plan/lancer-look-and-feel.ps1 -Simulation
.EXAMPLE
pwsh -NoProfile -File docs/action-plan/lancer-look-and-feel.ps1
#>
[CmdletBinding()]
param(
    [ValidateRange(1, 5)][int]$Tentatives = 2,
    [ValidateRange(10, 180)][int]$MinutesParTentative = 45,
    [Alias('Apercu')][switch]$Simulation
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$OutputEncoding = [Text.UTF8Encoding]::new($false)
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$planPath = Join-Path $PSScriptRoot 'look-and-feel-plan.md'
$coordination = Join-Path $PSScriptRoot 'agent-coordination.md'
$plan = Get-Content -Raw -LiteralPath $planPath -Encoding utf8
$worktree = Join-Path $repo '.worktrees/look-and-feel'
$branch = 'task/look-and-feel'
$logs = Join-Path $repo 'target/look-and-feel'
$lots = 'P0', 'P1', 'P2', 'P3'
# --approve-for-me sélectionne déjà workspace-write et exclut le drapeau --sandbox.
$codexArgs = @('launch', 'codex', 'exec', '--model', 'gpt-6.2-sol',
    '-c', 'model_reasoning_effort=medium',
    '--approve-for-me', '--color', 'never', '--cd', $worktree)

if ($Simulation) {
    Write-Output "edgee $($codexArgs -join ' ') --output-last-message <rapport> -"
    Write-Output "Plan $planPath · $($lots -join ' → ') · $Tentatives tentative(s) par lot"
    Write-Output "Branche $branch · worktree $worktree · journaux $logs"
    return
}

function Invoke-Git {
    & git @args
    if ($LASTEXITCODE -ne 0) { throw "Échec de git $($args -join ' ') (code $LASTEXITCODE)." }
}

function Assert-LotScope([string]$Base) {
    if ((Invoke-Git branch --show-current) -ne $branch -or (Invoke-Git rev-parse HEAD) -ne $Base) {
        throw "La branche ou HEAD a changé dans $worktree. Les fichiers sont disponibles pour reprise."
    }
    $paths = @(
        Invoke-Git -c core.quotepath=false diff --name-only --no-renames HEAD --
        Invoke-Git -c core.quotepath=false diff --cached --name-only --no-renames --
        Invoke-Git -c core.quotepath=false ls-files --others --exclude-standard
    )
    $outside = @($paths | Where-Object { !($_.StartsWith('src/', [StringComparison]::Ordinal)) } | Sort-Object -Unique)
    if ($outside.Count) { throw "Changements hors de src/ dans le worktree : $($outside -join ', ')." }
}

function New-LotPrompt([string]$Lot, [string]$Base, [int]$Attempt, [string]$Previous) {
    $deadline = [DateTimeOffset]::UtcNow.AddMinutes($MinutesParTentative).ToString('u')
    $dependency = if ($Lot -eq 'P0') { 'Aucune.' } else { 'P0 est validé par un commit local.' }
    $finalChecks = if ($Lot -eq 'P3') { 'Effectue aussi la recette complète de P0 à P3.' }
    @"
Tu es A0. Exécute uniquement le lot LOOK-AND-FEEL $Lot décrit ci-dessous, dans $worktree.
Base Git $Base. Prérequis : $dependency Tentative $Attempt sur $Tentatives.
Lis AGENTS.md, le plan d’implémentation, dependencies.md, les exigences et ADR liés.
Consulte le registre partagé $coordination avant de modifier le code. En cas de réservation active incompatible, rends BLOQUE avec la tâche et les chemins concernés.
Inscris ta réservation (lot, base, src/, statut IN_PROGRESS, échéance $deadline, budget indicatif 12000 tokens) sur la sortie de cette session avant de développer. Travaille seul dans le worktree réservé.
Préserve les modifications du lot déjà présentes et vérifie leur diff. En reprise, les journaux antérieurs sont dans $logs. $Previous
Écris le code uniquement sous src/. Le lanceur gère Git et les commits. Garde le registre partagé et les cases du plan intacts pour la revue A0.
Les dossiers photos et originaux sont strictement en lecture seule. Utilise seulement des données synthétiques ou copies isolées, avec un profil de test distinct du profil courant.
Effectue les vérifications d’acceptation applicables au lot. $finalChecks
Consigne les commandes et résultats réels, la vérification de l’intégrité des originaux et les contrôles clavier, contraste, couleurs forcées, mouvement réduit et échelle Windows qui restent à faire si le contexte ne les permet pas.
Commence ton rapport final par une ligne exacte STATUT: PRET si le code du lot est complet et prêt pour le build et les tests du lanceur, STATUT: A_REPRENDRE si une nouvelle tentative peut terminer, ou STATUT: BLOQUE si une intervention est nécessaire.
Indique les fichiers touchés, les vérifications, les limites et la prochaine action si nécessaire.

$plan
"@
}

$edgee = (Get-Command edgee.exe -CommandType Application | Select-Object -First 1).Source
$npm = (Get-Command npm.cmd -CommandType Application | Select-Object -First 1).Source
$node = (Get-Command node.exe -CommandType Application | Select-Object -First 1).Source
[void][IO.Directory]::CreateDirectory($logs)
$lock = [IO.File]::Open((Join-Path $logs 'session.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
try {
    if (!(Test-Path -LiteralPath $worktree)) {
        Invoke-Git -C $repo worktree add -b $branch $worktree HEAD | Out-Host
    }
    Push-Location -LiteralPath $worktree
    try {
        Assert-LotScope (Invoke-Git rev-parse HEAD)
        $subjects = @(Invoke-Git log --first-parent --format=%s)
        $pending = @($lots | Where-Object { $subjects -cnotcontains "LOOK-AND-FEEL $_" })
        if (!$pending.Count) {
            Write-Output "Les quatre lots ont déjà un commit de validation sur $branch. Journaux dans $logs."
            return
        }

        $run = Join-Path $logs (Get-Date -Format 'yyyyMMdd-HHmmss-fff')
        [void][IO.Directory]::CreateDirectory($run)
        Write-Host "Journaux dans $run"
        & $npm ci --no-audit --no-fund *> (Join-Path $run 'npm-ci.log')
        if ($LASTEXITCODE -ne 0) { throw "Installation des dépendances impossible. Consulter $run\npm-ci.log." }
        $tests = @(Get-ChildItem -LiteralPath 'tests' -Filter '*.test.mjs' -File | ForEach-Object FullName)
        if (!$tests.Count) { throw 'Aucun test frontend trouvé dans tests/.' }

        foreach ($lot in $pending) {
            $base = Invoke-Git rev-parse HEAD
            $previous = ''
            $lastReport = Get-ChildItem -LiteralPath $logs -Recurse -Filter 'rapport.md' -File |
                Where-Object { $_.Length -gt 0 -and $_.Directory.Name -match "^$lot-\d+$" } |
                Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
            if ($lastReport) {
                $previous = "Relis le dernier rapport de $lot ($($lastReport.FullName)). Vérifie les blocages contre le registre actuel et reprends le diff existant."
            }
            for ($attempt = 1; $attempt -le $Tentatives; $attempt++) {
                $stage = Join-Path $run "$lot-$attempt"
                [void][IO.Directory]::CreateDirectory($stage)
                $report = Join-Path $stage 'rapport.md'
                $stdout = Join-Path $stage 'sortie.log'
                $stderr = Join-Path $stage 'activite.log'
                Write-Host "LOOK-AND-FEEL $lot · tentative $attempt/$Tentatives · $stage"
                $mission = New-LotPrompt $lot $base $attempt $previous
                $mission | & $edgee @codexArgs --output-last-message $report - > $stdout 2> $stderr
                $codexExit = $LASTEXITCODE
                Assert-LotScope $base
                if ($codexExit -ne 0 -and (Select-String -Quiet -LiteralPath $stderr -Pattern '^Usage:\s+codex exec\b')) {
                    $cliError = Get-Content -LiteralPath $stderr | Where-Object { $_ -match '^error:' } | Select-Object -First 1
                    throw "Arguments Codex refusés (code $codexExit). $cliError Consulter $stderr."
                }
                $status = if (Test-Path -LiteralPath $report -PathType Leaf) {
                    Get-Content -LiteralPath $report -TotalCount 1
                }
                if ($status -ceq 'STATUT: BLOQUE') {
                    Get-Content -LiteralPath $report -Encoding utf8 | Out-Host
                    throw "$lot bloqué. Consulter $report."
                }
                if ($codexExit -ne 0 -or $status -cne 'STATUT: PRET') {
                    $previous = "La tentative précédente n'a pas terminé (code Edgee $codexExit). Consulte $report et $stderr si présents."
                    Write-Host "$lot · réponse Codex incomplète (code $codexExit). Journaux dans $stage"
                    continue
                }

                $buildLog = Join-Path $stage 'build.log'
                $testLog = Join-Path $stage 'tests.log'
                & $npm run build *> $buildLog
                $buildExit = $LASTEXITCODE
                & $node --test @tests *> $testLog
                $testExit = $LASTEXITCODE
                $buildWarning = Select-String -Quiet -LiteralPath $buildLog -Pattern '^\s*(?:npm\s+warn\b|warnings?\b|\(!\)|\[plugin [^\]]+\])'
                if ($buildExit -ne 0 -or $buildWarning -or $testExit -ne 0) {
                    $previous = "Vérifications à corriger. Build (code $buildExit, avertissement détecté : $buildWarning) : $buildLog. Tests (code $testExit) : $testLog."
                    Write-Host "$lot · vérifications incomplètes. Journaux dans $stage"
                    continue
                }

                Assert-LotScope $base
                Invoke-Git add -A -- src
                Invoke-Git diff --cached --check
                Invoke-Git commit --allow-empty -m "LOOK-AND-FEEL $lot" | Out-Host
                Write-Output "LOOK-AND-FEEL $lot · $(Invoke-Git rev-parse HEAD) · build et tests OK · $report"
                Get-Content -LiteralPath $report
                break
            }
            if ($attempt -gt $Tentatives) {
                throw "$lot reste à reprendre après $Tentatives tentative(s). Consulter $run. Relancer la même commande pour repartir de ce lot."
            }
        }
        Write-Output "P0 à P3 traités sur $branch. Vérifications et limites dans $run."
    } finally {
        Pop-Location
    }
} finally {
    $lock.Dispose()
}
