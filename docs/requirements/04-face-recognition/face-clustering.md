# REQ-FAC-003 — Groupes de visages similaires

**V1 · MUST** · Spécifié

Proposer des groupes anonymes par proximité des empreintes. Distinguer une suggestion de rattachement d’une identification validée.

Comparer localement les visages détectés aux empreintes compatibles des visages que l’utilisateur a nommés manuellement. Une correspondance fiable et sans ambiguïté associe le visage à une personne connue avec le statut « À vérifier ».

## Critères d’acceptation

- [ ] Le corpus de référence comporte plusieurs vues des mêmes personnes et des personnes différentes d’apparence proche. Mesurer les regroupements erronés et les séparations abusives.
- [ ] Un visage incertain reste à examiner. Aucune identité n’est confirmée sur le seul fondement d’un score.
- [ ] Une photo de test d’une personne déjà nommée apparaît dans ses associations automatiques. Un sosie ambigu et un inconnu restent sans identité. Les références du rapprochement proviennent exclusivement des zones nommées manuellement.
- [ ] Deux visages différents de la même photo ne sont pas automatiquement fusionnés.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · FAC-006, FAC-013, QA-007
- ADR · [ADR-0006](../../adr/0006-vector-search.md), [ADR-0008](../../adr/0008-face-recognition.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
