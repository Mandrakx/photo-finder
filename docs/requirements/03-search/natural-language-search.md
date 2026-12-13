# REQ-SRC-001 — Recherche par phrase en français

**V1 · MUST** · Spécifié

Analyser localement noms du catalogue, lieux et périodes. Conserver pour la recherche visuelle le texte non consommé par les filtres.

## Critères d’acceptation

- [ ] « Marie et Paul avec un chien en Bretagne durant l’été 2022 » impose les deux personnes, la région et les dates du 1er juin au 31 août 2022. Le chien reste un critère visuel modifiable.
- [ ] Les alias connus et accents normalisés sont pris en charge. En cas d’homonymie, demander une sélection avant de restreindre les résultats.
- [ ] Un terme inconnu reste disponible pour la recherche libre. Modifier une période ne réactive pas un filtre précédemment retiré.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · SRC-007, SRC-008, SRC-009, SRC-010, INT-004, QA-006
- ADR · [ADR-0007](../../adr/0007-semantic-search.md), [ADR-0018](../../adr/0018-natural-language-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
