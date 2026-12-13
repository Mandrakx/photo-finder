# REQ-FAC-004 — Identités et homonymes

**V1 · MUST** · Spécifié

Permettre de nommer, renommer, fusionner ou séparer des groupes. Identifier une personne par une clé indépendante de son nom.

## Critères d’acceptation

- [ ] Deux groupes portant le même prénom restent distincts et sélectionnables à l’aide de portraits.
- [ ] La confirmation d’un groupe précise le nombre de visages concernés. Un renommage actualise les recherches liées.
- [ ] Après séparation, les visages déplacés ne remontent plus dans les recherches sur leur ancienne identité sauf si elle est également présente ailleurs sur la photo.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · FAC-007, FAC-008, INT-005
- ADR · [ADR-0008](../../adr/0008-face-recognition.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0018](../../adr/0018-natural-language-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
