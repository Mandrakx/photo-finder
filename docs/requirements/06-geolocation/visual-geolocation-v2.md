# REQ-GEO-006 — Suggestion de lieux sans GPS

**V2 · WON’T V1** · Spécifié

Étudier séparément chronologie, proximité visuelle, GeoCLIP local et reconnaissance de monuments sur les photos sans lieu renseigné.

## Critères d’acceptation

- [ ] Sur un échantillon à GPS masqué, comparer la couverture et l’erreur de distance de chaque méthode, y compris pour des scènes génériques.
- [ ] Chaque suggestion expose sa méthode et un niveau de confiance. La fonction peut s’abstenir de proposer un lieu.
- [ ] Accepter une proposition crée une annotation locale. La refuser ou l’ignorer ne modifie ni les lieux confirmés ni les résultats des recherches par lieu.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · V2-GEO-001, V2-GEO-002, V2-GEO-003, V2-GEO-004, V2-GEO-005, V2-GEO-006
- ADR · [ADR-0001](../../adr/0001-local-first.md), [ADR-0010](../../adr/0010-local-geocoding.md), [ADR-0016](../../adr/0016-model-versioning.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
