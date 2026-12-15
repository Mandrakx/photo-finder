# REQ-GEO-002 — Géocodage inversé local

**V1 · MUST** · Spécifié

Utiliser en local des limites administratives pour le pays et la région, et GeoNames pour la localité la plus proche. Afficher la provenance et les crédits des données.

Le [module GeoNames](../../../crates/geo/src/lib.rs) importe un extrait UTF-8 décompressé au format officiel à 19 colonnes. Le moteur fournit l’identifiant de la distribution et de sa révision, par exemple `cities500-2026-01-01`. La base SQLite conserve les localités de classe P, leurs identifiants, leurs coordonnées et leurs codes administratifs. Elle conserve aussi la version du schéma, la révision de l’extrait, le crédit GeoNames et la licence CC BY 4.0. Après écriture exclusive dans un espace applicatif validé, elle se recharge depuis un flux local et permet de consulter une localité par identifiant. [Format et licence de l’extrait](https://download.geonames.org/export/dump/readme.txt)

L’import des limites accepte une couche geoBoundaries normalisée ADM0 ou ADM1 au format GeoJSON, avec son code de pays et ses crédits de couche. Le fournisseur, la révision, la source et la licence déclarée accompagnent les polygones et multipolygones de l’instantané local. Utiliser une version numérotée du jeu et relever les conditions de chaque couche. Les anneaux intérieurs et les identifiants sont conservés pour l’index géographique. [Attributs et licences de geoBoundaries](https://www.geoboundaries.org/api) · [Format GeoJSON](https://www.rfc-editor.org/rfc/rfc7946)

L’index local R-tree borne les requêtes à une fenêtre de coordonnées pour les localités et à une enveloppe par composant pour les limites administratives. Ces candidats alimentent ensuite les vérifications exactes de distance et d’inclusion. Les fenêtres qui traversent l’antiméridien couvrent ses deux côtés.

## Critères d’acceptation

- [ ] Sur deux points de part et d’autre d’une frontière, le pays suit les limites administratives même si la ville la plus proche est étrangère.
- [ ] Une localité voisine est présentée comme telle. En mer ou en cas de données absentes, chaque niveau administratif incertain reste indéterminé.
- [ ] Le traitement des 60 000 photos fonctionne sans appel distant et coûte 0 € en services, sous le plafond strict de 50 €.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · GEO-002, GEO-003, GEO-004, GEO-005, GEO-010, QA-008
- ADR · [ADR-0001](../../adr/0001-local-first.md), [ADR-0010](../../adr/0010-local-geocoding.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
