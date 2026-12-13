# REQ-NFR-002 — Capacité de la photothèque

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — QA-003, QA-004, QA-005, QA-011
- ADR — ADR-0005, ADR-0006, ADR-0011, ADR-0013

Dimensionner le catalogue pour 500 000 entrées. Paginer les résultats, virtualiser la galerie et borner les files de décodage. Distinguer simulation de catalogue et traitement effectif des images.

## Critères d’acceptation

- [ ] Comparer sur 1 000, 60 000 et 500 000 entrées le démarrage, la pagination, les temps de recherche et les pics de mémoire.
- [ ] Sur catalogue stable, parcourir les pages sans doublon ni omission, y compris lorsque plusieurs résultats ont le même score.
- [ ] La galerie charge les miniatures visibles et une marge bornée. Aucun parcours n’exige de charger simultanément toutes les images.
