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

`--diagnose-cuda` émet un objet JSON sur la sortie standard et termine avec le code 0 lorsqu’un rapport est produit. Le rapport donne l’état CUDA, la version du runtime et, pour chaque périphérique, le nom, l’indice, la capacité de calcul et la mémoire totale, occupée et disponible en octets. Les précisions `float32`, `float16` et `bfloat16` apparaissent uniquement si un petit produit matriciel synthétique réussit pour chacune. La mesure de mémoire est ponctuelle. L’adaptation des lots utilise une mesure au moment de leur lancement et relève de [AI-007](../docs/action-plan/implementation-plan.md#ai-007).

Avec le worker minimal ou une variante CPU, la commande fournit le même format avec `status: "unavailable"` et un motif. Les motifs distinguent PyTorch absent (`pytorch_missing`), son chargement en échec (`pytorch_load_failed`), une variante CPU (`pytorch_without_cuda`), CUDA indisponible (`cuda_unavailable`), une interrogation en échec (`cuda_probe_failed`) et l’absence de précision utilisable (`cuda_no_usable_precision`). L’inventaire et le catalogue peuvent continuer. Le diagnostic utilise uniquement des tenseurs créés en mémoire. `--check` et la négociation `hello` gardent leur fonctionnement habituel.

## Protocole Rust/Python

Le mode `--stdio` négocie le protocole V1 par la commande `hello`. Il lit `contracts/v1/error-codes.json` dans l’arborescence installée et laisse la sortie standard aux réponses JSON. La commande `infer` sera branchée par AI-003. [Contrat Rust/Python](../docs/requirements/12-interfaces/rust-python-contract.md)

Après la synchronisation du worker et le build React, lancer le test d’échange Rust/Python depuis la racine du dépôt.

```powershell
$env:PHOTO_FINDER_TEST_PYTHON = (Resolve-Path worker/.venv/Scripts/python.exe).Path
cargo test --locked --manifest-path src-tauri/Cargo.toml --test worker_protocol -- --ignored
```
