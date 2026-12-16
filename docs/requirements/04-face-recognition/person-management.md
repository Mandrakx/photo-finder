# REQ-FAC-004 — Identités et homonymes

**V1 · MUST** · Spécifié

Permettre de nommer, renommer, fusionner ou séparer des groupes. Identifier une personne par une clé indépendante de son nom.

## Critères d’acceptation

- [ ] Deux groupes portant le même prénom restent distincts et sélectionnables à l’aide de portraits.
- [ ] Depuis une photo, sélectionner une zone détectée permet de choisir une personne déjà connue. La confirmation porte sur cette zone. Un visage incertain reste sans nom jusqu’à confirmation.
- [ ] La confirmation d’un groupe précise le nombre de visages concernés. Un renommage actualise les recherches liées.
- [ ] La fusion de deux fiches nommées réunit leurs associations sous l’identité choisie. Une photo commune apparaît une fois dans la galerie. Ses zones de visage, références manuelles et statuts de validation restent conservés.
- [ ] Après séparation, les visages déplacés ne remontent plus dans les recherches sur leur ancienne identité sauf si elle est également présente ailleurs sur la photo.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · FAC-007, FAC-008, FAC-012, INT-005
- ADR · [ADR-0008](../../adr/0008-face-recognition.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0018](../../adr/0018-natural-language-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
