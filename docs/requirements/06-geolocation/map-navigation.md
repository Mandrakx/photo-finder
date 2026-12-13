# REQ-GEO-004 — Carte de la photothèque

**V1 · MUST** · Spécifié

Afficher un fond cartographique local avec deux niveaux de détail ou plus. Regrouper les marqueurs en fonction du zoom et des filtres.

## Critères d’acceptation

- [ ] Hors connexion, le déplacement et le zoom n’émettent aucune requête de tuiles.
- [ ] La sélection d’un regroupement donne accès aux photos correspondantes, y compris si plusieurs partagent exactement le même point.
- [ ] Le compteur des photos sans position est distinct du total placé sur la carte. Aucun marqueur fictif n’est créé.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · GEO-009, INT-007
- ADR · [ADR-0001](../../adr/0001-local-first.md), [ADR-0010](../../adr/0010-local-geocoding.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
