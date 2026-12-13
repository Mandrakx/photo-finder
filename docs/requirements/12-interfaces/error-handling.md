# REQ-API-005 — Erreurs et reprises

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-009, IDX-012, AI-010, DIST-003
- ADR — ADR-0004, ADR-0015, ADR-0020

Une erreur contient `code` stable, `message` affichable en français, `retryable` booléen et `correlation_id` opaque. Rust traduit les erreurs techniques et retire les chemins, requêtes, données personnelles et sorties brutes.

| Code | Comportement |
|---|---|
| `INVALID_REQUEST`, `VERSION_MISMATCH` | Corriger la requête ou la version |
| `UNSAFE_DESTINATION` | Bloquer l’écriture sans dérogation |
| `REVISION_CONFLICT` | Recharger les valeurs courantes |
| `SOURCE_OFFLINE` | Attendre le retour de la source |
| `GPU_MEMORY` | Réduire le lot puis suspendre à une image |
| `DISK_FULL` | Suspendre jusqu’à libération d’espace |

Une reprise suppose une opération idempotente et un changement de condition ou une action de l’utilisateur. Le code de corrélation relie l’erreur au journal local.

## Critères d’acceptation

- [ ] Une destination incertaine renvoie `UNSAFE_DESTINATION` avec `retryable: false`, sans création de fichier.
- [ ] Après coupure du NAS, les autres sources continuent. L’interface précise l’action disponible.
- [ ] Une erreur inconnue est expurgée et ne déclenche aucune boucle de reprise.
