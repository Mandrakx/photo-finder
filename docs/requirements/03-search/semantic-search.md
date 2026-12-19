# REQ-SRC-002 — Rapprochement texte et image

**V1 · MUST** · Spécifié

Encoder localement le texte français et les photos avec une version compatible de SigLIP 2 et rechercher les vecteurs proches.

La proximité texte–image contribue à la recherche hybride. La comparaison entre une phrase et les descriptions de scène actives suit [REQ-SRC-001](natural-language-search.md) et [ADR-0035](../../adr/0035-scene-descriptions-in-search.md).

## Critères d’acceptation

- [ ] La requête « plage au coucher du soleil » peut retrouver une image sans légende ni mot-clé. La recette mesure les résultats pertinents parmi les dix premiers sur un corpus annoté.
- [ ] Une version incompatible de vecteur est exclue et signalée pour réindexation.
- [ ] Pendant le chargement du modèle, la recherche par texte indexé et les filtres restent disponibles.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · SRC-001, SRC-002, SRC-003, SRC-004, SRC-005, QA-006
- ADR · [ADR-0006](../../adr/0006-vector-search.md), [ADR-0007](../../adr/0007-semantic-search.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
