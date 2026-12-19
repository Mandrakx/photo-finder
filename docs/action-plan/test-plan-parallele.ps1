#Requires -Version 7.2
param([ValidateSet('codex','claude')][string]$Moteur = 'codex')
$ErrorActionPreference = 'Stop'
$fixture = Join-Path ([IO.Path]::GetTempPath()) ("photo-finder-vague-" + [guid]::NewGuid())
$docs = New-Item -ItemType Directory -Path "$fixture/docs/action-plan" -Force
$bin = New-Item -ItemType Directory -Path "$fixture/bin" -Force
$npm = New-Item -ItemType Directory -Path "$bin/node_modules/@openai/codex/bin" -Force
Copy-Item "$PSScriptRoot/lancer-plan-unique.ps1","$PSScriptRoot/contexte-lot.ps1","$PSScriptRoot/contexte-parallele.ps1","$PSScriptRoot/pilotage-plan-unique.ps1" $docs
$plan = "$docs/plan-action-unique.md"
1..12 | ForEach-Object {
    '- [ ] **U{0:D2} — Résultat synthétique**' -f $_
    if ($_ -eq 1) { 1..8 | ForEach-Object { "  - [ ] **U01.$_** Travail $_" } }
    if ($_ -eq 2) { "  - [ ] **U02.1** Travail indépendant" }
} | Set-Content $plan
@'
## Lots exécutables par le lanceur

| U01.1 | SRC-001 | - | src/a |
| U01.2 | - | - | src/A/voisin.txt |
| U01.3 | - | gpu | src/b |
| U01.4 | - | gpu | src/d |
| U01.5 | U01.1 | - | src/e |
| U01.6 | - | gpu | src/c |
| U02.1 | - | - | src/z |
| U01.8 | - | - | src/f |
'@ | Set-Content "$docs/implementation-parallele.md"
@'
### SRC-001

- [x] **Prérequis de test** · A4 · P0 · S · DONE
'@ | Set-Content "$docs/implementation-plan.md"
'' | Set-Content "$docs/agent-coordination.md"
@('target/','.worktrees/') | Set-Content "$fixture/.gitignore"
$launcher = "$docs/lancer-plan-unique.ps1"
$originalPath = $env:PATH
$node = (Get-Command node.exe).Source
$git = (Get-Command git.exe).Source
New-Item -ItemType File -Path "$bin/codex.cmd","$bin/claude.cmd" | Out-Null
$claudeJs = New-Item -ItemType Directory -Path "$bin/node_modules/@anthropic-ai/claude-code" -Force
@'
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const args = process.argv.slice(2);
const claude = args.includes('-p');
const expected = claude ? '-p --output-format stream-json --verbose --model claude-sonnet-5-5 --effort medium --permission-mode auto'
    : 'exec --json --model gpt-6.2-sol';
if (!args.join(' ').startsWith(expected)) process.exit(25);
const logs = path.dirname(process.env.PHOTO_FINDER_PLAN_ARRET);
const finish = text => claude
    ? console.log(JSON.stringify({ type: 'result', subtype: 'success', is_error: false, result: text }))
    : fs.writeFileSync(args[args.indexOf('--output-last-message') + 1], text);
const prompt = fs.readFileSync(0, 'utf8');
const job = prompt.match(/^Prépare une proposition isolée pour (U0[12]\.\d+)/m)?.[1];
if (fs.existsSync('dirty.txt')) {
    if (job || !prompt.includes('**U01.1**')) process.exit(26);
    fs.writeFileSync(path.join(logs, 'pause'), 'pause');
    finish('Repli séquentiel synthétique');
    return;
}
const markers = path.join(logs, 'started');
const git = (...args) => execFileSync('git.exe', args, { encoding: 'utf8' }).trim();
const movement = process.env.PLAN_TEST_MOUVEMENT;
if (job) {
    if (process.env.PLAN_TEST_ARRET === '1') {
        fs.mkdirSync(markers, { recursive: true });
        fs.writeFileSync(path.join(markers, 'stop-' + job), String(process.pid));
        console.log('Événement de préparation ' + job);
        setInterval(() => {}, 1000);
        return;
    }
    if (!['U01.1', 'U01.3', 'U02.1'].includes(job)) process.exit(19);
    if (!/[\\/]target[\\/]parallele-[1-3]$/.test(process.env.CARGO_TARGET_DIR || '')) process.exit(24);
    fs.mkdirSync(markers, { recursive: true });
    fs.writeFileSync(path.join(markers, job), process.cwd());
    const end = Date.now() + 10000;
    while (fs.readdirSync(markers).length < 3) {
        if (Date.now() > end) process.exit(20);
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 25);
    }
    if (job === 'U01.1' && movement) {
        const main = path.resolve(logs, '../..');
        if (movement === 'divergence') {
            const tree = git('-C', main, 'rev-parse', 'HEAD^{tree}');
            const unrelated = git('-C', main, 'commit-tree', tree, '-m', 'Historique divergent de la fixture');
            git('-C', main, 'update-ref', 'refs/heads/main', unrelated);
        } else {
            const change = movement === 'chevauchement' ? 'src/a/externe.txt'
                : movement === 'sale' ? 'dirty.txt' : 'docs/action-plan/externe.md';
            fs.mkdirSync(path.dirname(path.join(main, change)), { recursive: true });
            fs.writeFileSync(path.join(main, change), 'Changement pendant la vague');
            if (movement !== 'sale') {
                git('-C', main, 'add', '--', change);
                git('-C', main, 'commit', '-qm', 'Avance externe');
            }
        }
    }
    const files = { 'U01.1': 'src/a/ok.txt', 'U01.3': 'src/outside.txt', 'U02.1': 'src/z/ok.txt' };
    const file = files[job];
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, job);
    git('add', '--', file);
    git('commit', '-qm', job);
} else {
    const candidates = [...prompt.matchAll(/^(U0[12]\.\d+) · ([0-9a-f]{40,64}) · dossiers\/fichiers/mg)];
    const expected = movement === 'chevauchement' ? 'U02.1' : 'U01.1,U02.1';
    if (candidates.map(match => match[1]).join(',') !== expected) process.exit(21);
    if (fs.existsSync('src') !== (movement === 'chevauchement')) process.exit(22);
    if (!['sale', 'divergence'].includes(movement) && !/^U01\.3 · écartée : Fichier hors réservation/m.test(prompt)) process.exit(23);
    if (movement === 'chevauchement' && !/^U01\.1 · écartée : Chevauchement.*src\/a\/externe\.txt/m.test(prompt)) process.exit(27);
    for (const [, , sha] of candidates) git('cherry-pick', sha);
    const planFile = 'docs/action-plan/plan-action-unique.md';
    fs.writeFileSync(planFile, fs.readFileSync(planFile, 'utf8').replace('- [ ] **U02.1**', '- [x] **U02.1**'));
    git('add', '--', planFile);
    git('commit', '-qm', 'Validation interjalons');
    fs.writeFileSync(path.join(logs, 'pause'), 'pause');
}
finish('Recette synthétique exécutée');
'@ | Set-Content "$npm/codex.js","$claudeJs/cli.js"

Push-Location $fixture
try {
    $env:PATH = "$bin;$(Split-Path $git);$(Split-Path $node);$env:SystemRoot/system32"
    if (Get-Command codex.exe,claude.exe -ErrorAction SilentlyContinue) { throw 'Fixture non isolée des CLI réels.' }
    git init -q -b main
    git config user.name Fixture
    git config user.email fixture@example.invalid
    git add .
    git commit -qm initial
    if ($LASTEXITCODE) { throw 'Initialisation Git de la fixture impossible.' }

    $simulation = (& $launcher -Parallele -Simulation | Out-String)
    foreach ($id in @('U01.1','U01.3','U02.1')) {
        if (!$simulation.Contains("$id ·")) { throw "Lot manquant : $id." }
    }
    foreach ($id in @('U01.2','U01.4','U01.5','U01.6','U01.8')) {
        if ($simulation.Contains("$id ·")) { throw "Lot sélectionné à tort : $id." }
    }
    if ((Test-Path .worktrees) -or (Test-Path target)) { throw 'Simulation avec effets de bord.' }
    $card = "$docs/implementation-plan.md"
    $doneCard = Get-Content -LiteralPath $card -Raw
    $openCard = $doneCard -replace '- \[x\]', '- [ ]'
    $openCard -replace ' DONE', ' TODO' | Set-Content -LiteralPath $card -NoNewline
    git add -- docs/action-plan/implementation-plan.md
    git commit -qm 'Prérequis disponible'
    $mission = & $launcher -Parallele -Simulation | Out-String
    if (!$mission.Contains('Mission de prérequis prioritaire : SRC-001 · pour U01.1') -or
        !$mission.Contains('Lot séquentiel')) { throw 'Mission de prérequis absente de la simulation.' }
    $openCard -replace ' DONE', ' BLOCKED' | Set-Content -LiteralPath $card -NoNewline
    git add -- docs/action-plan/implementation-plan.md
    git commit -qm 'Prérequis bloqué'
    $fallbackPreview = & $launcher -Parallele -Simulation | Out-String
    if (!$fallbackPreview.Contains('U01.2 ·') -or !$fallbackPreview.Contains('U01.3 ·') -or
        !$fallbackPreview.Contains('U02.1 ·') -or $fallbackPreview.Contains('U01.1 ·')) {
        throw 'La simulation doit former la vague à partir du premier lot disponible.'
    }
    $doneCard | Set-Content -LiteralPath $card -NoNewline
    git add -- docs/action-plan/implementation-plan.md
    git commit -qm 'Prérequis rétabli'

    'Modification locale' | Set-Content dirty.txt
    $fallback = & $launcher -Parallele -Moteur $Moteur 6>&1 | Out-String
    if (!$fallback.Contains('mode séquentiel, checkout modifié')) { throw 'Repli sans vague absent.' }
    if ((Get-Content -LiteralPath dirty.txt) -ne 'Modification locale') { throw 'Modification locale écrasée.' }
    Remove-Item -LiteralPath (Join-Path $fixture 'dirty.txt')
    if (Test-Path .worktrees) { throw 'Worktree préparé depuis un checkout modifié.' }

    $syntheticBase = git rev-parse HEAD
    $env:PLAN_TEST_MOUVEMENT = 'independant'
    try { & $launcher -Reprendre -Parallele -Moteur $Moteur }
    finally { Remove-Item Env:PLAN_TEST_MOUVEMENT }
    if (!(Test-Path src/a/ok.txt) -or !(Test-Path src/z/ok.txt) -or (Test-Path src/outside.txt)) {
        throw 'Résultat intégré inattendu.'
    }
    if ((git log -2 --skip=1 --format=%s) -join ',' -ne 'U02.1,U01.1') { throw 'Ordre des intégrations inattendu.' }
    if ((git log -1 --skip=3 --format=%s) -ne 'Avance externe') { throw 'Avance indépendante absente du scénario.' }
    $rows = @(Get-Content target/plan-unique/mesures.jsonl | ConvertFrom-Json)
    if ((@($rows | Where-Object phase -eq 'preparation' | Sort-Object lot | ForEach-Object { "$($_.lot):$($_.statut)" }) -join ',') -ne
        'U01.1:proposition,U01.3:ecarte,U02.1:proposition') { throw 'Préparations non mesurées.' }
    $integrated = $rows | Where-Object phase -eq 'revue_integration'
    if ($integrated.valides -notcontains 'U02.1') { throw 'Validation du second jalon absente du cumul.' }
    if (@($rows.moteur | Sort-Object -Unique) -join ',' -ne $Moteur) { throw 'Moteur non journalisé.' }
    $trees = @(Get-ChildItem .worktrees -Directory)
    if ($trees.Count -ne 3) { throw 'Nombre de worktrees inattendu.' }
    if (!(Get-ChildItem .worktrees -Directory -Filter 'parallel-u01.3-*' | Where-Object {
        Test-Path (Join-Path $_.FullName 'src/outside.txt')
    })) { throw 'Proposition écartée non conservée.' }

    foreach ($movement in @('chevauchement','sale','divergence')) {
        $other = Join-Path $fixture "target/scenario-$movement"
        git clone -q --no-local $fixture $other
        if ($LASTEXITCODE) { throw "Copie synthétique impossible : $movement." }
        Push-Location $other
        try {
            git switch -q -c scenario $syntheticBase
            if ($LASTEXITCODE) { throw 'Base synthétique indisponible.' }
            git branch -f main $syntheticBase
            git switch -q main
            git config user.name Fixture
            git config user.email fixture@example.invalid
            $otherLauncher = Join-Path $other 'docs/action-plan/lancer-plan-unique.ps1'
            $env:PLAN_TEST_MOUVEMENT = $movement
            & $otherLauncher -Parallele -Moteur $Moteur
            if ($movement -in @('sale','divergence')) {
                $paused = & $otherLauncher -Etat -Json | ConvertFrom-Json -AsHashtable
                $expectedReason = if ($movement -eq 'sale') { 'checkout modifié' } else { "n'est plus ancêtre" }
                if ($paused.etat -ne 'en_pause' -or $paused.motif -notmatch $expectedReason -or
                    $paused.propositions.Count -ne 2 -or !$paused.propositions['U01.1'].commit -or (Test-Path src)) {
                    throw "La revue doit être suspendue avec les propositions conservées ($movement)."
                }
                if ($movement -eq 'sale') {
                    Move-Item -LiteralPath (Join-Path $other 'dirty.txt') -Destination (Join-Path $other 'target/dirty.txt')
                } else {
                    git update-ref refs/heads/main $syntheticBase
                    if ($LASTEXITCODE) { throw 'Restauration de la référence synthétique impossible.' }
                }
                & $otherLauncher -Reprendre -Parallele -Moteur $Moteur
                if (!(Test-Path src/a/ok.txt)) { throw 'Proposition perdue après la reprise.' }
            } elseif ((Test-Path src/a/ok.txt) -or !(Test-Path src/a/externe.txt)) {
                throw 'Le lot en chevauchement a passé la revue ou le commit externe a été perdu.'
            }
            if (!(Test-Path src/z/ok.txt) -or @(Get-ChildItem .worktrees -Directory).Count -ne 3) {
                throw "Le lot indépendant n'a pas été repris depuis la vague existante ($movement)."
            }
        } finally {
            Remove-Item Env:PLAN_TEST_MOUVEMENT -ErrorAction SilentlyContinue
            Pop-Location
        }
    }
    $rules = "$docs/implementation-parallele.md"
    (Get-Content -Raw -LiteralPath $rules).Replace('| U01.6 | - | gpu |', '| U01.6 | - | - |') |
        Set-Content -NoNewline -LiteralPath $rules
    git add -- $rules
    git commit -qm 'Ressource libérée pour la vague suivante'
    $requestPath = Join-Path $fixture 'target/priority.json'
    @{type='priorite'; criteres=@('U01.6')} | ConvertTo-Json | Set-Content -LiteralPath $requestPath
    $priority = & $launcher -Demande $requestPath | ConvertFrom-Json
    & $launcher -Avis $priority.id -Decision acceptee -Motif 'Lot indépendant dans la fixture.'
    $before = & $launcher -Etat -Json | ConvertFrom-Json
    if ($before.demandes[0].decision) { throw 'Priorité appliquée hors frontière.' }

    $requestPath = Join-Path $fixture 'target/addition.json'
    @{type='ajout'; criteres=@('U01.9'); objectif='Vérifier le suivi'; validation='Lire le rapport'
        prerequis=@(); prioritaire=$false} | ConvertTo-Json | Set-Content -LiteralPath $requestPath
    $addition = & $launcher -Demande $requestPath | ConvertFrom-Json
    $lines = [Collections.Generic.List[string]]::new([IO.File]::ReadAllLines($plan))
    $lines.Insert(9,"  - [ ] **U01.9** Vérifier le suivi. Lire le rapport. Demande $($addition.id)")
    [IO.File]::WriteAllLines($plan,$lines)
    git add -- $plan
    git commit -qm 'Inscrire la demande synthétique'
    if ($LASTEXITCODE) { throw 'Inscription synthétique impossible.' }
    & $launcher -Avis $addition.id -Decision acceptee -Motif 'Critère inscrit dans le plan synthétique.'
    # Le chronomètre de la fixture simule un lancement antérieur à la vague.
    $sourceClock = '$clock = [Diagnostics.Stopwatch]::StartNew()'
    $offsetClock = @'
$realClock = [Diagnostics.Stopwatch]::StartNew()
$clock = [pscustomobject]@{}
$clock | Add-Member -MemberType ScriptProperty -Name Elapsed -Value {
    $script:realClock.Elapsed + [TimeSpan]::FromHours(26)
}
'@
    $launcherSource = Get-Content -Raw -LiteralPath $launcher
    if (!$launcherSource.Contains($sourceClock)) { throw 'Chronomètre de la fixture introuvable.' }
    $launcherSource.Replace($sourceClock, $offsetClock.TrimEnd()) | Set-Content -NoNewline -LiteralPath $launcher
    git add -- $launcher
    git commit -qm 'Simuler 26 heures déjà écoulées'
    $env:PLAN_TEST_ARRET = '1'
    $consoleLog = Join-Path $fixture 'target/console-vague.log'
    $child = Start-Process -FilePath (Get-Process -Id $PID).Path -ArgumentList @('-NoProfile','-File',$launcher,'-Reprendre','-Parallele','-Moteur',$Moteur) -WorkingDirectory $fixture -PassThru -WindowStyle Hidden -RedirectStandardOutput $consoleLog
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(20)
        do {
            $markers = @(Get-ChildItem target/plan-unique/started -Filter 'stop-*' -File -ErrorAction SilentlyContinue)
            if ($markers.Count -lt 3) { Start-Sleep -Milliseconds 100 }
        } while ($markers.Count -lt 3 -and [DateTime]::UtcNow -lt $deadline)
        if ($markers.Count -ne 3) { throw 'Les trois préparations de test ne démarrent pas.' }
        $status = & $launcher -Etat -Json | ConvertFrom-Json
        if (@($status.demandes | Where-Object { $_.decision.etat -eq 'acceptee' }).Count -ne 2) {
            throw 'Décisions absentes après la frontière.'
        }
        if ($status.lots.'U01.6'.debut -gt $status.lots.'U01.1'.debut) { throw 'Nouvelle priorité ignorée.' }
        if ('U01.9' -notin $status.attente.Id) { throw 'Nouvelle action absente de la file.' }
        $deadline = [DateTime]::UtcNow.AddSeconds(40)
        $heartbeatPattern = '(?m)^26:\d{2}:\d{2} [^\r\n]*U01\.6 [^\r\n]* en cours'
        do {
            $console = Get-Content -LiteralPath $consoleLog -Raw
            if ($console -match $heartbeatPattern) { break }
            if ($child.HasExited) { throw 'La vague est sortie avant le point de progression.' }
            Start-Sleep -Milliseconds 250
        } while ([DateTime]::UtcNow -lt $deadline)
        if ($console -notmatch $heartbeatPattern) { throw 'Point de progression absent de la console.' }
        $jobLog = Get-Content -LiteralPath $status.lots.'U01.6'.stdout -Raw
        if ($jobLog -notmatch 'Événement de préparation U01\.6') { throw 'Événement court absent du journal pendant la préparation.' }
        $pidsToCheck = @($markers | ForEach-Object { [int](Get-Content $_.FullName) })
        & $launcher -Arreter
        if (!$child.WaitForExit(10000)) { throw "Le lanceur ne s'est pas arrêté." }
        foreach ($childPid in $pidsToCheck) {
            if (Get-Process -Id $childPid -ErrorAction SilentlyContinue) { throw "Processus $childPid encore actif." }
        }
        if (!(Test-Path target/plan-unique/arret)) { throw 'Le signal persistant manque.' }
    } finally {
        if (!$child.HasExited) { $child.Kill($true); $child.WaitForExit() }
        Remove-Item Env:PLAN_TEST_ARRET -ErrorAction SilentlyContinue
    }
    Write-Output "Recette parallèle réussie ($Moteur) · $fixture"
} finally {
    $env:PATH = $originalPath
    Pop-Location
}
if ($Moteur -eq 'codex') { & $PSCommandPath -Moteur claude }
