# REQ-SRC-006 — Classement et pagination

**V1 · MUST** · Spécifié

Combiner les rangs de pertinence textuelle et visuelle après application des filtres. Départager les égalités par identifiant stable.

## Critères d’acceptation

- [ ] Un résultat apparaissant dans les deux listes ne figure qu’une fois. Si une seule liste est disponible, son ordre est conservé.
- [ ] À catalogue et requête constants, passer d’une page à la suivante ne produit ni omission ni répétition.
- [ ] La fiche permet de distinguer correspondance textuelle, visuelle et filtre explicite. Une proximité visuelle ne vaut pas une probabilité d’identification.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · SRC-011, QA-006
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0006](../../adr/0006-vector-search.md), [ADR-0018](../../adr/0018-natural-language-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
