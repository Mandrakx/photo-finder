# Contrôle des vagues du lanceur Claude. Requiert reprise-implementation.ps1 déjà chargé.
# Une vague peut livrer plusieurs jalons : un commit linéaire par jalon, tous déclarés dans JALONS.
function Get-WaveProof([string]$Todo, [string]$Id) {
    $note = Get-ImplementationNote $Todo $Id
    return ([regex]::Matches($note, '(?m)^- (?:Fichiers|Tests|Limites|Suite) — \S.*$').Value -join "`n")
}

function Test-WaveReport {
    param($Before, [string]$Report, [string]$Goal, [switch]$AllowGitRecovery)
    if (!(Test-Path -LiteralPath $Report -PathType Leaf)) { throw 'Rapport absent.' }
    $text = Get-Content -LiteralPath $Report -Raw -Encoding utf8
    $recover = $AllowGitRecovery -and $text -notmatch '(?m)^[ \t]*(?:STATUT|JALONS|MOTIF|TESTS|LIMITES|SUITE)[ \t]*:'
    if ($recover) {
        $status = 'VAGUE_VALIDEE'
        $motif = 'Rapport narratif conservé. Reprise à partir des jalons vérifiés dans Git.'
    } else {
        $status = Read-ImplementationField $text STATUT
        if ($status -cnotin 'VAGUE_VALIDEE','A_REPRENDRE','OBJECTIF_ATTEINT','BLOQUE') { throw "Statut inconnu $status." }
        foreach ($field in 'MOTIF','TESTS','LIMITES','SUITE') { $null = Read-ImplementationField $text $field }
        $motif = Read-ImplementationField $text MOTIF
    }
    $after = Get-ImplementationState
    if ($after.Branch -cne $Before.Branch) { throw 'La branche de lancement a changé.' }
    & git merge-base --is-ancestor $Before.Head $after.Head
    if ($LASTEXITCODE) { throw 'Historique réécrit depuis le début de la vague.' }
    $commits = @()
    if ($after.Head -ne $Before.Head) {
        if (Read-ImplementationGit @('rev-list','--merges',"$($Before.Head)..HEAD")) {
            throw 'Commit de fusion refusé. Intégrer par cherry-pick.'
        }
        $commits = @((Read-ImplementationGit @('rev-list','--reverse',"$($Before.Head)..HEAD")) -split "`n")
    }
    if ($recover) {
        if (!$commits.Count) { throw 'Rapport narratif sans commit de jalon.' }
        $dirty = Read-ImplementationGit @('status','--porcelain','--','docs/action-plan/todo-priorites.md','docs/action-plan/implementation-plan.md')
        if ($dirty) { throw 'Suivi modifié hors commit. Reprise automatique impossible.' }
        $pairs = @(foreach ($commit in $commits) {
            $subject = Read-ImplementationGit @('show','-s','--format=%s',$commit)
            $idsInTitle = [regex]::Matches($subject,'(?<![A-Z0-9-])[A-Z]+-\d{3}(?:-[A-Z0-9]+)*(?![A-Z0-9-])')
            if ($idsInTitle.Count -ne 1 -or !$subject.StartsWith($idsInTitle[0].Value + ' ', [StringComparison]::Ordinal)) {
                throw "Identifiant de jalon ambigu ou absent dans le titre de $commit."
            }
            "$($idsInTitle[0].Value) $commit"
        })
    } else {
        $declared = Read-ImplementationField $text JALONS
        $pairs = @(if ($declared -notmatch '^(aucun[e]?|néant)$') { $declared -split '\s*;\s*' | Where-Object { $_ } })
    }
    if ($pairs.Count -ne $commits.Count) {
        throw "JALONS annonce $($pairs.Count) commit(s), Git en contient $($commits.Count)."
    }
    if ($status -eq 'VAGUE_VALIDEE' -and !$commits.Count) { throw 'Vague validée sans commit.' }
    if ($commits.Count) {
        $audit = Read-ImplementationGit @('diff','--name-only',$Before.Head,'HEAD','--',
            'worker/semantic/notices/','worker/semantic/audit_windows_notices.py')
        if ($audit) { throw 'Audit des licences en pause. Vérifier les commits locaux.' }
        $todo = Read-ImplementationGit @('show','HEAD:docs/action-plan/todo-priorites.md')
    }
    $ids = for ($i = 0; $i -lt $pairs.Count; $i++) {
        $entry = [regex]::Match($pairs[$i].Trim(), '^(?<id>(?<task>[A-Z]+-\d{3})(?:-[A-Z0-9]+)*)[ \t]+(?<sha>[0-9a-f]{40}|[0-9a-f]{64})$')
        if (!$entry.Success) {
            throw "JALONS, entrée $($i + 1) invalide. Attendu : un ID et le SHA complet $($commits[$i]), sans commentaire."
        }
        $id = $entry.Groups['id'].Value
        $sha = $entry.Groups['sha'].Value
        $task = $entry.Groups['task'].Value
        if ($Before.Plan -cnotmatch "(?m)^### $task\r?$") { throw "Tâche absente du plan : $id." }
        if ($sha -cne $commits[$i]) { throw "SHA de $id différent du commit $($i + 1) de la vague." }
        $subject = Read-ImplementationGit @('show','-s','--format=%s',$sha)
        if ($subject -cnotmatch "(?<![A-Z0-9-])$id(?![A-Z0-9-])") { throw "Identifiant $id absent du titre du commit." }
        $note = Get-ImplementationNote $todo $id
        if ($todo -cnotmatch "(?m)^- \[x\] \*\*$id\*\*(?=\s|$)" -or !$note -or
            $note -ceq (Get-ImplementationNote $Before.Todo $id)) {
            throw "Case ou reprise nouvelle manquante pour $id."
        }
        if ($recover) {
            $path = 'docs/action-plan/todo-priorites.md'
            $committedTodo = Read-ImplementationGit @('show',("$sha" + ':' + $path))
            $parentTodo = Read-ImplementationGit @('show',("$sha" + '^:' + $path))
            $proof = Get-WaveProof $todo $id
            if ($committedTodo -cnotmatch "(?m)^- \[x\] \*\*$id\*\*(?=\s|$)" -or
                $proof -cne (Get-WaveProof $committedTodo $id) -or
                $proof -ceq (Get-WaveProof $parentTodo $id)) {
                throw "Preuve absente du commit du jalon $id."
            }
        }
        foreach ($key in 'Fichiers','Tests','Limites','Suite') {
            if ($note -cnotmatch "(?m)^- $key — \S") { throw "Reprise de $id incomplète ($key)." }
        }
        $id
    }
    if ($status -eq 'OBJECTIF_ATTEINT' -and !(Test-ImplementationGoal $Goal)) { throw "Objectif $Goal non validé dans Git." }
    [pscustomobject]@{ Status=$status; Ids=@($ids); Motif=$motif; Recovered=$recover }
}

function Invoke-WaveLoop {
    param([scriptblock]$Execute, [scriptblock]$Remaining, [scriptblock]$Publish, [string]$Goal)
    $previous = ''
    for ($number = 1; & $Remaining; $number++) {
        $before = Get-ImplementationState
        $result = & $Execute $number $previous $before.Head
        if ($result.Code -ne 0) {
            & $Publish "Vague $number en échec, code $($result.Code). Voir $($result.Report)."
            return $result.Code
        }
        try { $wave = Test-WaveReport $before $result.Report $Goal -AllowGitRecovery:([bool]$result.CanRecover) } catch {
            $reason = $_.Exception.Message
            $history = Read-ImplementationGit @('log','--reverse','--format=%H %s',"$($before.Head)..HEAD")
            throw "Vague $number, rapport $($result.Report) — $reason. Commits de la vague dans Git :`n$history"
        }
        $label = if ($wave.Recovered) { 'REPRISE_GIT' } else { $wave.Status }
        & $Publish "Vague $number — $label · $($wave.Ids -join ', ') · $($wave.Motif)"
        if ($wave.Ids.Count) { $previous = $wave.Ids -join ', ' }
        if ($wave.Status -eq 'OBJECTIF_ATTEINT' -or (Test-ImplementationGoal $Goal)) { return 0 }
        if ($wave.Status -eq 'BLOQUE') { return 2 }
        if ($wave.Status -ne 'VAGUE_VALIDEE') { return 0 }
    }
    & $Publish "Réserve de clôture atteinte. Derniers jalons : $previous."
    return 0
}
