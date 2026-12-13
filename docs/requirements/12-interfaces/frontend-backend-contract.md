# REQ-API-001 — Commandes de l’interface Windows

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-005, ARCH-006, INT-002
- ADR — ADR-0002, ADR-0004, ADR-0020

Les commandes Tauri utilisent des objets JSON en snake_case, versionnés par `version: 1`. Une requête contient un identifiant opaque `id` et un objet `params`. La réponse reprend la version et l’identifiant avec exactement un champ `result` ou [`error`](error-handling.md). Rust valide les paramètres avant exécution.

| Commande | Entrée | Résultat |
|---|---|---|
| `add_source` | Jeton de sélection native | `source_id` |
| `start_indexing` | `source_id` | `job_id` |
| `pause_job`, `resume_job`, `get_job` | `job_id` | [État du travail](indexing-events.md) |
| `search` | [Critères](search-contract.md) | Page de résultats |
| `get_photo` | `photo_id` | Métadonnées et identifiants de prévisualisation |
| `update_annotations` | `photo_id`, révision et champs modifiés | Nouvelle révision du catalogue |

L’interface demande un aperçu par identifiant. Seul Rust résout les chemins et autorise les destinations.

## Critères d’acceptation

- [ ] Les appels restent asynchrones. Le lancement de l’indexation retourne un identifiant sans attendre sa fin.
- [ ] Une révision périmée renvoie un conflit sans écraser les dernières annotations.
- [ ] Aucune commande ne permet de modifier un original ou de lire un chemin arbitraire.
