# REQ-GEO-003 — Recherche par lieu et distance

**V1 · MUST** · Spécifié

Rechercher par pays, région, localité ou rayon autour d’un point. Donner priorité à la position manuelle active sur le GPS extrait.

## Critères d’acceptation

- [ ] En cas de plusieurs localités homonymes, proposer leur région et leur pays pour lever l’ambiguïté.
- [ ] Le rayon en kilomètres inclut la limite et tient compte du passage au méridien de changement de date.
- [ ] Un lieu textuel saisi sans coordonnées reste trouvable par nom et ne sert pas au calcul d’une distance.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · GEO-006, GEO-007, SRC-009
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0010](../../adr/0010-local-geocoding.md), [ADR-0018](../../adr/0018-natural-language-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
