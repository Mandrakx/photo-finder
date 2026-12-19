# REQ-API-005 — Erreurs et reprises

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-009, IDX-012, AI-010, DIST-003
- ADR — ADR-0004, ADR-0015, ADR-0020

Une erreur contient `code` stable, `message` affichable en français, `retryable` booléen et `correlation_id` opaque. Rust traduit les erreurs techniques et retire les chemins, requêtes, données personnelles et sorties brutes.

Le [schéma d’erreur V1](../../../contracts/v1/error.schema.json) décrit le champ `error`. Rust choisit le couple `message` et `retryable` dans le [registre des codes](../../../contracts/v1/error-codes.json) et attribue l’identifiant de corrélation local indépendamment de l’identifiant de la requête.

| Code | Comportement |
|---|---|
| `INVALID_REQUEST`, `VERSION_MISMATCH` | Corriger la requête ou la version |
| `UNSAFE_DESTINATION` | Bloquer l’écriture sans dérogation |
| `REVISION_CONFLICT` | Recharger les valeurs courantes |
| `SOURCE_OFFLINE` | Attendre le retour de la source |
| `METADATA_WORKER_UNAVAILABLE` | Réparer le runtime Perl/ExifTool puis relancer l’indexation |
| `GPU_MEMORY` | Réduire le lot puis suspendre à une image |
| `DISK_FULL` | Suspendre jusqu’à libération d’espace |
| `FACE_RUNTIME_MISSING` | Signaler l’absence de Python dans le runtime adjacent |
| `YUNET_WEIGHTS_MISSING` | Signaler les poids YuNet absents du runtime facial |
| `PREVIEW_UNREADABLE` | Signaler l’aperçu endommagé avant l’inférence |
| `INTERNAL_ERROR` | Afficher un message générique et arrêter la tentative |

`retryable: true` indique qu’une reprise est possible si l’opération est idempotente et qu’une condition change. Par exemple, attendre le retour d’une source ou libérer de l’espace. Un conflit de révision exige une nouvelle demande sur les valeurs rechargées. Le code de corrélation relie l’erreur au journal local.

## Critères d’acceptation

- [ ] Une destination incertaine renvoie `UNSAFE_DESTINATION` avec `retryable: false`, sans création de fichier.
- [ ] Après coupure du NAS, les autres sources continuent. L’interface précise l’action disponible.
- [ ] Une erreur inconnue est expurgée et ne déclenche aucune boucle de reprise.
