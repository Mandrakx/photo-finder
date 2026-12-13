# REQ-GEO-005 — Correction volontaire d’un lieu

**V1 · MUST** · Spécifié

Saisir un nom de lieu ou choisir une position sur la carte. Conserver la correction séparément de la position extraite.

## Critères d’acceptation

- [ ] Après correction, la fiche distingue la valeur saisie et le GPS d’origine. La recherche et la carte utilisent la même valeur active.
- [ ] Une correction textuelle sans position associée ne place pas la photo à ses anciennes coordonnées.
- [ ] Retirer la correction rétablit le GPS disponible ou l’état inconnu sans modifier la photographie.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · GEO-008, SEC-007
- ADR · [ADR-0010](../../adr/0010-local-geocoding.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
