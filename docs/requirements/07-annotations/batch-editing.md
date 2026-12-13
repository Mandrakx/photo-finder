# REQ-ANN-005 — Édition de plusieurs fiches

**V1 · MUST** · Spécifié

Appliquer des changements aux éléments sélectionnés, en distinguant ajout, remplacement, retrait et absence de modification.

## Critères d’acceptation

- [ ] Le récapitulatif avant confirmation présente le nombre de fiches et les champs concernés, y compris au-delà de la page visible.
- [ ] Une valeur initiale mixte non modifiée conserve sa valeur propre à chaque photo. L’ajout de mots-clés conserve les autres libellés.
- [ ] L’annulation avant confirmation ne change rien. En cas d’échec, la transaction annule le lot et indique la cause.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ANN-005, SEC-007, INT-008
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
