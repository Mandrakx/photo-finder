#Requires -Version 7.0
[CmdletBinding(DefaultParameterSetName='Run')]
param(
    [ValidateRange(20,480)][int]$Minutes = 90,
    [ValidateSet('Visible','V1','INT-015')][string]$Objectif = 'INT-015',
    [ValidateSet('gpt-6.2-astra','gpt-6.2-sol')][string]$Modele = 'gpt-6.2-astra',
    [ValidateSet('Standard','SansGpu','RecettesGpu')][string]$PolitiqueGpu = 'Standard',
    [Parameter(ParameterSetName='Preview')][Alias('Apercu')][switch]$Simulation,
    [Parameter(ParameterSetName='Access')][switch]$VerifierAcces
)
$ErrorActionPreference = 'Stop'
$clock = [Diagnostics.Stopwatch]::StartNew()
$start = [DateTimeOffset]::UtcNow
$reserve = [Math]::Min(15, [Math]::Ceiling($Minutes / 5.0))
$development = [TimeSpan]::FromMinutes($Minutes - $reserve)
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
. (Join-Path $PSScriptRoot 'reprise-implementation.ps1')
$run = 'target/priorites/' + $start.ToString('yyyyMMdd-HHmmss-fff') + '-' + $PID
# Windows peut avoir des droits distincts sur des sous-dossiers déjà présents.
# La vérification et le worker Codex utilisent exactement les mêmes racines.
$folders = 'docs/action-plan','src','src-tauri/src','crates','worker','qa','target/priorites'
$roots = foreach ($folder in $folders) {
    $location = $repo
    foreach ($segment in $folder.Split('/')) {
        $location = Join-Path $location $segment
        if ((Test-Path -LiteralPath $location) -and
            ((Get-Item -LiteralPath $location -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "Dossier de développement indirect refusé : $location"
        }
    }
    if ($location.Contains("'")) { throw "Apostrophe incompatible avec une racine TOML littérale : $location" }
    "'$location'"
}
$permissions = @('-c','sandbox_mode=workspace-write','-c', ("sandbox_workspace_write.writable_roots=[" + ($roots -join ',') + "]"))
$gpuInstructions = switch ($PolitiqueGpu) {
    'SansGpu' {
        'Traite les jalons réalisables sur CPU, y compris les préparatifs indépendants des qualifications GPU. Utilise explicitement le backend CPU pour les tests. Si un critère exige un GPU, reporte uniquement cette recette, consigne le motif et poursuis les jalons indépendants. Ne valide pas un critère GPU par un résultat CPU.'
    }
    'RecettesGpu' {
        "Traite uniquement les qualifications GPU ouvertes dont les prérequis sont validés, et leurs corrections immédiates. Respecte le jeton GPU du registre. Avant chaque essai, vérifie avec nvidia-smi que la charge est au plus à 10 % et que la mémoire disponible couvre la recette et le minimum PHOTO_FINDER_GPU_MIN_MIO. Utilise le GPU sélectionné dans CUDA_VISIBLE_DEVICES. Si une autre charge prend le créneau ou qu’aucune recette GPU n’est prête, rends A_REPRENDRE avec le motif. Ne stoppe aucun autre processus."
    }
}
function New-ImplementationSession([int]$Number, [string]$Previous, [string]$Base) {
    $report = "$run/session-$Number.md"
    $hint = if ($Previous) { "Relis en priorité la section « Reprise après $Previous »." }
    $mission = @"
Tu es A0 dans Photo Finder. Traite un seul jalon vérifiable de l’objectif $Objectif, depuis $Base.
Lis AGENTS.md, docs/action-plan/implementation-plan.md, docs/action-plan/todo-priorites.md,
agent-coordination.md, dependencies.md et passation.md dans docs/action-plan. $hint
Vérifie git status --short --branch, git diff --cached, git worktree list et python -X utf8 docs/action-plan/status-v1.py.
Respecte les preuves, prérequis, ADR et le travail déjà présent. INT-014 est livré.
$((Get-ImplementationFocus $Objectif) -join "`n")
$gpuInstructions
Arrêter à la validation de la cible. Aucune V2. Sources strictement en lecture seule, essais synthétiques ou copies isolées.
Budget global de $Minutes minutes depuis $($start.ToString('u')), partagé entre tous les contextes.
Réserve de $reserve minutes dès $($start.Add($development).ToString('u')). Termine avant $($start.AddMinutes($Minutes).ToString('u')).
Consigne un point de reprise toutes les dix minutes. Termine immédiatement après le premier jalon validé.
Réserve les chemins, les budgets et les heures UTC. Lance explicitement jusqu’à trois sous-agents
$Modele medium sur des parties indépendantes, chacun dans son worktree, ou avance en série.
A0 garde les contrats, les raccordements et les validations. Réattribue les travaux indépendants dès que possible.
Récupère ou arrête tous les sous-agents avant de rendre la main et libère les réservations.
Seul A0 crée le commit local du jalon sur la branche de départ. Aucun push, changement de branche
courante, publication ou appel récursif au lanceur. Préserve l’index et tous les changements tiers.
Vérifie les tests et le diff du jalon. Dans docs/action-plan/todo-priorites.md, ajoute ou coche une ligne
« - [x] **ID** description » et rédige une section nouvelle ou actualisée « ### Reprise après ID ».
En mode Visible, utilise exactement l’ID de la case ouverte. Sinon, utilise l’ID du plan ou un sous-jalon. La section contient quatre lignes non vides
« - Fichiers — », « - Tests — », « - Limites — », « - Suite — ». Indique les travaux partiels, les commandes
et résultats, les obstacles et la première action suivante. Ne coche une tâche entière qu’après validation complète.
Inclus ces notes et les seuls changements du jalon dans un unique commit atomique dont le titre contient l’ID.
Contrôle git show -1 et git rev-parse HEAD. Si impossible, garde les fichiers, explique le refus et conclus.
Rends en réponse finale un rapport Markdown UTF-8. Chaque champ est une ligne sans puce ni formatage.
Première ligne STATUT: JALON_VALIDE ou STATUT: OBJECTIF_ATTEINT ou STATUT: A_REPRENDRE ou STATUT: BLOQUE.
Après tout nouveau commit utilise JALON_VALIDE, avec deux lignes supplémentaires JALON: ID et COMMIT: SHA complet.
Sans commit, OBJECTIF_ATTEINT exige une cible déjà validée, A_REPRENDRE signale le manque de temps,
BLOQUE un refus ou l’épuisement des actions possibles. Ajoute toujours quatre lignes non vides
MOTIF: raison et tâches vérifiées
TESTS: commandes et résultats ou aucun
LIMITES: obstacles ou aucune
SUITE: tâches et prochaine action ou fin
"@
    $cli = @('launch','codex','exec','--approve-for-me','--model',$Modele,
        '-c','model_reasoning_effort=medium','-c','agents.max_threads=4') + $permissions + @('--cd',$repo,'-o',$report,'-')
    [pscustomobject]@{ Report=$report; Mission=$mission; Arguments=$cli }
}

if ($Simulation) {
    $preview = New-ImplementationSession 1 '' (Read-ImplementationGit @('-C',$repo,'rev-parse','HEAD'))
    Write-Output ("edgee " + ($preview.Arguments -join ' '))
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
    . (Join-Path $PSScriptRoot 'suivi-implementation.ps1')
    $progress = [SuiviPhotoFinder]::new('Vérification des accès', [TimeSpan]::FromMinutes(1), $clock)
    $logs = $repo
    foreach ($part in 'target','priorites') {
        $logs = Join-Path $logs $part
        $dir = [IO.Directory]::CreateDirectory($logs)
        if ($dir.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Dossier indirect refusé : $logs" }
    }
    try {
        $lock = [IO.File]::Open((Join-Path $logs 'session.lock'), 'OpenOrCreate','ReadWrite','None')
    } catch [IO.IOException] {
        throw "Verrou indisponible. Vérifier les sessions actives dans $repo."
    }
    $check = Join-Path $PSScriptRoot 'verifier-acces-implementation.ps1'
    & codex sandbox @permissions -- pwsh.exe -NoProfile -File $check @folders
    if ($LASTEXITCODE -ne 0) { throw 'Échec du contrôle des accès dans le bac à sable Codex.' }
    if ($VerifierAcces) { $progress.Publier('Accès vérifiés.'); return }
    $edgee = (Get-Command edgee.exe -CommandType Application).Source
    New-Item -ItemType Directory -Path $run | Out-Null
    $code = Invoke-ImplementationLoop -Goal $Objectif -Remaining {
        $clock.Elapsed -lt $development
    } -Publish {
        param($message)
        $progress.Publier($message)
        Add-Content -LiteralPath "$run/etat.txt" -Value "[$($clock.Elapsed)] $message" -Encoding utf8
    } -Execute {
        param($number, $previous, $base)
        $session = New-ImplementationSession $number $previous $base
        $phase = "Session $number · $base · $($session.Report)"
        if ($previous) { $phase += " · dernier jalon $previous" }
        $progress.Publier($phase)
        Add-Content -LiteralPath "$run/etat.txt" -Value "[$($clock.Elapsed)] $phase" -Encoding utf8
        $argsCli = $session.Arguments
        $begin = $clock.Elapsed
        $session.Mission | & $edgee @argsCli > "$run/sortie-$number.log" 2> "$run/activite-$number.log"
        $exitCode = $LASTEXITCODE
        $duration = $clock.Elapsed - $begin
        if (!(Test-Path -LiteralPath $session.Report -PathType Leaf)) {
            "Rapport Codex absent. Consulter activite-$number.log." | Set-Content -LiteralPath $session.Report -Encoding utf8
        }
        Add-Content -LiteralPath $session.Report -Encoding utf8 -Value "`n`nDurée $duration · total $($clock.Elapsed) · Edgee $exitCode · départ $base"
        [pscustomobject]@{ Report=$session.Report; Code=$exitCode }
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
