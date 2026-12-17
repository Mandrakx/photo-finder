# Fonctions communes au lanceur et à la recette hors ligne.
function Read-ImplementationGit {
    param([string[]]$Arguments)
    $lines = & git @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Échec de git $($Arguments -join ' ')." }
    return ($lines -join "`n")
}

function Get-ImplementationState {
    $branch = Read-ImplementationGit @('symbolic-ref', '--short', 'HEAD')
    $head = Read-ImplementationGit @('rev-parse', 'HEAD')
    [pscustomobject]@{
        Branch = $branch
        Head = $head
        Todo = Get-Content -LiteralPath 'docs/action-plan/todo-priorites.md' -Raw -Encoding utf8
        Plan = Get-Content -LiteralPath 'docs/action-plan/implementation-plan.md' -Raw -Encoding utf8
    }
}

function Get-ImplementationNote([string]$Text, [string]$Id) {
    $sections = [regex]::Matches($Text, "(?ms)^### Reprise après $Id[ \t]*\r?$.*?(?=^#{1,3} |\z)")
    if ($sections.Count -gt 1) { throw "Plusieurs sections de reprise pour $Id." }
    if ($sections.Count) { return $sections[0].Value.Replace("`r`n", "`n").Trim() }
    return ''
}

function Read-ImplementationField([string]$Text, [string]$Field) {
    $entries = [regex]::Matches($Text, "(?m)^${Field}:[ \t]*(.*)$")
    if ($entries.Count -ne 1 -or !$entries[0].Groups[1].Value.Trim()) {
        throw "Champ $Field absent, vide ou ambigu."
    }
    return $entries[0].Groups[1].Value.Trim()
}

function Get-VisibleActions([string]$Todo) {
    $section = [regex]::Match($Todo, '(?ms)^## Parcours visibles\r?$.*?(?=^## |\z)')
    $rows = [regex]::Matches($section.Value, '(?m)^- \[([ x])\] \*\*(INT-01[45](?:-[A-Z0-9]+)*)\*\* (.+)$')
    if (!$rows.Count) { throw 'Parcours visibles absents de la TODO.' }
    $seen = @{}
    foreach ($row in $rows) {
        $id = $row.Groups[2].Value
        if ($seen.ContainsKey($id)) { throw "Parcours dupliqué $id." }
        $seen[$id] = $true
        [pscustomobject]@{ Id=$id; Done=($row.Groups[1].Value -eq 'x'); Line=$row.Value.Trim() }
    }
}

function Get-ImplementationFocus([string]$Goal) {
    @'
Priorité du 17 décembre 2026 pour A0 et tous les intervenants, avant les anciennes notes de reprise.
Audit des licences en pause jusqu’à demande explicite. Exclure DIST-007, la vérification des droits de redistribution,
les notices et les attributions, y compris sous SRC-001 ou OBJ-001. Ne pas relancer l’inventaire pyo3.
Conserver les protections des originaux et les contrôles d’intégrité. Laisser en attente tout usage local incertain.
'@
    $todo = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'todo-priorites.md') -Raw -Encoding utf8
    if ($Goal -eq 'INT-015') {
        $queue = [regex]::Match($todo, '(?ms)^## File de travail INT-015\r?$.*?(?=^## |\z)')
        if (!$queue.Success) { throw 'File de travail INT-015 absente de la TODO.' }
        $queue.Value.Trim()
        "Traite INT-015 et ses prérequis locaux. Si un jalon bloque, vérifie les autres voies réalisables avant de conclure."
        "Rends A_REPRENDRE si le temps est insuffisant, ou BLOQUE si aucun jalon indépendant ne peut avancer."
        return
    }
    $pending = @(Get-VisibleActions $todo | Where-Object { !$_.Done })
    'Parcours visibles ouverts par ordre de priorité (TODO à relire après chaque commit) :'
    foreach ($action in $pending) { $action.Line }
    if ($Goal -eq 'V1') {
        return 'Après les parcours visibles, poursuivre les autres tâches V1 accessibles. Respecter les prérequis. Si seuls les audits restent, rendre A_REPRENDRE.'
    }
    @'
Choisir le premier parcours réalisable. Respecter les prérequis de la TODO. Expliquer tout saut de priorité.
Livrer le geste de bout en bout dans Tauri avec son test. Inclure le code applicatif et cocher la case existante
sans la dupliquer, une seule par commit. Reproduire sur données synthétiques ou copies isolées dans WebView2.
Pour chaque jalon validé, consigner le geste et le résultat dans la reprise et fournir une ligne de rapport
VISIBLE: geste effectué → résultat observé
Indiquer la recette et son résultat dans TESTS. Aucun jalon de documentation, de distribution, d’étude ou de mesure seule.
Si bloqué, essayer le parcours indépendant suivant. Si aucun n’est prêt, rendre A_REPRENDRE avec les prérequis manquants.
OBJECTIF_ATTEINT exige toutes les cases du parcours cochées et INT-015 validé dans Git.
'@
}

function Test-ImplementationGoal([string]$Goal) {
    if ($Goal -eq 'Visible') {
        $todo = Read-ImplementationGit @('show','HEAD:docs/action-plan/todo-priorites.md')
        if (Get-VisibleActions $todo | Where-Object { !$_.Done }) { return $false }
    }
    $task = if ($Goal -eq 'V1') { 'DIST-010' } else { 'INT-015' }
    $plan = Read-ImplementationGit @('show','HEAD:docs/action-plan/implementation-plan.md')
    return ($plan -cmatch "(?m)^### $task\s+^- \[x\] .* · DONE$" -and
        ($Goal -ne 'V1' -or $plan -cnotmatch '(?m)^### [A-Z]+-\d{3}\s+^- \[ \] '))
}

function Test-ImplementationReport {
    param($Before, [string]$Report, [string]$Goal)
    if (!(Test-Path -LiteralPath $Report -PathType Leaf)) { throw "Rapport absent." }
    $text = Get-Content -LiteralPath $Report -Raw -Encoding utf8
    $status = Read-ImplementationField $text STATUT
    if ($status -cnotin 'JALON_VALIDE','A_REPRENDRE','OBJECTIF_ATTEINT','BLOQUE') {
        throw "Statut inconnu $status."
    }
    foreach ($field in 'MOTIF','TESTS','LIMITES','SUITE') {
        $null = Read-ImplementationField $text $field
    }
    $after = Get-ImplementationState
    if ($after.Branch -cne $Before.Branch) { throw 'La branche de lancement a changé.' }
    if ($status -ne 'JALON_VALIDE') {
        if ($after.Head -ne $Before.Head) { throw 'Nouveau commit sans rapport de jalon.' }
        if ($status -eq 'OBJECTIF_ATTEINT') {
            if (!(Test-ImplementationGoal $Goal)) {
                throw "Objectif $Goal non validé dans Git."
            }
        }
        return $status
    }
    $id = Read-ImplementationField $text JALON
    $sha = Read-ImplementationField $text COMMIT
    if ($id -cnotmatch '^([A-Z]+-\d{3})(?:-[A-Z0-9]+)*$') { throw "Identifiant incorrect $id." }
    $task = $Matches[1]
    if ($Before.Plan -cnotmatch "(?m)^### $task\r?$") { throw "Tâche absente du plan : $task." }
    if ($sha -cnotmatch '^([0-9a-f]{40}|[0-9a-f]{64})$' -or $sha -cne $after.Head -or $sha -eq $Before.Head) {
        throw "Le SHA annoncé pour $id doit être le nouveau HEAD complet."
    }
    if ((Read-ImplementationGit @('show','-s','--format=%P','HEAD')) -cne $Before.Head) {
        throw "Un seul commit non fusionné par session est attendu pour $id."
    }
    # Une ancienne consigne de reprise ne doit pas entretenir une série de commits de notices.
    $audit = Read-ImplementationGit @('diff','--name-only',$Before.Head,$sha,'--',
        'worker/semantic/notices/', 'worker/semantic/audit_windows_notices.py')
    if ($task -eq 'DIST-007' -or $audit) {
        throw 'Audit des licences en pause. Reprise automatique suspendue, vérifier le commit local.'
    }
    $subject = Read-ImplementationGit @('show','-s','--format=%s','HEAD')
    if ($subject -cnotmatch "(?<![A-Z0-9-])$id(?![A-Z0-9-])") { throw "Identifiant $id absent du titre du commit." }
    $changes = Read-ImplementationGit @('diff','--name-only',$Before.Head,$sha,'--','docs/action-plan/todo-priorites.md')
    if (!$changes) { throw 'Le commit doit contenir la TODO.' }
    $todo = Read-ImplementationGit @('show','HEAD:docs/action-plan/todo-priorites.md')
    if ($Goal -eq 'Visible') {
        $beforeRows = @(Get-VisibleActions $Before.Todo)
        $expected = @($beforeRows | Where-Object { !$_.Done } | ForEach-Object { $_.Id })
        if ($id -cnotin $expected) { throw "Parcours non ouvert : $id." }
        foreach ($version in $todo, $after.Todo) {
            $rows = @(Get-VisibleActions $version)
            $pending = @($rows | Where-Object { !$_.Done } | ForEach-Object { $_.Id })
            if (($rows.Id -join ',') -cne ($beforeRows.Id -join ',') -or
                ($pending -join ',') -cne (($expected -cne $id) -join ',')) {
                throw "Cocher uniquement le parcours $id."
            }
        }
        $visible = Read-ImplementationField $text VISIBLE
        if ($visible -match '^(aucun[e]?|néant|n/a)$' -or
            (Read-ImplementationField $text TESTS) -match '^(aucun[e]?|néant|n/a)$') {
            throw "Recette utilisateur manquante pour $id."
        }
        $code = Read-ImplementationGit @('diff','--name-only',$Before.Head,$sha,'--','src/', 'src-tauri/src/', 'crates/', 'worker/')
        $product = $code -split "`n" | Where-Object {
            $_ -cmatch '^(?:src/|src-tauri/src/|crates/[^/]+/src/|worker/).+\.(?:tsx?|jsx?|css|rs|py)$' -and
            $_ -notmatch '/(?:tests?|__tests__)/|/test_[^/]+\.py$|\.(?:spec|test)\.[jt]sx?$'
        }
        if (!$product) {
            throw "Code applicatif absent pour $id."
        }
        if ($id -eq 'INT-015' -and !(Test-ImplementationGoal Visible)) { throw 'Parcours INT-015 incomplet.' }
    }
    $checked = "(?m)^- \[x\] \*\*$id\*\*(?=\s|$)"
    $note = Get-ImplementationNote $todo $id
    if ($todo -cnotmatch $checked -or $after.Todo -cnotmatch $checked -or !$note -or
        $note -ceq (Get-ImplementationNote $Before.Todo $id) -or
        $note -cne (Get-ImplementationNote $after.Todo $id)) {
        throw "Case ou reprise nouvelle manquante pour $id dans le commit ou la TODO locale."
    }
    foreach ($key in 'Fichiers','Tests','Limites','Suite') {
        if ($note -cnotmatch "(?m)^- $key — \S") { throw "Reprise de $id incomplète ($key)." }
    }
    return $status
}

function Invoke-ImplementationLoop {
    param([scriptblock]$Execute, [scriptblock]$Remaining, [scriptblock]$Publish, [string]$Goal)
    $previous = ''
    $number = 0
    while (& $Remaining) {
        $before = Get-ImplementationState
        if (!(& $Remaining)) { break }
        $number++
        $result = & $Execute $number $previous $before.Head
        if ($result.Code -ne 0) {
            & $Publish "Session $number en échec, code $($result.Code). Voir $($result.Report)."
            return $result.Code
        }
        try {
            $status = Test-ImplementationReport $before $result.Report $Goal
        } catch {
            throw "Session $number, rapport $($result.Report) — $($_.Exception.Message)"
        }
        $text = Get-Content -LiteralPath $result.Report -Raw -Encoding utf8
        if ($status -eq 'JALON_VALIDE') {
            $previous = Read-ImplementationField $text JALON
            $sha = Read-ImplementationField $text COMMIT
            & $Publish "Session $number — $status $previous · $sha · $($result.Report)"
            if ($Goal -eq 'Visible') { & $Publish "Visible — $(Read-ImplementationField $text VISIBLE)" }
            if (Test-ImplementationGoal $Goal) {
                & $Publish "OBJECTIF_ATTEINT · $Goal"
                return 0
            }
        } else {
            & $Publish "Session $number — $status · $(Read-ImplementationField $text MOTIF) · $($result.Report)"
            if ($status -eq 'BLOQUE') { return 2 }
            return 0
        }
    }
    & $Publish "Réserve de clôture atteinte. Aucun nouveau lancement. Dernier jalon de cette exécution $previous."
    return 0
}
