#Requires -Version 7.2
# Dépôt synthétique et doublure locale du CLI, sans requête au modèle.
$ErrorActionPreference = 'Stop'
function Assert-Equal($actual,$expected) {
    if ($actual -ne $expected) { throw "Attendu [$expected], obtenu [$actual]" }
}
$fixture = Join-Path ([IO.Path]::GetTempPath()) ("photo-finder-plan-" + [guid]::NewGuid())
$docs = New-Item -ItemType Directory -Path "$fixture/docs/action-plan" -Force
$bin = New-Item -ItemType Directory -Path "$fixture/bin" -Force
$npm = New-Item -ItemType Directory -Path "$bin/node_modules/@openai/codex/bin" -Force
Copy-Item "$PSScriptRoot/lancer-plan-unique.ps1","$PSScriptRoot/contexte-lot.ps1","$PSScriptRoot/controler-lot.ps1","$PSScriptRoot/pilotage-plan-unique.ps1" $docs
Copy-Item "$PSScriptRoot/contexte-parallele.ps1" $docs
'## Lots exécutables par le lanceur' | Set-Content "$docs/implementation-parallele.md"
1..12 | ForEach-Object { '- [ ] **U{0:D2} — Résultat synthétique**' -f $_ } | Set-Content "$docs/plan-action-unique.md"
'' | Set-Content "$docs/agent-coordination.md","$docs/implementation-plan.md"
'target/' | Set-Content "$fixture/.gitignore"
$launcher = "$docs/lancer-plan-unique.ps1"
$check = "$docs/controler-lot.ps1"
$originalPath = $env:PATH
$node = (Get-Command node.exe).Source
$git = (Get-Command git.exe).Source
New-Item -ItemType File -Path "$bin/codex.cmd" | Out-Null
@"
const fs = require('fs');
const args = process.argv.slice(2);
const prompt = fs.readFileSync(0,'utf8');
if (!args.includes('--json') || !args.includes('gpt-6.2-sol') || !prompt.includes('Résultat synthétique')) process.exit(12);
const report = args[args.indexOf('--output-last-message')+1];
const path = require('path');
const dir = path.dirname(report);
if (process.env.PLAN_TEST_ARRET === '1') {
  fs.writeFileSync(path.join(dir, 'en-cours'), String(process.pid));
  const marker = path.join(dir, 'controle-actif');
  const program = "require('fs').writeFileSync(process.argv[1], String(process.pid)); setInterval(() => {}, 1000)";
  const script = './docs/action-plan/controler-lot.ps1';
  const quote = value => "'" + value.replaceAll("'", "''") + "'";
  const command = "& " + quote(script) + " -Phase Integration -Commande " + quote(process.execPath) +
    " -Arguments @('-e'," + quote(program) + "," + quote(marker) + ")";
  require('child_process').execFileSync(process.env.PLAN_TEST_PWSH, ['-NoProfile', '-Command', command]);
  return;
}
const scenario = process.env.PLAN_TEST_SCENARIO;
if (scenario) {
  fs.appendFileSync(path.join(dir,'scenario-calls'), scenario + '\n');
  const plan = 'docs/action-plan/plan-action-unique.md';
  if (scenario === 'cocher' || scenario === 'integrer') {
    fs.writeFileSync(plan, fs.readFileSync(plan,'utf8').replace('- [ ] **U01 —','- [x] **U01 —'));
    if (scenario === 'integrer') require('child_process').execFileSync('git.exe',
      ['-c','user.name=Fixture','-c','user.email=fixture@example.invalid','commit','-qam','U01']);
    fs.writeFileSync(path.join(dir,'pause'),'pause');
  }
  if (scenario === 'criteres') {
    const text = fs.readFileSync(plan, 'utf8');
    const criterion = text.includes('[ ] **U01.1**') ? 'U01.1' : 'U01.2';
    fs.writeFileSync(plan, text.replace('[ ] **' + criterion + '**', '[x] **' + criterion + '**'));
    require('child_process').execFileSync('git.exe',
      ['-c','user.name=Fixture','-c','user.email=fixture@example.invalid','commit','-qam',criterion]);
    if (criterion === 'U01.2') fs.writeFileSync(path.join(dir,'pause'),'pause');
  }
  if (scenario === 'resilience') {
    if (prompt.includes('**U01.1**')) {
      fs.writeFileSync(report, 'BLOCAGE_EXTERNE\nRessource propre à U01.1');
      return;
    }
    if (!prompt.includes('**U02.1**')) process.exit(19);
    fs.writeFileSync(plan, fs.readFileSync(plan,'utf8').replace('[ ] **U02.1**', '[x] **U02.1**'));
    require('child_process').execFileSync('git.exe',
      ['-c','user.name=Fixture','-c','user.email=fixture@example.invalid','commit','-qam','U02.1']);
  }
  if (scenario === 'prerequis' || scenario === 'prerequisBloque') {
    const implementation = 'docs/action-plan/implementation-plan.md';
    const id = prompt.match(/Objectif courant .*?\*\*((?:FAC-\d{3}|U01\.1))\*\*/)?.[1];
    if (!id) process.exit(19);
    if (scenario === 'prerequisBloque') {
      if (id !== 'FAC-001') process.exit(20);
      fs.writeFileSync(report, 'BLOCAGE_EXTERNE\nCorpus manquant pour le test');
      return;
    }
    if (id === 'U01.1') {
      fs.writeFileSync(plan, fs.readFileSync(plan,'utf8').replace('[ ] **U01 —','[x] **U01 —').replace('[ ] **U01.1**','[x] **U01.1**'));
    } else {
      const text = fs.readFileSync(implementation,'utf8');
      const title = '**Résultat synthétique ' + id + '**';
      fs.writeFileSync(implementation, text.replace(new RegExp('- \\[ \\] ' + title.replaceAll('*', '\\*') + ' ([^\\r\\n]+) (TODO|REVIEW)'),
        (line, details) => '- [x] ' + title + ' ' + details + ' DONE'));
    }
    require('child_process').execFileSync('git.exe',
      ['-c','user.name=Fixture','-c','user.email=fixture@example.invalid','commit','-qam',id]);
  }
  const reports = { diagnostic: 'DIAGNOSTIC_REQUIS\nTest T.' };
  fs.writeFileSync(report, reports[scenario] || 'Rapport ordinaire');
  return;
}
const file = path.join(dir,'calls');
const n = fs.existsSync(file) ? Number(fs.readFileSync(file))+1 : 1;
fs.writeFileSync(file,String(n));
if (n === 1) {console.log(JSON.stringify({type:'turn.failed',error:{message:'503 temporarily unavailable'}}));process.exit(1);}
console.log(JSON.stringify({type:'turn.completed',usage:{input_tokens:100,cached_input_tokens:70,output_tokens:8}}));
if (n === 5) process.exit(0);
if (n === 6) { console.error('invalid credentials'); process.exit(1); }
if (n === 7) { fs.writeFileSync(report,'BLOCAGE_EXTERNE\nRessource absente'); process.exit(0); }
fs.writeFileSync(report,n === 2 ? 'DIAGNOSTIC_REQUIS\nTest T, diff D, hypothèse H.' : 'EFFORT_SUIVANT=low');
if(n === 4) fs.writeFileSync(path.join(dir,'pause'),'pause');
"@ | Set-Content "$npm/codex.js"
# Doublure Claude, ajoutée au PATH seulement après le test du client absent.
$binClaude = New-Item -ItemType Directory -Path "$fixture/bin-claude" -Force
$claudeJs = New-Item -ItemType Directory -Path "$binClaude/node_modules/@anthropic-ai/claude-code" -Force
New-Item -ItemType File -Path "$binClaude/claude.cmd" | Out-Null
@'
const fs = require('fs');
const path = require('path');
const args = process.argv.slice(2);
const prompt = fs.readFileSync(0, 'utf8');
const logs = path.dirname(process.env.PHOTO_FINDER_PLAN_ARRET);
fs.writeFileSync(path.join(logs, 'claude-args.json'), JSON.stringify(args));
if (!prompt.includes('Résultat synthétique')) process.exit(12);
const mode = process.env.PLAN_TEST_CLAUDE || '';
if (mode === 'arret') {
  fs.writeFileSync(path.join(logs, 'claude-en-cours'), String(process.pid));
  setInterval(() => {}, 1000);
  return;
}
if (mode === 'erreur') {
  console.log(JSON.stringify({ type: 'result', subtype: 'error_during_execution', is_error: true,
    result: 'API Error: 404 model not found: ' + args[args.indexOf('--model') + 1] }));
  process.exit(1);
}
console.log(JSON.stringify({ type: 'system', subtype: 'init' }));
console.log(JSON.stringify({ type: 'result', subtype: 'success', is_error: false, result: 'Rapport Claude\nEFFORT_SUIVANT=low',
  usage: { input_tokens: 10, cache_read_input_tokens: 90, cache_creation_input_tokens: 5, output_tokens: 7 } }));
fs.writeFileSync(path.join(logs, 'pause'), 'pause');
'@ | Set-Content "$claudeJs/cli.js"
Push-Location $fixture
try {
    # Le PATH de la recette ne doit jamais résoudre un vrai client Codex.
    $env:PATH = "$bin;$(Split-Path $git);$(Split-Path $node);$env:SystemRoot/system32"
    if (Get-Command codex.exe,claude.exe -ErrorAction SilentlyContinue) { throw 'Fixture non isolée des CLI réels.' }
    git init -q -b main
    git add .
    git -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm initial
    if ($LASTEXITCODE) { throw 'Initialisation Git de la fixture impossible.' }
    & $launcher -Pause
    & $launcher
    Assert-Equal (Test-Path target/plan-unique/calls) $false
    $startMessages = & $launcher -Reprendre -Parallele 6>&1
    if (($startMessages | Out-String) -notmatch 'U01 · session codex démarrée · mode séquentiel, moins de deux lots compatibles') {
        throw 'Démarrage séquentiel silencieux après une demande de préparation parallèle.'
    }
    $rows = @(Get-Content target/plan-unique/mesures.jsonl | ConvertFrom-Json)
    Assert-Equal ($rows.effort -join ',') 'medium,medium,high,low'
    Assert-Equal $rows[2].usage.cache 70
    Assert-Equal $rows[0].usage $null
    & $launcher
    Assert-Equal (Get-Content target/plan-unique/calls) '4'
    & $launcher -Reprendre -Effort medium
    $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
    if ($snapshot.lots.U01.motif -notmatch 'passation manquante') { throw 'Passation manquante non reportée.' }
    try { & $launcher; throw 'Erreur permanente ignorée.' }
    catch { if ($_.Exception.Message -notmatch 'invalid credentials') { throw } }
    & $launcher
    $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
    Assert-Equal "$($snapshot.etat) $($snapshot.lots.U01.etat)" 'en_attente reporte'
    Assert-Equal (Get-Content target/plan-unique/calls) '7'
    $params = @{Phase='Integration';Commande=$node;Arguments=@('-e','console.log(42)');ContexteStable='fixture-v1'}
    $first = & $check @params
    $cached = & $check @params
    if ($first -notmatch '^Succès \(' -or $cached -notmatch 'réutilisé') { throw 'Preuve absente.' }
    if ((& $check @params -Rejouer) -match 'réutilisé') { throw 'Rejeu omis.' }
    'modifié' | Add-Content "$docs/implementation-plan.md"
    if ((& $check @params) -match 'réutilisé') { throw 'Preuve périmée réutilisée.' }
    try { & $check -Phase Cible -Commande $node -Arguments @('-e','process.exit(7)'); throw 'Échec ignoré.' }
    catch { if ($_.Exception.Message -notmatch 'Échec 7') { throw } }
    $env:PLAN_TEST_ARRET = '1'
    $env:PLAN_TEST_PWSH = (Get-Process -Id $PID).Path
    $child = Start-Process -FilePath (Get-Process -Id $PID).Path -ArgumentList @('-NoProfile','-File', $launcher) -WorkingDirectory $fixture -PassThru -WindowStyle Hidden
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(20)
        while (!(Test-Path target/plan-unique/controle-actif) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 100 }
        if (!(Test-Path target/plan-unique/controle-actif)) { throw 'Le contrôle de test ne démarre pas.' }
        $codexPid = [int](Get-Content target/plan-unique/en-cours)
        $controlPid = [int](Get-Content target/plan-unique/controle-actif)
        $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
        Assert-Equal $snapshot.etat 'en_cours'
        Assert-Equal $snapshot.lots.U01.etat 'en_cours'
        Assert-Equal $snapshot.lots.U01.phase 'controle'
        & $launcher -Arreter
        if (!$child.WaitForExit(10000)) { throw "Le lanceur ne s'est pas arrêté." }
        if (Get-Process -Id $codexPid,$controlPid -ErrorAction SilentlyContinue) { throw 'Un processus enfant est encore actif.' }
        if (!(Test-Path target/plan-unique/arret)) { throw 'Le signal persistant manque.' }
        $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
        Assert-Equal $snapshot.etat 'arretee'
        Assert-Equal $snapshot.lots.U01.etat 'interrompu'
        Assert-Equal $snapshot.lots.U01.suiviControles[0].etat 'interrompu'
        try { & $launcher -Reprendre; throw 'Reprise après arrêt sans vérification acceptée.' }
        catch { if ($_.Exception.Message -notmatch 'Arrêt précédent ou demandé') { throw } }
    } finally {
        if (!$child.HasExited) { $child.Kill($true); $child.WaitForExit() }
        Remove-Item Env:PLAN_TEST_ARRET -ErrorAction SilentlyContinue
        Remove-Item Env:PLAN_TEST_PWSH -ErrorAction SilentlyContinue
    }

    # Contrats de la section 8 sur dépôt synthétique.
    Remove-Item -LiteralPath target/plan-unique/arret
    $planFile = 'docs/action-plan/plan-action-unique.md'
    function Get-NewMeasures([int]$Skip) { @(Get-Content target/plan-unique/mesures.jsonl | Select-Object -Skip $Skip | ConvertFrom-Json) }
    function Assert-LauncherError([string]$Pattern, [hashtable]$Arguments = @{}) {
        try { & $launcher @Arguments; throw "Erreur attendue : $Pattern" }
        catch { if ($_.Exception.Message -notmatch $Pattern) { throw } }
    }
    git switch -q -c autre
    Assert-LauncherError "branche actuelle : 'autre'"
    git switch -q main
    $held = [IO.File]::Open((Join-Path $fixture 'target/priorites/session.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
    try { Assert-LauncherError 'détient le verrou' } finally { $held.Dispose() }
    $lines = Get-Content $planFile
    @($lines[1], $lines[0]) + $lines[2..11] | Set-Content $planFile
    Assert-LauncherError 'ordre des jalons invalide' @{ Reprendre=$true }
    git checkout -q -- $planFile
    $count = @(Get-Content target/plan-unique/mesures.jsonl).Count

    $env:PLAN_TEST_SCENARIO = 'ordinaire'
    & $launcher -Reprendre
    $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
    if ($snapshot.lots.U01.motif -notmatch 'Trois sessions sans nouveau résultat validé') { throw 'Stagnation non reportée.' }
    Assert-Equal (Get-NewMeasures $count).Count 3
    $count += 3
    $env:PLAN_TEST_SCENARIO = 'diagnostic'
    & $launcher -Reprendre
    $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
    if ($snapshot.lots.U01.motif -notmatch 'Diagnostic à reprendre') { throw 'Diagnostic non reporté.' }
    Assert-Equal ((Get-NewMeasures $count).effort -join ',') 'medium,high'
    $count += 2
    & $launcher -Reprendre -Effort medium
    Assert-Equal (Get-NewMeasures $count).Count 1
    $count += 1

    # Coché dans le checkout seulement : la sélection avance, la mesure ne valide rien.
    $env:PLAN_TEST_SCENARIO = 'cocher'
    & $launcher -Reprendre
    $row = Get-NewMeasures $count
    Assert-Equal "$($row.jalon) [$($row.valides -join ',')]" 'U01 []'
    $count += 1
    if ((& $launcher -Simulation | Select-Object -First 1) -notmatch '\*\*U02 —') { throw 'La sélection ne suit pas le checkout.' }
    git checkout -q -- $planFile

    @($lines[0], '  - [ ] **U01.1** Résultat synthétique 1.', '  - [ ] **U01.2** Résultat synthétique 2.') + $lines[1..11] |
        Set-Content $planFile
    git -c user.name=Fixture -c user.email=fixture@example.invalid commit -qam 'Critères numérotés'
    $env:PLAN_TEST_SCENARIO = 'criteres'
    $progress = (& $launcher -Reprendre 6>&1) | Out-String
    foreach ($expected in @(
        'U01.1 · session codex démarrée · mode séquentiel · total depuis le démarrage : 0 tâche(s) validée(s)'
        'U01.2 · session codex démarrée · mode séquentiel · total depuis le démarrage : 1 tâche(s) validée(s)'
        'Total depuis le démarrage : 2 tâche(s) validée(s)'
    )) {
        if (!$progress.Contains($expected)) { throw "Progression absente : $expected" }
    }
    Assert-Equal ((Get-NewMeasures $count).valides -join ',') 'U01.1,U01.2'
    $count += 2
    $lines | Set-Content $planFile
    git -c user.name=Fixture -c user.email=fixture@example.invalid commit -qam 'Jalons sans critères numérotés'

    $env:PLAN_TEST_SCENARIO = 'integrer'
    & $launcher -Reprendre
    Assert-Equal ((Get-NewMeasures $count).valides -join ',') 'U01'
    $count += 1

    # Plan terminé : aucune session.
    (Get-Content $planFile) -replace '^- \[ \]','- [x]' | Set-Content $planFile
    & $launcher -Reprendre
    Assert-Equal @(Get-Content target/plan-unique/mesures.jsonl).Count $count
    git checkout -q -- $planFile
    Remove-Item Env:PLAN_TEST_SCENARIO

    # Moteur Claude : client absent, valeurs par défaut, rapport, erreur explicite, arrêt et reprise.
    $codexCalls = Get-Content target/plan-unique/calls
    Assert-LauncherError 'Client Claude introuvable' @{ Reprendre=$true; Moteur='claude' }
    $env:PATH = "$binClaude;$env:PATH"
    & $launcher -Reprendre -Moteur claude
    Assert-Equal ((Get-Content target/plan-unique/claude-args.json | ConvertFrom-Json) -join ' ') '-p --output-format stream-json --verbose --model claude-sonnet-5-5 --effort medium --permission-mode auto'
    $row = Get-NewMeasures $count
    Assert-Equal "$($row.moteur) $($row.modele) $($row.effort) $($row.rapport)" 'claude claude-sonnet-5-5 medium présent'
    Assert-Equal "$($row.usage.input) $($row.usage.cache) $($row.usage.sortie)" '105 90 7'
    if ((Get-Content "target/plan-unique/$($row.session).md" -Raw) -notmatch '(?m)^EFFORT_SUIVANT=low$') { throw 'Rapport Claude non collecté.' }
    if ((Get-Content target/plan-unique/sessions.log -Tail 1) -notmatch 'Claude claude-sonnet-5-5 medium') { throw 'Moteur absent du journal.' }
    $count += 1
    $env:PLAN_TEST_CLAUDE = 'erreur'
    Assert-LauncherError 'Claude claude-absent medium .*model not found: claude-absent' @{ Reprendre=$true; Moteur='claude'; Modele='claude-absent' }
    $count += 1
    Assert-Equal (Get-Content target/plan-unique/calls) $codexCalls
    $env:PLAN_TEST_CLAUDE = 'arret'
    $child = Start-Process -FilePath (Get-Process -Id $PID).Path -ArgumentList @('-NoProfile','-File',$launcher,'-Reprendre','-Moteur','claude') -WorkingDirectory $fixture -PassThru -WindowStyle Hidden
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(20)
        while (!(Test-Path target/plan-unique/claude-en-cours) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 100 }
        if (!(Test-Path target/plan-unique/claude-en-cours)) { throw 'La session Claude ne démarre pas.' }
        $claudePid = [int](Get-Content target/plan-unique/claude-en-cours)
        & $launcher -Arreter
        if (!$child.WaitForExit(10000)) { throw "Le lanceur Claude ne s'est pas arrêté." }
        if (Get-Process -Id $claudePid -ErrorAction SilentlyContinue) { throw 'Le client Claude est encore actif.' }
        $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
        Assert-Equal "$($snapshot.etat) $($snapshot.moteur) $($snapshot.lots.U02.etat)" 'arretee claude interrompu'
    } finally {
        if (!$child.HasExited) { $child.Kill($true); $child.WaitForExit() }
    }
    Remove-Item -LiteralPath target/plan-unique/arret
    $env:PLAN_TEST_CLAUDE = ''
    & $launcher -Reprendre -Moteur claude
    $row = @(Get-NewMeasures $count)[-1]
    Assert-Equal "$($row.moteur) $($row.jalon) $($row.rapport)" 'claude U02 présent'

    # U06.2 signale les prérequis dans la simulation et bloque avant le CLI.
    1..12 | ForEach-Object {
        $state = if ($_ -lt 6) { 'x' } else { ' ' }
        "- [$state] **U{0:D2} — Résultat synthétique**" -f $_
        if ($_ -eq 6) { '  - [ ] **U06.2** Qualifier les modèles.' }
    } | Set-Content $planFile
    $runtime = Join-Path $fixture 'runtime de recette/worker-runtime'
    $simulation = (& $launcher -Simulation -RuntimeModeles $runtime | Where-Object { $_ -is [string] }) -join "`n"
    foreach ($missing in 'scrfd/model.onnx','arcface/model.onnx','python.exe','yunet/model.onnx','modeles-recette.json') {
        if (!$simulation.Contains($missing)) { throw "Prérequis absent du diagnostic : $missing" }
    }
    & $launcher -Reprendre -RuntimeModeles $runtime
    Assert-Equal (Get-Content target/plan-unique/calls) $codexCalls
    $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
    Assert-Equal "$($snapshot.etat) $($snapshot.lots.'U06.2'.phase)" 'en_attente prerequis'
    Assert-Equal $snapshot.lots.'U06.2'.rapport $null

    $fixtureModels = Join-Path $fixture 'worker/faces/fixtures'
    New-Item -ItemType Directory -Path $fixtureModels,"$runtime/scrfd","$runtime/arcface","$runtime/yunet" -Force | Out-Null
    $weights = @{}
    foreach ($kind in 'scrfd','arcface') {
        $name = "${kind}_rgb_probe.onnx"
        Copy-Item (Join-Path $PSScriptRoot "../../worker/faces/fixtures/$name") $fixtureModels
        Copy-Item (Join-Path $fixtureModels $name) "$runtime/$kind/model.onnx"
        $weights[$kind] = @{sha256=('0' * 64); provenance='Fixture'; usage='Recette synthétique'}
    }
    'fixture' | Set-Content "$runtime/python.exe","$runtime/yunet/model.onnx","$runtime/scrfd/model.onnx"
    $weights | ConvertTo-Json | Set-Content "$runtime/modeles-recette.json"
    $simulation = (& $launcher -Simulation -RuntimeModeles $runtime | Where-Object { $_ -is [string] }) -join "`n"
    if (!$simulation.Contains('SHA-256 différent du manifeste pour scrfd/model.onnx') -or
        !$simulation.Contains('Modèle arcface synthétique')) { throw 'Poids invalides acceptés.' }
    # Un rapport local reporte uniquement le lot concerné. Les autres critères
    # déclarés avancent selon leurs prérequis, même dans un autre jalon.
    1..12 | ForEach-Object {
        '- [ ] **U{0:D2} — Résultat synthétique**' -f $_
        if ($_ -eq 1) {
            '  - [ ] **U01.1** Résultat synthétique bloqué.'
            '  - [ ] **U01.2** Résultat synthétique dépendant.'
        }
        if ($_ -eq 2) { '  - [ ] **U02.1** Résultat synthétique indépendant.' }
    } | Set-Content $planFile
    @('## Prérequis des lots séquentiels', '| U01.2 | U01.1 |', '| U02.1 | - |') |
        Set-Content "$docs/implementation-parallele.md"
    git add -- $planFile docs/action-plan/implementation-parallele.md
    git -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm 'Dépendances synthétiques'
    $count = @(Get-Content target/plan-unique/mesures.jsonl).Count
    $env:PLAN_TEST_SCENARIO = 'resilience'
    & $launcher -Reprendre
    Assert-Equal ((Get-NewMeasures $count).jalon -join ',') 'U01,U02'
    $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
    Assert-Equal "$($snapshot.etat) $($snapshot.lots.'U01.1'.etat) $($snapshot.lots.'U01.2'.etat) $($snapshot.lots.'U02.1'.etat)" 'en_attente reporte en_attente valide'
    Assert-Equal ($snapshot.valides -join ',') 'U02.1'
    if (!(Test-Path -LiteralPath $snapshot.lots.'U01.1'.rapport)) { throw 'Rapport du lot reporté introuvable.' }

    # La sélection remonte les dépendances V1, y compris les fiches en revue.
    1..12 | ForEach-Object {
        $check = if ($_ -eq 1) { ' ' } else { 'x' }
        "- [$check] **U{0:D2} — Résultat synthétique**" -f $_
        if ($_ -eq 1) { '  - [ ] **U01.1** Résultat synthétique à débloquer.' }
    } | Set-Content $planFile
    @('## Prérequis des lots séquentiels', '| U01.1 | FAC-006, FAC-011 |') |
        Set-Content "$docs/implementation-parallele.md"
    @'
### FAC-001

- [ ] **Résultat synthétique FAC-001** · A5 · P0 · S · TODO
  - Prérequis — Aucun

### FAC-002

- [ ] **Résultat synthétique FAC-002** · A5 · P0 · S · TODO
  - Prérequis — [FAC-001](#fac-001)

### FAC-005

- [ ] **Résultat synthétique FAC-005** · A5 · P0 · S · TODO
  - Prérequis — [FAC-002](#fac-002)

### FAC-006

- [ ] **Résultat synthétique FAC-006** · A5 · P0 · S · TODO
  - Prérequis — [FAC-005](#fac-005), [FAC-002](#fac-002)

### FAC-011

Une preuve déjà produite attend la revue.

- [ ] **Résultat synthétique FAC-011** · A5 · P0 · S · REVIEW
  - Prérequis — [FAC-002](#fac-002)
'@ | Set-Content "$docs/implementation-plan.md"
    git add -- $planFile docs/action-plan/implementation-parallele.md docs/action-plan/implementation-plan.md
    git -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm 'Chaîne V1 synthétique'
    $count = @(Get-Content target/plan-unique/mesures.jsonl).Count
    if ((& $launcher -Simulation | Out-String) -notmatch 'Mission de prérequis prioritaire : FAC-001 · pour U01.1') {
        throw 'Premier prérequis absent de la simulation.'
    }
    Assert-Equal @(Get-NewMeasures $count).Count 0
    $env:PLAN_TEST_SCENARIO = 'prerequisBloque'
    & $launcher -Reprendre
    Assert-Equal ((Get-NewMeasures $count).lot -join ',') 'FAC-001'
    $snapshot = & $launcher -Etat -Json | ConvertFrom-Json
    Assert-Equal "$($snapshot.etat) $($snapshot.lots.'FAC-001'.etat) $($snapshot.lots.'U01.1'.etat)" 'en_attente reporte en_attente'
    $count++
    $env:PLAN_TEST_SCENARIO = 'prerequis'
    & $launcher -Reprendre
    $rows = @(Get-NewMeasures $count)
    Assert-Equal ($rows.lot -join ',') 'FAC-001,FAC-002,FAC-005,FAC-006,FAC-011,U01.1'
    Assert-Equal (($rows | Where-Object phase -eq 'prerequis_v1').debloque -join ',') 'U01.1,U01.1,U01.1,U01.1,U01.1'
    Assert-Equal ($rows.valides -join ',') 'FAC-001,FAC-002,FAC-005,FAC-006,FAC-011,U01.1,U01'
    Write-Output "Recette réussie · $fixture"
} finally { $env:PATH=$originalPath; Remove-Item Env:PLAN_TEST_SCENARIO,Env:PLAN_TEST_CLAUDE -ErrorAction SilentlyContinue; Pop-Location }
