# REQ-IDX-002 — Formats et décodage

**V1 · MUST** · Spécifié

Accepter JPEG, PNG, WebP, TIFF, HEIC et les RAW compatibles avec la version de LibRaw distribuée.

## Critères d’acceptation

- [ ] Le corpus contient une image par format et des exemples CR2, CR3, NEF, ARW, RAF et DNG compatibles. Le contrôle porte sur l’orientation et le rendu des aperçus.
- [ ] Pour les RAW, choisir un aperçu intégré de taille suffisante à l’usage, sinon effectuer un décodage local.
- [ ] Un fichier corrompu ou un appareil inconnu produit un diagnostic par fichier. Les autres photos restent traitées.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-004, IDX-006, IDX-007, IDX-008, QA-002
- ADR · [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0013](../../adr/0013-thumbnail-cache.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
