# REQ-IDX-004 — Actualisation du catalogue

**V1 · MUST** · Spécifié

Combiner surveillance locale et réconciliation périodique. Exploiter identité disponible, taille et date de modification pour sélectionner les fichiers à réexaminer.

## Critères d’acceptation

- [ ] Un second passage sans changement ne relance ni le décodage ni les inférences déjà à jour.
- [ ] Après remplacement externe d’un fichier, la nouvelle empreinte invalide les résultats dérivés de l’ancien contenu.
- [ ] Après perte d’événements ou redémarrage, une nouvelle exploration retrouve les changements sans doubler les fiches.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-011, IDX-013, IDX-014
- ADR · [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0012](../../adr/0012-network-storage.md), [ADR-0015](../../adr/0015-background-jobs.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
