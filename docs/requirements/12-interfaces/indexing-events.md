# REQ-API-003 — Événements de progression

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-008, IDX-013, UI-009
- ADR — ADR-0004, ADR-0015

Publier un instantané `indexing_progress` par travail avec `version`, `job_id`, `source_id`, `sequence` croissante, `state`, `stage`, `completed`, `failed` et `total`. Les compteurs portent sur l’étape courante. `total` vaut `null` pendant un inventaire de taille inconnue. Les états sont `queued`, `running`, `paused`, `waiting_source`, `completed` et `failed`. Une fin avec erreurs individuelles conserve le compteur d’échecs.

## Critères d’acceptation

- [ ] L’interface ignore les séquences anciennes ou répétées et récupère l’état par `get_job` après reconnexion ou trou de séquence.
- [ ] Lorsque le total est connu, les réussites et échecs sont disjoints et leur somme ne dépasse pas le total.
- [ ] La pause prend effet après le lot en cours. Un retour réseau ne relance pas un travail mis en pause par l’utilisateur.
