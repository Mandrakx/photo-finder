# REQ-OBJ-002 — Catégories de scènes

**V1 · MUST** · Spécifié

Réutiliser les vecteurs SigLIP 2 pour proposer plusieurs catégories de scène sur une même photographie.

## Critères d’acceptation

- [ ] Le vocabulaire de départ couvre paysages, plages, montagnes, jardins, bâtiments, repas, événements et activités.
- [ ] Un paysage côtier montagneux peut recevoir deux catégories. Aucune catégorie n’est imposée si les scores sont insuffisants.
- [ ] La classification d’une scène ne renseigne ni lieu géographique ni identité.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · OBJ-005
- ADR · [ADR-0007](../../adr/0007-semantic-search.md), [ADR-0009](../../adr/0009-object-detection.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
