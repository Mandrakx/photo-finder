# REQ-OBJ-003 — Étiquettes proposées et corrections

**V1 · MUST** · Spécifié

Présenter en français les libellés issus des objets et des scènes avec leur provenance. Permettre leur confirmation, leur rejet et leur correction.

## Critères d’acceptation

- [ ] L’analyse ajoute automatiquement au catalogue des mots-clés pour les objets et scènes principaux reconnus avec un score suffisant. La fiche distingue ces mots-clés des ajouts manuels.
- [ ] Plusieurs objets d’une même catégorie produisent un seul libellé de recherche par photo sans perdre les régions.
- [ ] Une étiquette rejetée cesse de servir de filtre pour cette photo et ne réapparaît pas à la prochaine analyse identique.
- [ ] Une correction confirmée reste recherchable lorsque le modèle est remplacé.

- [ ] Pour chaque photo analysable, proposer une phrase descriptive en français, distincte des mots-clés et du texte manuel. Afficher sa provenance. Un échec identifié peut être relancé sans perdre les tags.
- [ ] Une correction ou un rejet de la description prend effet dans la recherche et persiste après réanalyse.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · OBJ-004, OBJ-006, OBJ-007, OBJ-008, INT-006, INT-015, SEC-007
- ADR · [ADR-0025](../../adr/0025-local-captions.md), [ADR-0009](../../adr/0009-object-detection.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
