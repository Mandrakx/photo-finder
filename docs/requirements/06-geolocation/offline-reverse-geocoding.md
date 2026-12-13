# REQ-GEO-002 — Géocodage inversé local

**V1 · MUST** · Spécifié

Utiliser en local des limites administratives pour le pays et la région, et GeoNames pour la localité la plus proche. Afficher la provenance et les crédits des données.

## Critères d’acceptation

- [ ] Sur deux points de part et d’autre d’une frontière, le pays suit les limites administratives même si la ville la plus proche est étrangère.
- [ ] Une localité voisine est présentée comme telle. En mer ou en cas de données absentes, chaque niveau administratif incertain reste indéterminé.
- [ ] Le traitement des 60 000 photos fonctionne sans appel distant et coûte 0 € en services, sous le plafond strict de 50 €.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · GEO-002, GEO-003, GEO-004, GEO-005, GEO-010, QA-008
- ADR · [ADR-0001](../../adr/0001-local-first.md), [ADR-0010](../../adr/0010-local-geocoding.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
