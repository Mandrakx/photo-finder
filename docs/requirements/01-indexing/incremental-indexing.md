# REQ-IDX-004 — Actualisation du catalogue

**V1 · MUST** · Spécifié

Actualiser automatiquement le catalogue dans le périmètre des dossiers, sous-dossiers et formats choisis. Combiner la surveillance locale pendant l’exécution, un contrôle au démarrage et la réconciliation périodique des partages réseau. Exploiter identité disponible, taille et date de modification pour sélectionner les fichiers à réexaminer.

## Critères d’acceptation

- [ ] Un second passage sans changement ne relance ni le décodage ni les inférences déjà à jour.
- [ ] Après remplacement externe d’un fichier, la nouvelle empreinte invalide les résultats dérivés de l’ancien contenu.
- [ ] Après perte d’événements ou redémarrage, une nouvelle exploration retrouve les changements sans doubler les fiches.
- [ ] Une photo ajoutée ou modifiée de l’extérieur dans une branche choisie apparaît ou s’actualise dans la galerie sans import manuel. Les branches exclues restent hors périmètre. Un déplacement reconnu conserve la fiche et ses annotations.
- [ ] Une indisponibilité de la source conserve les fiches et les miniatures déjà disponibles. Le catalogue rattrape les changements au retour de la source. Une absence n’est établie qu’après inventaire réussi du périmètre concerné.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-011, IDX-012, IDX-013, IDX-014, INT-001
- ADR · [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0012](../../adr/0012-network-storage.md), [ADR-0015](../../adr/0015-background-jobs.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
