# REQ-CAT-001 — Identité des données

**V1 · MUST** · Spécifié

Distinguer source, emplacement, photo logique et contenu. Rattacher annotations à la photo, résultats automatiques au contenu et à la version du modèle.

## Critères d’acceptation

- [ ] Le même contenu à deux emplacements permet de mutualiser les analyses sans perdre la liste des chemins.
- [ ] Deux copies annotées indépendamment gardent leurs propres valeurs lors de la détection des doublons.
- [ ] Les requêtes distinguent ce qui provient du fichier, d’une analyse ou d’une correction utilisateur.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ARCH-005, CAT-001, CAT-004, CAT-005, CAT-007
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
