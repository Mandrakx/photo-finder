# Processus local de Photo Finder

Depuis la racine du dépôt, utiliser uv et Python 3.12 pour recréer l’environnement depuis le verrou et vérifier le lancement.

```powershell
uv --directory worker sync --locked
uv --directory worker run --locked python -m core --check
```

La vérification écrit « Processus local prêt » dans le flux d’erreur standard et termine avec le code 0. Elle utilise la bibliothèque standard et ne reçoit aucune donnée de photothèque.

Le mode `--stdio` négocie le protocole V1 par la commande `hello`. Il lit `contracts/v1/error-codes.json` dans l’arborescence installée et laisse la sortie standard aux réponses JSON. La commande `infer` sera branchée par AI-003. [Contrat Rust/Python](../docs/requirements/12-interfaces/rust-python-contract.md)

Après la synchronisation du worker et le build React, lancer le test d’échange Rust/Python depuis la racine du dépôt.

```powershell
$env:PHOTO_FINDER_TEST_PYTHON = (Resolve-Path worker/.venv/Scripts/python.exe).Path
cargo test --locked --manifest-path src-tauri/Cargo.toml --test worker_protocol -- --ignored
```
