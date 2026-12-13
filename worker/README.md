# Processus local de Photo Finder

Depuis la racine du dépôt, utiliser uv et Python 3.12 pour recréer l’environnement depuis le verrou et vérifier le lancement.

```powershell
uv --directory worker sync --locked
uv --directory worker run --locked python -m core --check
```

La vérification écrit « Processus local prêt » dans le flux d’erreur standard et termine avec le code 0. Elle utilise la bibliothèque standard et ne reçoit aucune donnée de photothèque. Les dépendances d’inférence relèvent de la tâche AI-001 et le dialogue avec Rust de la tâche ARCH-007.
