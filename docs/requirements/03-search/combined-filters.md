# REQ-SRC-004 — Filtres combinés

**V1 · MUST** · Spécifié

Appliquer simultanément personnes confirmées, périodes, lieux, rayon, tags actifs, notes et données de prise de vue. Les filtres validés restent contraignants lorsqu’une phrase libre est ajoutée.

## Critères d’acceptation

- [ ] En présence de deux personnes demandées ensemble, chaque photo contient les deux identités confirmées.
- [ ] Un filtre objet imposé par l’utilisateur s’applique aux détections retenues et corrections. Une simple description visuelle sert au classement.
- [ ] Un ensemble vide affiche les restrictions actives sans en retirer silencieusement. La recherche d’un sous-ensemble rare ne se limite pas à filtrer la première page globale.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · SRC-010, UI-008, INT-004
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0006](../../adr/0006-vector-search.md), [ADR-0018](../../adr/0018-natural-language-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
