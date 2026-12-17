#Requires -Version 7.0
# Copie du lanceur long adaptée à Claude Code. Chaque contexte neuf pilote une vague parallèle
# de sous-agents dans des worktrees et intègre plusieurs jalons, un commit par jalon.
[CmdletBinding()]
param(
    [ValidateRange(20,720)][int]$Minutes = 240,
    [ValidateSet('Vagues','INT-015')][string]$Objectif = 'Vagues',
    [ValidateRange(1,6)][int]$Agents = 4,
    [string]$Model = 'claude-sonnet-5-5',
    [ValidateSet('low','medium','high','xhigh','max')][string]$Effort = 'medium',
    [ValidateSet('auto','acceptEdits','bypassPermissions')][string]$Permissions = 'auto',
    [switch]$Edgee,
    [Alias('Apercu')][switch]$Simulation
)
$ErrorActionPreference = 'Stop'
$clock = [Diagnostics.Stopwatch]::StartNew()
$start = [DateTimeOffset]::UtcNow
$reserve = [Math]::Min(20, [Math]::Ceiling($Minutes / 6.0))
$development = [TimeSpan]::FromMinutes($Minutes - $reserve)
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
. (Join-Path $PSScriptRoot 'reprise-implementation.ps1')
. (Join-Path $PSScriptRoot 'reprise-claude.ps1')
$goal = if ($Objectif -eq 'Vagues') { 'V1' } else { 'INT-015' }
$run = 'target/priorites/' + $start.ToString('yyyyMMdd-HHmmss-fff') + '-claude-' + $PID

function Get-WaveFocus {
    if ($Objectif -eq 'INT-015') { return Get-ImplementationFocus INT-015 }
    (Get-ImplementationFocus V1)[0]  # consigne de pause des licences
    $todo = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'todo-priorites.md') -Raw -Encoding utf8
    $waves = [regex]::Match($todo, '(?ms)^## Vagues parallèles\r?$.*?(?=^## |\z)')
    if (!$waves.Success) { throw 'Section Vagues parallèles absente de la TODO.' }
    $waves.Value.Trim()
}

function New-WaveSession([int]$Number, [string]$Previous, [string]$Base) {
    $stopNew = $start.Add($development).AddMinutes(-15).ToString('u')
    $close = $start.Add($development).ToString('u')
    $hint = if ($Previous) { "Relis d’abord les sections « Reprise après » des jalons $Previous." }
    $mission = @"
Tu es A0 dans Photo Finder, contexte neuf de Claude Code, vague $Number de l’objectif $Objectif, depuis $Base.
Lis AGENTS.md, puis dans docs/action-plan : implementation-plan.md (tableau de bord et fiches retenues), todo-priorites.md,
agent-coordination.md, dependencies.md et passation.md. $hint
Vérifie git status --short --branch, git worktree list et python -X utf8 docs/action-plan/status-v1.py.
N’indexe et n’écrase aucun changement non commité trouvé au départ hors des fichiers de suivi.
$((Get-WaveFocus) -join "`n")

Organisation de la vague :
1. Choisis au plus $Agents tâches prêtes sur des voies distinctes, prérequis DONE et chemins disjoints. Traite d’abord la vague la plus ancienne non terminée. Inscris dans agent-coordination.md les chemins, la base, le jeton GPU et la fin UTC. Garde les réservations dans le registre de travail et joins leur clôture au commit du jalon correspondant.
2. Pour chaque tâche, si task/<id> existe, crée son worktree avec git worktree add .worktrees/<id> task/<id>, puis rebase-la sur HEAD et résous les conflits avant d’y travailler. C’est le cas de task/cat-010, task/dist-001, task/idx-002 et task/ui-010, qui portent des preuves partielles. Sinon, crée-la avec git worktree add -b task/<id> .worktrees/<id> HEAD. Lance un sous-agent via l’outil Agent (general-purpose, en arrière-plan, model $($Model -replace '^claude-|-\d.*$'), effort $Effort). Sa mission doit être autonome : chemin absolu du worktree, tâche et critères du plan, chemins réservés, recette, fin UTC. Il commite dans son worktree chaque jalon testé, avec l’ID dans le titre, puis rend le SHA, les fichiers, les commandes de test avec leurs résultats et les limites. Un sous-agent ne délègue pas, ne pousse rien, ne touche ni à la branche de départ ni aux fichiers de suivi.
3. Pendant ce temps, A0 prend les décisions d’évaluation, les contrats partagés, les raccordements Tauri et les revues. Les recettes LPAC et GPU s’exécutent sur l’hôte, un seul GPU à la fois. Ne termine jamais ta réponse tant qu’un sous-agent tourne : attends ses notifications.
4. À chaque retour, relis le diff et rejoue les tests du périmètre dans le worktree. Ensuite, sur la branche de départ, lance git cherry-pick --no-commit <sha>, coche ou ajoute « - [x] **ID** description » dans todo-priorites.md et écris « ### Reprise après ID » avec quatre lignes non vides « - Fichiers — », « - Tests — », « - Limites — », « - Suite — ». Si la tâche est entièrement validée, mets à jour la fiche, le statut et les compteurs du plan. Fais un seul commit par jalon et un seul identifiant déclaré par commit. Reprends le même ID dans le titre, la case, la note et le rapport, suffixe inclus pour un sous-jalon. Réserve les commits sur la branche de départ aux jalons validés. Garde les décisions OBJ-001 et SRC-001 dans des commits séparés. Une fois la tâche entièrement intégrée, retire son worktree avec git worktree remove et supprime sa branche avec git branch -D. Vérifie python -X utf8 docs/action-plan/status-v1.py et git diff --check.
5. Dès qu’une place se libère, relance-la sur la tâche prête suivante de la même voie. Après deux échecs sur un obstacle, consigne la cause et change de voie.
6. Arrête les nouvelles attributions à $stopNew. Récupère ou arrête tous les sous-agents avant $close, ainsi que les navigateurs et processus de recette qu’ils ont lancés. Libère ensuite les réservations et consigne dans passation.md les worktrees, les SHA et la première action suivante. Joins ces mises à jour au dernier commit de jalon si possible.
Contraintes : originaux en lecture seule, données synthétiques ou copies isolées, aucune V2. La sécurité se limite à la lecture seule des originaux (docs/adr/0027-proportionate-security.md) : n’ajoute ni contrôle d’identité, ni confinement, ni scénario d’attaque. Si un contrôle existant bloque une recette, simplifie-le. Interdits : push, changement de branche courante, git reset --hard, git clean, appel récursif au lanceur.
Après la dernière intégration et toute modification des commits, exécute git log --reverse --format="%H %s" $Base..HEAD.
Relis sur la branche de départ le titre, la case et la note de chaque jalon. Pour JALONS, recopie une paire
« ID SHA complet » par ligne Git, dans le même ordre. Sépare les paires par « ; ». Écris les commentaires
sur les réservations, tests et amendements dans MOTIF, TESTS ou LIMITES.
Rends en réponse finale un rapport Markdown UTF-8, un champ par ligne, sans puce :
STATUT: VAGUE_VALIDEE ou OBJECTIF_ATTEINT ou A_REPRENDRE ou BLOQUE
JALONS: ID SHA complet; ID SHA complet
MOTIF: raison et tâches vérifiées
TESTS: commandes et résultats ou aucun
LIMITES: obstacles ou aucune
SUITE: voies, tâches prêtes et prochaine action ou fin
Sans commit, écris « JALONS: aucun ». VAGUE_VALIDEE exige au moins un commit. Sans commit : OBJECTIF_ATTEINT si la cible est déjà validée dans Git, A_REPRENDRE si le temps manque, BLOQUE si aucune tâche prête ne peut avancer.
"@
    $cli = @('-p','--disallowedTools','Bash(git push*)','Bash(git reset --hard*)','Bash(git clean*)','Bash(git switch*)',
        '--model',$Model,'--effort',$Effort,'--permission-mode',$Permissions,
        '--output-format','json','-n',"photo-finder-vague-$Number")
    [pscustomobject]@{ Report="$run/session-$Number.md"; Mission=$mission; Arguments=$cli }
}

$command = @(if ($Edgee) { 'edgee','launch','claude' } else { 'claude' })
if ($Simulation) {
    $preview = New-WaveSession 1 '' (Read-ImplementationGit @('-C',$repo,'rev-parse','HEAD'))
    Write-Output (($command + $preview.Arguments) -join ' ')
    Write-Output "Budget $Minutes min, réserve $reserve min, $Agents agents."
    Write-Output $preview.Mission
    return
}

$oldOutput = [Console]::OutputEncoding
$oldInput = [Console]::InputEncoding
$lock = $progress = $null
Push-Location -LiteralPath $repo
try {
    $OutputEncoding = [Text.UTF8Encoding]::new($false)
    [Console]::OutputEncoding = $OutputEncoding
    [Console]::InputEncoding = $OutputEncoding
    # A0 commite ces deux fichiers à chaque jalon. Des changements tiers y seraient emportés.
    $dirty = Read-ImplementationGit @('status','--porcelain','--','docs/action-plan/todo-priorites.md','docs/action-plan/implementation-plan.md')
    if ($dirty) { throw "Committer d’abord les changements du suivi :`n$dirty" }
    . (Join-Path $PSScriptRoot 'suivi-implementation.ps1')
    $progress = [SuiviPhotoFinder]::new('Préparation', [TimeSpan]::FromMinutes(1), $clock)
    $logs = $repo
    foreach ($part in 'target','priorites') {
        $logs = Join-Path $logs $part
        $dir = [IO.Directory]::CreateDirectory($logs)
        if ($dir.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Dossier indirect refusé : $logs" }
    }
    try {
        # Verrou partagé avec les lanceurs Codex : une seule session A0 par dépôt.
        $lock = [IO.File]::Open((Join-Path $logs 'session.lock'), 'OpenOrCreate','ReadWrite','None')
    } catch [IO.IOException] {
        throw "Verrou indisponible. Vérifier les sessions actives dans $repo."
    }
    $exe = (Get-Command $command[0] -CommandType Application).Source
    $prefix = @($command | Select-Object -Skip 1)
    New-Item -ItemType Directory -Path $run | Out-Null
    $code = Invoke-WaveLoop -Goal $goal -Remaining { $clock.Elapsed -lt $development } -Publish {
        param($message)
        $progress.Publier($message)
        Add-Content -LiteralPath "$run/etat.txt" -Value "[$($clock.Elapsed)] $message" -Encoding utf8
    } -Execute {
        param($number, $previous, $base)
        $session = New-WaveSession $number $previous $base
        $phase = "Vague $number · $base · $($session.Report)"
        $progress.Publier($phase)
        Add-Content -LiteralPath "$run/etat.txt" -Value "[$($clock.Elapsed)] $phase" -Encoding utf8
        $argsCli = $prefix + $session.Arguments
        $begin = $clock.Elapsed
        $session.Mission | & $exe @argsCli > "$run/sortie-$number.json" 2> "$run/activite-$number.log"
        $exitCode = $LASTEXITCODE
        $canRecover = $false
        try {
            $json = Get-Content -LiteralPath "$run/sortie-$number.json" -Raw -Encoding utf8 | ConvertFrom-Json
            $json.result | Set-Content -LiteralPath $session.Report -Encoding utf8
            $canRecover = $json.type -ceq 'result' -and $json.subtype -ceq 'success' -and
                $json.is_error -eq $false -and $json.result -is [string] -and
                ![string]::IsNullOrWhiteSpace($json.result)
            $trace = "coût $($json.total_cost_usd) USD · $($json.num_turns) tours · reprise claude --resume $($json.session_id)"
        } catch {
            "Rapport Claude illisible. Consulter sortie-$number.json et activite-$number.log." |
                Set-Content -LiteralPath $session.Report -Encoding utf8
            $trace = 'sortie JSON illisible'
        }
        Add-Content -LiteralPath $session.Report -Encoding utf8 -Value "`n`nDurée $($clock.Elapsed - $begin) · total $($clock.Elapsed) · code $exitCode · $trace · départ $base"
        [pscustomobject]@{ Report=$session.Report; Code=$exitCode; CanRecover=$canRecover }
    }
    $progress.Publier("Fin du lancement · code $code · $run")
} catch {
    if ($progress) { $progress.Publier("Interruption · $($_.Exception.Message)") }
    throw
} finally {
    if ($progress) { $progress.Dispose() }
    if ($lock) { $lock.Dispose() }
    [Console]::InputEncoding = $oldInput
    [Console]::OutputEncoding = $oldOutput
    Pop-Location
}
exit $code
