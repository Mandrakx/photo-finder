# REQ-SRC-001 — Recherche par phrase en français

**V1 · MUST** · Spécifié

La barre de recherche combine des filtres exacts éditables et une phrase libre en français. Résoudre les noms et alias vers des personnes confirmées dans le catalogue, ainsi que les lieux connus et les périodes. Les tags importés, personnels et visuels actifs contribuent à la recherche libre. Un tag choisi explicitement impose une correspondance exacte.

Comparer le texte restant aux tags actifs et à la description active par recherche textuelle, et aux descriptions actives par rapprochement sémantique pour retrouver une scène décrite avec d’autres mots. La proximité avec l’image peut aussi proposer des photos sans description. Appliquer les filtres exacts avant le classement fusionné.

## Critères d’acceptation

- [ ] « Marie et Paul avec un chien en Bretagne durant l’été 2022 » impose les deux personnes, la région et les dates du 1er juin au 31 août 2022. Le chien reste un critère visuel modifiable.
- [ ] Les alias connus et accents normalisés sont pris en charge. En cas d’homonymie, demander une sélection avant de restreindre les résultats.
- [ ] Un terme inconnu reste disponible pour la recherche libre. Modifier une période ne réactive pas un filtre précédemment retiré.
- [ ] Avec le tag exact « chien » et la personne confirmée « Sophie », « quelqu’un joue à faire rapporter un bâton » retrouve la photo dont la description évoque un lancer de bâton. Exclure une photo qui mentionne « chien » uniquement dans la description et une photo où Sophie reste à confirmer.
- [ ] Sans index d’images disponible, retrouver une fiche par ses tags et sa description active, y compris par paraphrase dès que l’index des descriptions est prêt.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · SRC-007, SRC-008, SRC-009, SRC-010, INT-004, QA-006
- ADR · [ADR-0018](../../adr/0018-natural-language-search.md), [ADR-0030](../../adr/0030-hybrid-photo-search.md), [ADR-0035](../../adr/0035-scene-descriptions-in-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
