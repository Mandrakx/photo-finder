# REQ-GEO-001 — Coordonnées GPS extraites

**V1 · MUST** · Spécifié

Convertir les valeurs EXIF GPS en latitude et longitude décimales en conservant coordonnées brutes et provenance.

## Critères d’acceptation

- [ ] Les références sud et ouest donnent des valeurs négatives. Une latitude ou longitude nulle est admise.
- [ ] Les couples incomplets, non numériques ou hors des intervalles de −90 à 90 et −180 à 180 degrés sont signalés sans inventer de position.
- [ ] Une photo sans position reste recherchable par ses autres attributs.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-005, GEO-001
- ADR · [ADR-0010](../../adr/0010-local-geocoding.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
