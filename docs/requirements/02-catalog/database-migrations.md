# REQ-CAT-003 — Évolution du schéma

**V1 · MUST** · Spécifié

Appliquer les migrations ordonnées uniquement au catalogue local, après sauvegarde cohérente de la version précédente.

## Critères d’acceptation

- [ ] Un catalogue neuf atteint le même schéma qu’un catalogue migré, sans perdre les associations ni les corrections existantes.
- [ ] Une migration interrompue laisse une version récupérable et n’enregistre pas le numéro de version cible.
- [ ] Une application plus ancienne refuse l’écriture dans un schéma plus récent et explique l’incompatibilité.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · CAT-002, DIST-001, DIST-002
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0017](../../adr/0017-backup-and-recovery.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
