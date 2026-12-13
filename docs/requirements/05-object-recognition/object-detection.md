# REQ-OBJ-001 — Objets et régions détectés

**V1 · MUST** · Spécifié

Détecter avec RT-DETR les objets des catégories prises en charge. Conserver classe, score, zone normalisée et version du modèle.

## Critères d’acceptation

- [ ] Sur une image de référence avec plusieurs objets de même classe, les zones distinctes restent consultables séparément.
- [ ] Le filtre de confiance appliqué au modèle n’écarte pas une annotation humaine confirmée.
- [ ] Le résultat vide d’une inférence terminée se distingue dans la fiche d’une analyse indisponible.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · OBJ-001, OBJ-002, OBJ-003, INT-006
- ADR · [ADR-0009](../../adr/0009-object-detection.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
