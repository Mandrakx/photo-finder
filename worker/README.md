# Processus local de Photo Finder

Depuis la racine du dépôt, utiliser uv et Python 3.12 pour recréer l’environnement depuis le verrou et vérifier le lancement.

```powershell
uv --directory worker sync --locked
uv --directory worker run --locked python -m core --check
```

La vérification écrit « Processus local prêt » dans le flux d’erreur standard et termine avec le code 0. Elle utilise la bibliothèque standard et ne reçoit aucune donnée de photothèque.

## Environnements d’inférence

Le [verrou uv](uv.lock) couvre le worker minimal et deux groupes optionnels. `inference-cpu` sert aux essais sans GPU. `inference-cuda` sélectionne la roue officielle PyTorch CUDA 12.8 sous Windows x64. Les groupes sont exclusifs. PyTorch traite les tenseurs et NumPy permet de transférer les pixels des dérivés. Le démarrage normal et les tests du protocole utilisent l’environnement minimal.

Depuis la racine du dépôt, ces commandes créent un environnement CPU distinct et vérifient la conversion d’un tableau synthétique et le produit scalaire associé.

~~~powershell
$previousUvProjectEnvironment = $env:UV_PROJECT_ENVIRONMENT
$env:UV_PROJECT_ENVIRONMENT = Join-Path (Resolve-Path worker).Path 'target/inference-cpu'
try {
    uv --directory worker sync --locked --group inference-cpu
    if ($LASTEXITCODE -eq 0) {
        uv --directory worker run --locked --offline --group inference-cpu python -B -c "import numpy as np; import torch; x = torch.from_numpy(np.arange(4)); assert torch.version.cuda is None and (x @ x).item() == 14"
    }
} finally {
    $env:UV_PROJECT_ENVIRONMENT = $previousUvProjectEnvironment
}
~~~

Sous Windows x64, sélectionner `--group inference-cuda` dans un environnement distinct pour la variante CUDA. Les groupes d’inférence installent les bibliothèques et leurs dépendances. Les poids des modèles relèvent de [AI-005](../docs/action-plan/implementation-plan.md#ai-005).

## Diagnostic CUDA

Depuis la racine du dépôt, ces commandes installent le groupe CUDA et interrogent le périphérique avec PyTorch.

~~~powershell
$previousUvProjectEnvironment = $env:UV_PROJECT_ENVIRONMENT
$env:UV_PROJECT_ENVIRONMENT = Join-Path (Resolve-Path worker).Path 'target/inference-cuda'
try {
    uv --directory worker sync --locked --group inference-cuda
    if ($LASTEXITCODE -eq 0) {
        uv --directory worker run --locked --offline --group inference-cuda python -B -m core --diagnose-cuda
    }
} finally {
    $env:UV_PROJECT_ENVIRONMENT = $previousUvProjectEnvironment
}
~~~

`--diagnose-cuda` émet un objet JSON sur la sortie standard et termine avec le code 0 lorsqu’un rapport est produit. Le rapport donne l’état CUDA, la version du runtime et, pour chaque périphérique, le nom, l’indice, la capacité de calcul et la mémoire totale, occupée et disponible en octets. Les précisions `float32`, `float16` et `bfloat16` apparaissent uniquement si un petit produit matriciel synthétique réussit pour chacune. La mesure de mémoire est ponctuelle.

Avec le worker minimal ou une variante CPU, la commande fournit le même format avec `status: "unavailable"` et un motif. Les motifs distinguent PyTorch absent (`pytorch_missing`), son chargement en échec (`pytorch_load_failed`), une variante CPU (`pytorch_without_cuda`), CUDA indisponible (`cuda_unavailable`), une interrogation en échec (`cuda_probe_failed`) et l’absence de précision utilisable (`cuda_no_usable_precision`). L’inventaire et le catalogue peuvent continuer. Le diagnostic utilise uniquement des tenseurs créés en mémoire. `--check` et la négociation `hello` gardent leur fonctionnement habituel.

## Budget de mémoire GPU

Un backend instancie un [`VramPool`](core/vram.py) par périphérique avec le plafond du worker et la réserve de mémoire libre, exprimés en octets. Il fournit la mesure et une fonction de déchargement. L’adaptateur `measure_torch_cuda` consulte la mémoire disponible et la mémoire réservée par l’allocateur PyTorch sans relancer les calculs du diagnostic.

Le backend obtient un modèle et réserve la mémoire de travail avec `with pool.use((model, version), model_bytes=…, workspace_bytes=…, load=…)`. Il conserve le modèle uniquement pendant le bloc. L’admission utilise des estimations conservatrices, renouvelle la mesure après chaque déchargement et vérifie aussi l’occupation réelle après chargement. Les modèles inactifs les moins récemment utilisés sont déchargés en premier. Les modèles prêtés et les réservations de travail restent protégés jusqu’à la sortie du bloc, y compris si l’inférence échoue.

Le déchargement doit libérer les ressources GPU du modèle fourni par le backend. Les fonctions de mesure, de chargement et de déchargement s’exécutent pendant l’admission et doivent rester indépendantes du pool. Un dépassement renvoie `VramBudgetExceeded`. Une mesure en échec ou un déchargement incertain renvoie `VramStateError`. Après un déchargement en échec, le pool exige une réinitialisation du backend. Le dimensionnement des lots et la reprise après saturation sont suivis par [AI-008](../docs/action-plan/implementation-plan.md#ai-008) et [AI-010](../docs/action-plan/implementation-plan.md#ai-010).

## Protocole Rust/Python

Le mode `--stdio` négocie le protocole V1 par la commande `hello`. Il lit `contracts/v1/error-codes.json` dans l’arborescence installée et laisse la sortie standard aux réponses JSON. Avec un backend d’inférence enregistré, `hello` annonce ses modèles et périphériques. Le mode standard démarre avec des listes vides et refuse les appels `infer`. Le raccordement au moteur est suivi par [AI-004](../docs/action-plan/implementation-plan.md#ai-004), après la preuve de confinement [SEC-006](../docs/action-plan/implementation-plan.md#sec-006).

La boucle `infer` appelle le backend pour chaque élément valide d’un lot et rend les sorties dans l’ordre des identifiants reçus. Une entrée peut contenir un texte ou un jeton de dérivé. Un élément adressable mais invalide reçoit une erreur indépendante. Un lot dont les identifiants sont absents, invalides ou dupliqués est refusé avant calcul. Une réponse qui dépasserait 64 Kio reçoit une erreur corrélée à la demande. La fermeture propre du flux d’entrée arrête le processus. Les tests injectent un backend synthétique qui utilise uniquement des valeurs en mémoire. [Contrat Rust/Python](../docs/requirements/12-interfaces/rust-python-contract.md)

Depuis la racine du dépôt, vérifier les trames synthétiques et le refus du lanceur de production.

```powershell
uv --directory worker run --locked --with pytest python -B -m pytest tests -p no:cacheprovider
cargo test --locked --manifest-path src-tauri/Cargo.toml --test worker_launch
```

La recette Windows prépare un déploiement isolé dans `src-tauri/target` avec une copie de CPython 3.12 et le worker courant. Elle vérifie la négociation, les réponses corrélées et les droits sur une source synthétique.

```powershell
$pythonHome = (Get-Content worker/.venv/pyvenv.cfg | Select-String "^home = ").Line.Substring(7)
./src-tauri/tests/qualify-worker.ps1 -PythonHome $pythonHome
```

En production, installer `worker-runtime` à côté de l’exécutable avec CPython, `worker/core` et `contracts/v1/error-codes.json`. Le profil restreint doit pouvoir lire et exécuter ce runtime. Le lanceur refuse une session non vérifiée avec `UNSAFE_DESTINATION`. [SEC-006](../docs/action-plan/implementation-plan.md#sec-006)

### Préparer le Python embarqué pour Windows x64

Depuis la racine du dépôt, sous PowerShell 7.4 ou ultérieur, passer au script une copie locale du ZIP officiel CPython 3.12.10 pour AMD64. Le script compare le SHA-256 aux métadonnées publiées, extrait la distribution avec sa licence dans un nouveau dossier sous `target`, puis y copie le worker et le registre d’erreurs. La préparation et la vérification fonctionnent hors ligne. [Archive embarquée](https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip) · [Condensat publié](https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip.sigstore)

```powershell
./worker/distribution/prepare-runtime.ps1 -Archive C:/build-inputs/python-3.12.10-embed-amd64.zip
```

Le script affiche le chemin de `worker-runtime` après une réponse corrélée à `hello` V1. Il lance le `python.exe` du dossier avec les arguments du lanceur Rust et un PATH vide.

Pour que l’exécutable de développement (`target/debug/photo-finder.exe`) puisse analyser les photos, installer à côté de lui un runtime préparé et complété des modèles, puis le qualifier sur place :

```powershell
./src-tauri/tests/install-dev-runtime.ps1 -Runtime <dossier>/worker-runtime
```

Pour vérifier le lancement sous LPAC, exécuter la recette sur un hôte Windows x64 qui autorise la création du profil restreint. Elle prépare le même ZIP, copie le runtime à côté du binaire de test Rust et ajoute les sondes uniquement dans cette copie. Elle attribue les droits de lecture et d’exécution au profil restreint, vérifie la négociation du lanceur de production et compare la source synthétique avant et après le test.

```powershell
./src-tauri/tests/qualify-worker.ps1 -Archive C:/build-inputs/python-3.12.10-embed-amd64.zip
```
