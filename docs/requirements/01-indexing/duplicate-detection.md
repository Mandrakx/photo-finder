# REQ-IDX-006 — Doublons exacts

**V1 · MUST** · Spécifié

Regrouper les emplacements de même contenu par taille et empreinte BLAKE3 complète. Ne pas assimiler une similarité visuelle à une égalité de contenu. Les quasi-doublons relèvent de [REQ-IDX-009](near-duplicate-detection.md).

## Critères d’acceptation

- [ ] Deux copies binaires de noms différents apparaissent dans le même groupe avec leurs chemins respectifs.
- [ ] Deux images de même taille et de contenu différent restent distinctes. Une empreinte interrompue ne constitue pas une preuve d’égalité.
- [ ] La consultation des doublons ne comporte aucune commande de suppression physique, de déplacement ou de mise à la corbeille.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-010, INT-010, SEC-009
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
