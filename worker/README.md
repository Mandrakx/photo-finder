# Processus local de Photo Finder

Depuis la racine du dépôt, utiliser uv et Python 3.12 pour recréer l’environnement depuis le verrou et vérifier le lancement.

```powershell
uv --directory worker sync --locked
uv --directory worker run --locked python -m core --check
```

La vérification écrit « Processus local prêt » dans le flux d’erreur standard et termine avec le code 0. Elle utilise la bibliothèque standard et ne reçoit aucune donnée de photothèque.

Le mode `--stdio` négocie le protocole V1 par la commande `hello`. Il lit `contracts/v1/error-codes.json` dans l’arborescence installée et laisse la sortie standard aux réponses JSON. La commande `infer` sera branchée par AI-003. [Contrat Rust/Python](../docs/requirements/12-interfaces/rust-python-contract.md)

Depuis la racine du dépôt, vérifier les trames synthétiques et le refus du lanceur de production.

```powershell
uv --directory worker run --locked --with pytest python -B -m pytest tests -p no:cacheprovider
cargo test --locked --manifest-path src-tauri/Cargo.toml --test worker_launch
```

Le test Python exerce le protocole sur des flux en mémoire. Le point d’entrée Rust `start_worker` refuse l’ouverture d’une session tant que le déploiement Windows confiné reste à valider. [SEC-006](../docs/action-plan/implementation-plan.md#sec-006)
