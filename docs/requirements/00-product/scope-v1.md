# REQ-PRD-002 — Périmètre de la première version

**V1 · MUST** · Spécifié

La V1 réunit dans une application locale l’indexation, la recherche en français, les visages, les objets, les lieux renseignés et les annotations.

L’analyse visuelle complète les tags de la photo. Un module IA local décrit la scène photographiée en français. La recherche combine les tags, les personnes liées aux visages confirmés et une phrase libre rapprochée du contenu de cette description. [REQ-SRC-001](../03-search/natural-language-search.md) · [REQ-OBJ-004](../05-object-recognition/scene-description.md)

## Critères d’acceptation

- [ ] De l’ajout d’un dossier à la recherche, le parcours reste disponible après redémarrage avec les mêmes corrections.
- [ ] Une recherche combine un tag, une personne confirmée et la paraphrase d’un détail visible relevé dans la description IA.
- [ ] L’application ne propose ni édition des originaux, ni suppression physique des doublons, ni analyse vidéo.
- [ ] Pour une image sans coordonnées ni lieu saisi, le lieu reste inconnu. Aucun modèle de géolocalisation visuelle n’est requis.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · INT-012, QA-013, QA-015, DIST-010
- ADR · [ADR-0001](../../adr/0001-local-first.md), [ADR-0010](../../adr/0010-local-geocoding.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
