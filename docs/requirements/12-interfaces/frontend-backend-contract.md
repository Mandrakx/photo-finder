# REQ-API-001 — Commandes de l’interface Windows

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-005, ARCH-006, INT-002
- ADR — ADR-0002, ADR-0004, ADR-0020

Les commandes Tauri utilisent des objets JSON en snake_case, versionnés par `version: 1`. Le client envoie l’enveloppe `{ version, id, params }` dans l’argument Tauri `request`. La réponse reprend la version et l’identifiant avec exactement un champ `result` ou [`error`](error-handling.md). Les identifiants et jetons comportent de 1 à 64 caractères ASCII parmi les lettres, chiffres, tirets et tirets bas. Rust valide les paramètres avant exécution et utilise le registre d’erreurs V1 pour signaler `VERSION_MISMATCH` ou `INVALID_REQUEST`.

| Commande | Entrée | Résultat |
|---|---|---|
| `add_source` | `{ selection_token }`, émis par la sélection native | `{ source_id }` |
| `start_indexing` | `{ source_id }` | `{ job_id }` |
| `pause_job`, `resume_job`, `run_face_job_now`, `run_scheduled_job_now`, `get_job` | `{ job_id }` | [Instantané de progression V1](indexing-events.md) |
| `search` | `{ query, limit, cursor? }` ou `{ filters, visual_text, limit, cursor? }` | `{ visual_text, filters, suggestions, items, next_cursor }` |
| `get_photo` | `{ photo_id }` | `{ photo_id, annotation_revision, metadata, thumbnail_ref, preview_ref }` |
| `update_annotations` | `{ photo_id, annotation_revision, changes }` | `{ annotation_revision }` |

`annotation_revision` est une révision entière du catalogue. `changes` ne contient que les champs d’annotation modifiés. Les références d’aperçu sont opaques et peuvent valoir `null` lorsqu’aucun aperçu n’existe. Le modèle de contenu de `metadata` et les annotations autorisées sont définis par leurs fonctionnalités respectives.

Pour la recherche, `filters` comporte les tableaux `person_ids` et `objects`, un `place_id` facultatif et des `dates` facultatives `{ start, end }` au format `AAAA-MM-JJ` avec une borne de fin exclusive. Les résultats portent `photo_id`, `thumbnail_ref`, `availability` (`available`, `source_offline` ou `missing`) et `score`. Une suggestion ambiguë comporte un `kind` (`person` ou `place`), un `label` et ses `candidates` (`id`, `label`). Une première page omet le curseur ou envoie `null`. Les curseurs suivants utilisent le même alphabet opaque, avec un maximum de 2 048 caractères. Ils sont liés aux critères et la dernière page rend explicitement `next_cursor: null`.

Les [exemples synthétiques](../../../contracts/v1/examples/frontend-search.json) illustrent deux pages et une édition de filtres qui repart sans curseur. Les tests [TypeScript](../../../contracts/v1/frontend.test.mjs) et [Rust](../../../src-tauri/tests/frontend_contract.rs) lisent ce même fichier. [Critères de recherche](search-contract.md)

L’interface demande un aperçu par identifiant. Seul Rust résout les chemins et autorise les destinations.

## Critères d’acceptation

- [ ] Les appels restent asynchrones. Le lancement de l’indexation retourne un identifiant sans attendre sa fin.
- [ ] Une révision périmée renvoie un conflit sans écraser les dernières annotations.
- [ ] Aucune commande ne permet de modifier un original ou de lire un chemin arbitraire.
