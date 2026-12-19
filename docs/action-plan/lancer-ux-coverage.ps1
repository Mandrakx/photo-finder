#Requires -Version 7.0
<#
.SYNOPSIS
Exécute le plan de couverture UX en lots séquentiels et reprenables.
.DESCRIPTION
Crée un worktree task/ux-coverage depuis main, traite UX-COV-01 à UX-COV-05,
vérifie build et tests frontend après chaque lot et conserve les journaux.
Un lot déjà committé sur cette branche est repris comme terminé. Une erreur
sur un lot est journalisée et les lots indépendants suivants continuent.
.EXAMPLE
pwsh -NoProfile -File docs/action-plan/lancer-ux-coverage.ps1 -Simulation
.EXAMPLE
pwsh -NoProfile -File docs/action-plan/lancer-ux-coverage.ps1
#>
[CmdletBinding()]
param(
    [ValidateRange(1, 5)][int]$Tentatives = 2,
    [ValidateRange(10, 180)][int]$MinutesParTentative = 90,
    [switch]$Simulation
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$OutputEncoding = [Text.UTF8Encoding]::new($false)
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$worktree = Join-Path $repo '.worktrees/ux-coverage'
$branch = 'task/ux-coverage'
$logs = Join-Path $repo 'target/ux-coverage'
$planRelative = 'docs/action-plan/ux-coverage-plan.md'
$parentPlanRelative = 'docs/action-plan/look-and-feel-plan.md'
$lots = 'UX-COV-01', 'UX-COV-02', 'UX-COV-03', 'UX-COV-04', 'UX-COV-05'
$allowedRoots = @('src/', 'tests/', 'docs/action-plan/')

if ($Simulation) {
    Write-Output "Branche $branch · worktree $worktree"
    Write-Output "Lots $($lots -join ' → ') · $Tentatives tentative(s) · $MinutesParTentative min par tentative"
    Write-Output "Base courante main · plan $planRelative · journaux $logs"
    return
}

function Invoke-Git {
    $output = & git @args
    if ($LASTEXITCODE -ne 0) { throw "Échec de git $($args -join ' ') (code $LASTEXITCODE)." }
    return $output
}

function Assert-LotScope([string]$Base) {
    if ((Invoke-Git -C $worktree branch --show-current) -ne $branch) {
        throw "La branche active dans $worktree n'est pas $branch."
    }
    & git -C $worktree merge-base --is-ancestor $Base HEAD
    if ($LASTEXITCODE -ne 0) { throw "La branche UX ne contient pas la base main actuelle ($Base). Rebasez-la avant la reprise." }
    $paths = @(
        Invoke-Git -C $worktree -c core.quotepath=false diff --name-only --no-renames HEAD --
        Invoke-Git -C $worktree -c core.quotepath=false diff --cached --name-only --no-renames --
        Invoke-Git -C $worktree -c core.quotepath=false ls-files --others --exclude-standard
    )
    $outside = @($paths | Where-Object {
        $path = $_ -replace '\\', '/'
        !($allowedRoots | Where-Object { $path.StartsWith($_, [StringComparison]::Ordinal) })
    } | Sort-Object -Unique)
    if ($outside.Count) { throw "Changements hors du périmètre UX : $($outside -join ', ')." }
    if ((Invoke-Git -C $worktree rev-parse HEAD) -eq $Base -and $paths.Count -eq 0) { return }
}

function New-LotPrompt([string]$Lot, [string]$Base, [int]$Attempt, [string]$Previous) {
    $deadline = [DateTimeOffset]::UtcNow.AddMinutes($MinutesParTentative).ToString('u')
    $plan = Get-Content -Raw -LiteralPath (Join-Path $worktree $planRelative) -Encoding utf8
    @"
Tu es A0. Exécute uniquement le lot $Lot du plan ci-dessous dans $worktree.
Base Git de départ : $Base. Tentative $Attempt sur $Tentatives. Échéance indicative : $deadline.
Lis AGENTS.md, le plan Look & Feel, le plan de couverture, dependencies.md, les exigences et ADR liés.
Consulte agent-coordination.md. Inscris la réservation de ce lot et de ses chemins avant de modifier le code ; libère-la dans ton compte rendu.
Travaille seul dans ce worktree. Ne modifie pas les contrats partagés. Garde les statuts et cases des plans intacts pour la revue A0.
Les dossiers photos et originaux sont strictement en lecture seule. Utilise des données synthétiques ou copies isolées.
Respecte le périmètre autorisé : src/, tests/ et docs/action-plan/. N’élargis pas le périmètre.
Si une dépendance produit est absente, consigne le blocage et poursuis uniquement les critères indépendants de ce lot.
Effectue les vérifications applicables au lot et consigne leurs résultats réels. N’annonce aucune recette visuelle sans l’avoir effectuée.
$Previous

$plan

Le rapport final doit commencer par une ligne exacte : STATUT: PRET si le lot est terminé, STATUT: A_REPRENDRE si une nouvelle tentative peut le finir, STATUT: BLOQUE si une dépendance externe empêche son exécution.
Liste les fichiers, contrôles, limites et prochaine action. Ne commite rien : le lanceur crée le commit du lot.
"@
}

$currentBranch = Invoke-Git -C $repo branch --show-current
if ($currentBranch -ne 'main') { throw "Lancez ce script depuis main (branche actuelle : $currentBranch)." }
$pendingCode = @(Invoke-Git -C $repo status --short -- src tests)
if ($pendingCode.Count) { throw "Validez ou mettez de côté les changements de code sur main avant de créer le worktree : $($pendingCode -join ', ')." }
$base = Invoke-Git -C $repo rev-parse HEAD
$mainLock = [IO.File]::Open((Join-Path $repo '.git/ux-coverage-session.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
try {
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $worktree))
    [void][IO.Directory]::CreateDirectory($logs)
    if (!(Test-Path -LiteralPath $worktree)) {
        Invoke-Git -C $repo worktree add -b $branch $worktree $base | Out-Host
    } elseif ((Invoke-Git -C $worktree branch --show-current) -ne $branch) {
        throw "Le chemin $worktree existe sur une autre branche. Aucun fichier n'a été remplacé."
    }

    foreach ($relative in @($planRelative, $parentPlanRelative, 'docs/action-plan/lancer-ux-coverage.ps1')) {
        $source = Join-Path $repo $relative
        $destination = Join-Path $worktree $relative
        if (!(Test-Path -LiteralPath $destination) -and (Test-Path -LiteralPath $source)) {
            [void][IO.Directory]::CreateDirectory((Split-Path -Parent $destination))
            Copy-Item -LiteralPath $source -Destination $destination
        }
    }
    if (!(Test-Path -LiteralPath (Join-Path $worktree $planRelative))) {
        throw "Plan introuvable dans le worktree : $planRelative."
    }

    $edgee = (Get-Command edgee.exe -CommandType Application | Select-Object -First 1).Source
    $npm = (Get-Command npm.cmd -CommandType Application | Select-Object -First 1).Source
    $node = (Get-Command node.exe -CommandType Application | Select-Object -First 1).Source
    $lock = [IO.File]::Open((Join-Path $logs 'session.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
    try {
        if (!(Test-Path -LiteralPath (Join-Path $worktree 'node_modules'))) {
            & $npm ci --no-audit --no-fund
            if ($LASTEXITCODE -ne 0) { throw 'npm ci a échoué dans le worktree UX.' }
        }

        $run = Join-Path $logs (Get-Date -Format 'yyyyMMdd-HHmmss-fff')
        [void][IO.Directory]::CreateDirectory($run)
        $failed = $false
        foreach ($lot in $lots) {
            $subjects = @(Invoke-Git -C $worktree log --first-parent --format=%s)
            if ($subjects -ccontains "UX-COV $lot") {
                Write-Host "$lot · déjà committé sur $branch, reprise au lot suivant."
                continue
            }

            $success = $false
            $previous = ''
            for ($attempt = 1; $attempt -le $Tentatives; $attempt++) {
                $stage = Join-Path $run "$lot-$attempt"
                [void][IO.Directory]::CreateDirectory($stage)
                $report = Join-Path $stage 'rapport.md'
                $stdoutPath = Join-Path $stage 'sortie.log'
                $stderrPath = Join-Path $stage 'erreurs.log'
                Write-Host "$lot · tentative $attempt/$Tentatives · $stage"

                $startInfo = [Diagnostics.ProcessStartInfo]::new($edgee)
                $startInfo.WorkingDirectory = $worktree
                $startInfo.UseShellExecute = $false
                $startInfo.CreateNoWindow = $true
                $startInfo.RedirectStandardInput = $true
                $startInfo.RedirectStandardOutput = $true
                $startInfo.RedirectStandardError = $true
                foreach ($arg in @('launch', 'codex', 'exec', '--model', 'gpt-6.2-sol',
                    '-c', 'model_reasoning_effort=medium', '--approve-for-me', '--color', 'never',
                    '--cd', $worktree, '--output-last-message', $report, '-')) {
                    $startInfo.ArgumentList.Add($arg)
                }

                $process = $null
                $stdout = $stderr = $null
                try {
                    $stdout = [IO.FileStream]::new($stdoutPath, 'CreateNew', 'Write', 'Read', 1, $true)
                    $stderr = [IO.FileStream]::new($stderrPath, 'CreateNew', 'Write', 'Read', 1, $true)
                    $process = [Diagnostics.Process]::Start($startInfo)
                    $process.StandardInput.Write((New-LotPrompt $lot $base $attempt $previous))
                    $process.StandardInput.Close()
                    $copyTasks = @($process.StandardOutput.BaseStream.CopyToAsync($stdout), $process.StandardError.BaseStream.CopyToAsync($stderr))
                    $clock = [Diagnostics.Stopwatch]::StartNew()
                    while (!$process.WaitForExit(1000)) {
                        if ($clock.Elapsed.TotalMinutes -ge $MinutesParTentative) {
                            $process.Kill($true)
                            [void]$process.WaitForExit(10000)
                            break
                        }
                    }
                    [void][Threading.Tasks.Task]::WaitAll([Threading.Tasks.Task[]]$copyTasks, 10000)
                    $exitCode = if ($process.HasExited) { $process.ExitCode } else { -1 }
                    $status = if (Test-Path -LiteralPath $report) { Get-Content -LiteralPath $report -TotalCount 1 -Encoding utf8 }
                    Assert-LotScope $base
                    if ($exitCode -eq 0 -and $status -ceq 'STATUT: PRET') {
                        & $npm run build *> (Join-Path $stage 'build.log')
                        $buildExit = $LASTEXITCODE
                        $tests = @(Get-ChildItem -LiteralPath (Join-Path $worktree 'tests') -Filter '*.test.mjs' -File | ForEach-Object FullName)
                        & $node --test @tests *> (Join-Path $stage 'tests.log')
                        $testExit = $LASTEXITCODE
                        if ($buildExit -eq 0 -and $testExit -eq 0) {
                            Assert-LotScope $base
                            Invoke-Git -C $worktree add -A -- src tests docs/action-plan
                            Invoke-Git -C $worktree diff --cached --check
                            Invoke-Git -C $worktree commit --allow-empty -m "UX-COV $lot" | Out-Host
                            Write-Host "$lot · terminé · build et tests réussis · $report"
                            $success = $true
                            break
                        }
                        $previous = "Build code $buildExit, tests code $testExit. Lire $stage/build.log et $stage/tests.log et corriger avant de recommencer."
                    } else {
                        $previous = "La tentative précédente n'a pas terminé (code Edgee $exitCode, statut $status). Lire $report, $stdoutPath et $stderrPath."
                    }
                } catch {
                    $previous = "Erreur de tentative : $($_.Exception.Message). Consulter $stage."
                    Write-Warning $previous
                } finally {
                    if ($process) {
                        if (!$process.HasExited) { $process.Kill($true); [void]$process.WaitForExit(10000) }
                        $process.Dispose()
                    }
                    if ($stdout) { $stdout.Dispose() }
                    if ($stderr) { $stderr.Dispose() }
                }
            }
            if (!$success) {
                $failed = $true
                Write-Warning "$lot · à reprendre après $Tentatives tentative(s). Les lots indépendants suivants continuent. Journaux : $run"
            }
        }
        Write-Host "Couverture UX terminée sur $branch · journaux $run"
        if ($failed) { exit 1 }
        Write-Host "Les commits sont prêts pour la revue et l'intégration sur main."
    } finally { $lock.Dispose() }
} finally { $mainLock.Dispose() }
