# REQ-IDX-009 — Quasi-doublons visuels

**V1 · SHOULD** · Spécifié

Proposer des groupes de photos visuellement quasi identiques (redimensionnées, recompressées, autre format, rafale), distincts des doublons exacts. Ne jamais assimiler un quasi-doublon à une copie binaire ni agir sur les fichiers.

## Critères d’acceptation

- [ ] Une photo et sa copie redimensionnée ou recompressée sont groupées. Deux scènes différentes d’un même lieu restent séparées sur le corpus de référence. Mesurer rappel et fausses fusions.
- [ ] Chaque groupe indique son score et la raison du rapprochement. Une photo conseillée est suggérée sans modifier les autres.
- [ ] L’utilisateur compare deux photos, marque « pas des doublons » ou choisit une référence. Un recalcul respecte ces décisions.
- [ ] Aucune commande de suppression physique, de déplacement ou de mise à la corbeille n’existe pour ces groupes.
- [ ] Le calcul fonctionne avec les données déjà extraites quand le NAS est déconnecté.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-015, IDX-016, INT-013
- ADR · [ADR-0006](../../adr/0006-vector-search.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0021](../../adr/0021-near-duplicates.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
