# REQ-OBJ-003 — Étiquettes proposées et corrections

**V1 · MUST** · Spécifié

L’analyse visuelle complète les tags existants avec des libellés français d’objets et de scènes. Rendre les tags actifs recherchables avec les tags importés et personnels. La recherche combine ces tags avec les personnes liées par des visages confirmés et le texte de la requête. Présenter la provenance et permettre confirmation, rejet et correction.

## Critères d’acceptation

- [ ] L’analyse ajoute automatiquement au catalogue des mots-clés pour les objets et scènes principaux reconnus avec un score suffisant. La fiche distingue ces mots-clés des ajouts manuels.
- [ ] Plusieurs objets d’une même catégorie produisent un seul libellé de recherche par photo sans perdre les régions.
- [ ] Une étiquette rejetée cesse de servir de filtre pour cette photo et ne réapparaît pas à la prochaine analyse identique.
- [ ] Une correction confirmée reste recherchable lorsque le modèle est remplacé.

- [ ] Une requête combine un tag visuel, un tag personnel et une personne confirmée. Un rejet retire la contribution du tag visuel. Le texte d’une description reste une source de rapprochement distincte. [REQ-OBJ-004](scene-description.md)

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · OBJ-004, OBJ-006, OBJ-007, INT-006, INT-015, SEC-007
- ADR · [ADR-0031](../../adr/0031-visual-tags-captions.md), [ADR-0035](../../adr/0035-scene-descriptions-in-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
