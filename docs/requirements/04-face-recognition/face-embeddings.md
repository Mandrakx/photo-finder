# REQ-FAC-002 — Empreintes des visages

**V1 · MUST** · Spécifié

Calculer localement avec SFace une empreinte par visage aligné. Conserver sa version dans un index distinct de la recherche d’images.

## Critères d’acceptation

- [ ] Une photo comportant trois visages exploitables fournit trois empreintes reliées à leurs régions respectives.
- [ ] Un visage inexploitable reste visible pour annotation manuelle sans vecteur artificiel.
- [ ] Une mise à niveau ne rapproche pas des empreintes de versions incompatibles et ne supprime pas les identifications humaines.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · FAC-003, FAC-004, FAC-005, FAC-011, FAC-012
- ADR · [ADR-0006](../../adr/0006-vector-search.md), [ADR-0008](../../adr/0008-face-recognition.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
