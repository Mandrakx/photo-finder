# REQ-FAC-001 — Localisation des visages

**V1 · MUST** · Spécifié

Repérer chaque visage avec YuNet sur l’image orientée et conserver une boîte normalisée par rapport à cette image.

## Critères d’acceptation

- [ ] Sur un portrait de groupe de référence, chaque visage attendu possède une boîte distincte alignée avec l’affichage.
- [ ] Le passage de la miniature au plein écran conserve le cadrage du visage y compris sur une photo orientée par EXIF.
- [ ] Une analyse sans détection réussie se distingue d’un échec de décodage et d’une analyse non lancée.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · FAC-001, FAC-002, FAC-012
- ADR · [ADR-0008](../../adr/0008-face-recognition.md), [ADR-0013](../../adr/0013-thumbnail-cache.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
