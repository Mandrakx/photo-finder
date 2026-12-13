# REQ-ANN-004 — Albums virtuels

**V1 · MUST** · Spécifié

Créer, renommer et retirer des albums dont les membres sont des références aux fiches du catalogue.

## Critères d’acceptation

- [ ] Ajouter deux fois la même photo à un album ne crée pas de doublon. Une photo peut être membre de plusieurs albums.
- [ ] Retirer un album conserve les photos du catalogue, les annotations et les autres albums.
- [ ] Le déplacement externe reconnu d’un fichier conserve son appartenance aux albums.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ANN-004, SEC-010
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
