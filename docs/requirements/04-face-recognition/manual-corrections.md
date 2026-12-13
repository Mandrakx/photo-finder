# REQ-FAC-005 — Correction des visages

**V1 · MUST** · Spécifié

Permettre d’ajouter une zone manquante, de rejeter une proposition, de réaffecter un visage et de masquer une fausse détection.

## Critères d’acceptation

- [ ] Une zone ajoutée à la main peut être nommée sans attendre une nouvelle analyse.
- [ ] Un regroupement ultérieur respecte les associations refusées et les identités confirmées.
- [ ] Après changement du modèle, une zone difficile à rapprocher est soumise à révision avec sa correction initiale conservée.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · FAC-009, FAC-010, SEC-007
- ADR · [ADR-0008](../../adr/0008-face-recognition.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0016](../../adr/0016-model-versioning.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
