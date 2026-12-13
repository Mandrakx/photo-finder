# REQ-CAT-005 — Bases dérivées reconstructibles

**V1 · MUST** · Spécifié

Conserver les données recalculables (empreintes perceptuelles, index sérialisés) dans des bases séparées du catalogue de référence. Chacune porte sa version de schéma et se reconstruit sans toucher aux corrections humaines.

## Critères d’acceptation

- [ ] Supprimer une base dérivée la fait reconstruire en tâche de fond. Noms, rejets, décisions de groupes et annotations restent intacts.
- [ ] Une base de schéma plus récent que l’application est refusée sans écriture, avec un message explicite.
- [ ] La sauvegarde du catalogue exclut ces bases. Une restauration les recrée.
- [ ] Aucune décision humaine n’est stockée uniquement dans une base dérivée.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · CAT-009, CAT-010
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0015](../../adr/0015-background-jobs.md), [ADR-0017](../../adr/0017-backup-and-recovery.md), [ADR-0022](../../adr/0022-derived-databases.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
