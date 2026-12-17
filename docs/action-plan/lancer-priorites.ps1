#Requires -Version 7.0
[CmdletBinding()]
param(
    [ValidateRange(20, 480)]
    [int]$Minutes = 45,
    [switch]$TerminalLocal,
    [switch]$Apercu
)

$ErrorActionPreference = 'Stop'
if ($Minutes -gt 50 -and !$TerminalLocal) {
    throw 'La commande intégrée expire après environ 60 min. Utiliser 45 min ou lancer depuis un terminal PowerShell externe avec -TerminalLocal.'
}
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$plan = 'docs/action-plan/todo-priorites.md'
if (!(Test-Path -LiteralPath (Join-Path $repo $plan) -PathType Leaf)) {
    throw "Plan introuvable dans $repo"
}
$edgee = Get-Command edgee.exe -CommandType Application -ErrorAction Stop
$start = [DateTimeOffset]::UtcNow
$end = $start.AddMinutes($Minutes)
$review = $end.AddMinutes(-10)
$limit = $end.AddMinutes(5)
$mission = @"
Tu es A0. Lis AGENTS.md et $plan dans le répertoire principal. Exécute ce TODO en commençant par vérifier les preuves actuelles.
Décision du 17 décembre 2026 applicable à A0 et à tous les sous-agents, prioritaire sur les anciennes notes de reprise.
Audit des licences en pause jusqu’à demande explicite. Exclure DIST-007, la vérification des droits de redistribution,
les notices et les attributions, y compris sous SRC-001 ou OBJ-001. Ne pas relancer l’inventaire pyo3.
Pour INT-015, privilégier la validation locale de SigLIP 2, la détection sur scènes indépendantes, les descriptions
françaises fidèles, les tags corrigibles et la recherche. Conserver les protections des originaux et les contrôles
d’intégrité. Si un usage local est incertain, laisser ce composant en attente et avancer sur une autre tâche utile.
Si seuls les audits suspendus restent, rendre A_REPRENDRE avec la raison de l’arrêt.
Lance explicitement jusqu’à trois sous-agents en parallèle sur les tâches prêtes, chacun dans son worktree, avec gpt-6.2-astra et effort medium. Applique les règles de coordination du dépôt.
Budget global de $Minutes minutes à compter de $($start.ToString('u')). Arrête les nouvelles missions à $($review.ToString('u')). Termine les contrôles et la passation avant $($end.ToString('u')).
Vérifie les réservations et travaux interrompus avant toute nouvelle attribution. Toutes les dix minutes et après chaque intégration, consigne dans la passation les worktrees, commits, fichiers en cours et la prochaine vérification. Adapte les phases au temps restant. Le lanceur interrompt le processus à $($limit.ToString('u')) en dernier recours.
À chaque jalon testé, crée immédiatement un commit atomique dans le worktree concerné, avec l’ID de tâche, une seule modification cohérente et ses tests. Vérifie le diff indexé et consigne le SHA, les chemins et les contrôles avant le jalon suivant. A0 vérifie le commit intégré avant de cocher le jalon. Si Git refuse le commit, conserve les fichiers et marque le jalon en attente.
Poursuis les tâches indépendantes après tout blocage. Conserve les changements existants et les originaux en lecture seule. Utilise des données synthétiques ou copies isolées. Intègre localement les résultats validés. Garde les publications distantes pour une demande explicite.
À la fin, communique les validations, les limites et le point de reprise.
"@
$options = @(
    'launch', 'codex', 'exec',
    '--model', 'gpt-6.2-astra',
    '-c', 'model_reasoning_effort=medium',
    '-c', 'agents.max_threads=4',
    '--approve-for-me', '--cd', $repo, '-'
)
if ($Apercu) {
    Write-Output ("edgee " + ($options -join ' '))
    Write-Output $mission
    return
}

# Racine locale ignorée par Git. Refuser les redirections vers un autre dossier.
$logs = $repo
foreach ($part in 'target', 'priorites') {
    $logs = Join-Path $logs $part
    $directory = [IO.Directory]::CreateDirectory($logs)
    if ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw "Dossier de journaux indirect refusé : $logs"
    }
}
$process = $stdout = $stderr = $null
$lockPath = Join-Path $logs 'session.lock'
try {
    $lock = [IO.File]::Open($lockPath, 'OpenOrCreate', 'ReadWrite', 'None')
} catch [IO.IOException] {
    throw "Verrou indisponible. Vérifier si une session est déjà active dans $repo."
}
try {
    $run = Join-Path $logs ($start.ToString('yyyyMMdd-HHmmss-fff') + '-' + $PID)
    New-Item -ItemType Directory -Path $run | Out-Null
    $status = Join-Path $run 'etat.txt'
    $startInfo = [Diagnostics.ProcessStartInfo]::new($edgee.Source)
    $startInfo.WorkingDirectory = $repo
    $startInfo.UseShellExecute = $false
    $startInfo.CreateNoWindow = $true
    $startInfo.RedirectStandardInput = $true
    $startInfo.StandardInputEncoding = [Text.UTF8Encoding]::new($false)
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    foreach ($arg in $options) { $startInfo.ArgumentList.Add($arg) }
    $stdout = [IO.FileStream]::new((Join-Path $run 'sortie.log'), 'CreateNew', 'Write', 'Read', 1, $true)
    $stderr = [IO.FileStream]::new((Join-Path $run 'activite.log'), 'CreateNew', 'Write', 'Read', 1, $true)
    $process = [Diagnostics.Process]::Start($startInfo)
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $budget = [Math]::Max(0, ($limit - [DateTimeOffset]::UtcNow).TotalSeconds)
    $outTask = $process.StandardOutput.BaseStream.CopyToAsync($stdout)
    $errTask = $process.StandardError.BaseStream.CopyToAsync($stderr)
    "Début $($start.ToString('u')) · PID $($process.Id) · fin visée $($end.ToString('u')) · limite $($limit.ToString('u'))" |
        Tee-Object -FilePath $status
    Write-Output "Journaux locaux dans $run"
    # codex.cmd refuse une mission multiligne en argument. Le tiret final lit stdin.
    $process.StandardInput.WriteLine($mission)
    $process.StandardInput.Close()
    $nextUpdate = 60
    while (!$process.WaitForExit(1000)) {
        if ($clock.Elapsed.TotalSeconds -ge $budget) {
            "Limite du lanceur atteinte. Vérifier les worktrees avant reprise." | Add-Content -LiteralPath $status
            throw "Délai du lanceur dépassé. Consulter $run"
        }
        if ($clock.Elapsed.TotalSeconds -ge $nextUpdate) {
            $nextUpdate += 60
            Write-Output "Session en cours depuis $([int][Math]::Floor($clock.Elapsed.TotalMinutes)) min · $run"
        }
    }
    if (![Threading.Tasks.Task]::WaitAll([Threading.Tasks.Task[]]@($outTask, $errTask), 10000)) {
        throw "Fermeture des flux incomplète. Consulter $run"
    }
    $stdout.Flush()
    $stderr.Flush()
    "Fin $([DateTimeOffset]::UtcNow.ToString('u')) · code $($process.ExitCode)" | Add-Content -LiteralPath $status
    if ($process.ExitCode -ne 0) {
        throw "Edgee/Codex a renvoyé le code $($process.ExitCode). Consulter $run\activite.log"
    }
    Get-Content -LiteralPath (Join-Path $run 'sortie.log') -Encoding utf8
} finally {
    try {
        if ($process -and !$process.HasExited) {
            $process.Kill($true)
            [void]$process.WaitForExit(5000)
        }
    } finally {
        if ($process) { $process.Dispose() }
        if ($stdout) { $stdout.Dispose() }
        if ($stderr) { $stderr.Dispose() }
        $lock.Dispose()
    }
}
