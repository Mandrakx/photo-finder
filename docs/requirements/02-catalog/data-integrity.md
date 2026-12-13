# REQ-CAT-004 — Cohérence et reprise

**V1 · MUST** · Spécifié

Utiliser des transactions SQLite avec contrôle des références. Les index secondaires sont reconstruisibles à partir des données locales ou des sources disponibles.

## Critères d’acceptation

- [ ] Un arrêt après mise à jour du catalogue et avant synchronisation de l’index laisse une opération en attente identifiable.
- [ ] Les résultats ne montrent aucune fiche retirée même si un ancien vecteur subsiste.
- [ ] La reprise rejoue chaque opération sans dupliquer les relations et signale les reconstructions différées faute de source disponible.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · CAT-003, CAT-008, INT-012, QA-010
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0006](../../adr/0006-vector-search.md), [ADR-0015](../../adr/0015-background-jobs.md), [ADR-0017](../../adr/0017-backup-and-recovery.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
