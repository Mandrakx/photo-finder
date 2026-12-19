#Requires -Version 7.0
[CmdletBinding()]
param([switch]$Simulation)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$OutputEncoding = [Text.UTF8Encoding]::new($false)
$clock = [Diagnostics.Stopwatch]::StartNew()
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$plan = Join-Path $PSScriptRoot 'plan-action-unique.md'

function Get-Jalons {
    $rows = @(Select-String -LiteralPath $plan -Pattern '^- \[(?<etat>[ x])\] \*\*(?<id>U\d{2}) —')
    $ids = @($rows | ForEach-Object { $_.Matches[0].Groups['id'].Value })
    if (($ids -join ',') -ne ((1..12 | ForEach-Object { 'U{0:D2}' -f $_ }) -join ',')) {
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

function Get-ValidatedResults([string]$Id) {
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
}

if ($Simulation) {
    (Get-Pending).Line
    return
}
if (!(Get-Pending)) { return }
$edgee = (Get-Command edgee.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
$logs = Join-Path $repo 'target/plan-unique'
$coord = Join-Path $repo 'target/priorites'
[void][IO.Directory]::CreateDirectory($logs)
[void][IO.Directory]::CreateDirectory($coord)
$lock = [IO.File]::Open((Join-Path $coord 'session.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
try {
    $initial = @(Get-CompletedActions)
    $nextMinute = 1
    $stagnations = 0
    while ($pending = @(Get-Pending)) {
        $id = $pending[0].Matches[0].Groups['id'].Value
        $before = @(Get-ValidatedResults $id)
        $report = Join-Path $logs ("{0}-{1}-{2}.md" -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'), $PID, $id)
        $mission = @"
Tu es A0. Livre le prochain résultat observable de $id défini dans docs/action-plan/plan-action-unique.md. Lis sa version courante dans le checkout de lancement avant les anciens rapports. Groupe dans cette session les changements et contrôles nécessaires à ce résultat. Applique la politique de vérification du plan : tests ciblés pendant le développement, suite complète applicable une fois à l’intégration. N'exécute pas de lanceur imbriqué. Respecte AGENTS.md, les réservations, les prérequis, le budget et l'échéance par tâche. Les originaux restent en lecture seule.
Reprends les commits et worktrees existants avant de créer une branche. Relis le dernier rapport de $id dans target/plan-unique si présent. Conserve les changements indépendants. Intègre le résultat vérifié localement sur la branche principale. Consigne les preuves et le point de reprise sous la case de $id dans le plan du checkout de lancement. Coche cette case uniquement si toute sa recette est validée. Enregistre le suivi avec le résultat. En cas d'erreur récupérable, corrige et poursuis.
Si le jalon porte des critères numérotés, coche et intègre chaque critère après sa recette. Un commit de suivi seul ne suffit pas. Si une dépendance externe empêche tout progrès sur ce jalon, termine par la ligne BLOCAGE_EXTERNE suivie sur la ligne suivante de la cause précise et du point de reprise. À la fin du lot, consigne le critère atteint ou la difficulté restante.
"@
        $startInfo = [Diagnostics.ProcessStartInfo]::new($edgee)
        $startInfo.WorkingDirectory = $repo
        $startInfo.UseShellExecute = $false
        $startInfo.CreateNoWindow = $true
        $startInfo.RedirectStandardInput = $true
        $startInfo.RedirectStandardOutput = $true
        $startInfo.RedirectStandardError = $true
        $startInfo.StandardInputEncoding = $OutputEncoding
        $startInfo.Environment['PYTEST_ADDOPTS'] = ($env:PYTEST_ADDOPTS + ' -p no:cacheprovider').Trim()
        $metadataTools = 'mcp_servers.edgee.disabled_tools=["setSessionGitRepo","setSessionName"]'
        foreach ($arg in @('launch','codex','exec','--approve-for-me','-c',$metadataTools,'--cd',$repo,'--output-last-message',$report,'-')) {
            $startInfo.ArgumentList.Add($arg)
        }
        $process = $null
        $outPath = [IO.Path]::ChangeExtension($report, '.stdout.log')
        $errPath = [IO.Path]::ChangeExtension($report, '.stderr.log')
        $outputLog = $errorLog = $null
        try {
            $outputLog = [IO.File]::Create($outPath)
            $errorLog = [IO.File]::Create($errPath)
            $process = [Diagnostics.Process]::Start($startInfo)
            $stdout = $process.StandardOutput.BaseStream.CopyToAsync($outputLog)
            $stderr = $process.StandardError.BaseStream.CopyToAsync($errorLog)
            $process.StandardInput.WriteLine($mission)
            $process.StandardInput.Close()
            do {
                $waitMs = [Math]::Max(0, $nextMinute * 60000 - $clock.ElapsedMilliseconds)
                $exited = $process.WaitForExit([int]$waitMs)
                if ($clock.Elapsed.TotalMinutes -ge $nextMinute) {
                    $elapsed = $clock.Elapsed
                    $done = @(Get-CompletedActions | Sort-Object -Unique | Where-Object { $_ -notin $initial })
                    Write-Output ('{0:00}:{1:00}:{2:00} écoulées · actions accomplies {3}' -f
                        [int][Math]::Floor($elapsed.TotalHours), $elapsed.Minutes, $elapsed.Seconds, $done.Count)
                    $nextMinute = [Math]::Floor($clock.Elapsed.TotalMinutes) + 1
                }
            } until ($exited)
            [Threading.Tasks.Task]::WhenAll($stdout, $stderr).GetAwaiter().GetResult() | Out-Null
            $exitCode = $process.ExitCode
        } finally {
            if ($process) {
                if (!$process.HasExited) { $process.Kill($true); $process.WaitForExit() }
                $process.Dispose()
            }
            if ($outputLog) { $outputLog.Dispose() }
            if ($errorLog) { $errorLog.Dispose() }
        }
        $reportState = if (![IO.File]::Exists($report)) { 'absent' }
            elseif ([string]::IsNullOrWhiteSpace([IO.File]::ReadAllText($report))) { 'vide' }
            else { 'présent' }
        $summary = "$id · Edgee $exitCode · rapport $reportState ($report) · stdout $outPath · stderr $errPath"
        Add-Content -LiteralPath (Join-Path $logs 'sessions.log') -Value "[$([DateTimeOffset]::UtcNow.ToString('o'))] $summary" -Encoding utf8
        if ($exitCode -ne 0 -or $reportState -ne 'présent') { Write-Warning $summary }
        else { Write-Output $summary }
        if ($reportState -eq 'présent' -and
            (Select-String -Quiet -LiteralPath $report -Pattern '^BLOCAGE_EXTERNE\s*$')) {
            throw "Blocage sur $id. Voir $report. La même commande reprendra ce jalon."
        }
        $remaining = @(Get-Pending)
        if (!$remaining.Count -or $remaining[0].Matches[0].Groups['id'].Value -ne $id) {
            $stagnations = 0
            continue
        }
        $newResults = @(Get-ValidatedResults $id | Where-Object { $_ -notin $before })
        if ($newResults.Count) {
            $stagnations = 0
        } elseif (++$stagnations -ge 3) {
            throw "Trois sessions sans nouveau résultat validé sur $id (dernier code $exitCode). Voir $logs."
        }
    }
} finally {
    $lock.Dispose()
}
