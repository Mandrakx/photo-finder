# REQ-IDX-003 — Parcours récursif des sources

**V1 · MUST** · Spécifié

Énumérer les dossiers par lots, sans suivre les jonctions et liens susceptibles de créer une boucle ou de sortir de la racine.

## Critères d’acceptation

- [ ] Une arborescence cyclique se termine et chaque emplacement admissible apparaît une fois.
- [ ] Un dossier inaccessible est signalé comme non parcouru et ne déclenche aucun retrait de ses photos.
- [ ] Après pause et reprise, les résultats déjà enregistrés restent consultables et les sous-dossiers restants sont parcourus.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-003, IDX-004, IDX-013, SEC-003, SEC-005
- ADR · [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0015](../../adr/0015-background-jobs.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
