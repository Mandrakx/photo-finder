# REQ-UI-002 — Galerie virtualisée

**V1 · MUST** · Spécifié

Charger les fiches par pages et ne rendre que les miniatures visibles et une marge de préchargement bornée.

## Critères d’acceptation

- [ ] Sur 500 000 entrées, la taille du rendu reste liée à la fenêtre et non à la taille totale du catalogue.
- [ ] En défilement rapide, les réponses de chargements obsolètes n’affichent pas une miniature sous la mauvaise fiche.
- [ ] La sélection multiple conserve les éléments hors écran. Les aperçus manquants et les sources hors ligne sont distingués.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · UI-004, INT-002, QA-005
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0013](../../adr/0013-thumbnail-cache.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
