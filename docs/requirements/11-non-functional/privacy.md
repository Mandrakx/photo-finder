# REQ-NFR-003 — Confidentialité et fonctionnement local

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — QA-013, QA-014, GEO-010
- ADR — ADR-0001, ADR-0010, ADR-0012

La V1 réalise localement toutes les analyses et le géocodage. Limiter les échanges nécessaires aux lectures des sources déclarées, aux installations explicitement lancées et aux mises à jour demandées. Interdire l’envoi à des services externes des photos, dérivés, noms, chemins, métadonnées, requêtes et vecteurs.

## Critères d’acceptation

- [ ] Après installation, indexer et rechercher sur disque sans accès réseau. Une source SMB ne génère que les échanges nécessaires à cet accès.
- [ ] Les installations de modèles et de fonds cartographiques ne transmettent aucune donnée du catalogue.
- [ ] Une éventuelle évolution vers un géocodage distant exige une activation volontaire et limite la charge envoyée aux seules coordonnées GPS. Aucun appel de ce type en V1.
