# REQ-UI-005 — Galerie des personnes

**V1 · MUST** · Spécifié

Présenter les groupes nommés, les inconnus et les suggestions à vérifier avec couvertures, noms et effectifs.

## Critères d’acceptation

- [ ] Distinguer le nombre de visages du nombre de photos distinctes. Ouvrir un groupe affiche les visages dans leur contexte.
- [ ] Avant fusion ou séparation, l’utilisateur voit les groupes et le nombre de visages concernés et peut annuler.
- [ ] Sélectionner plusieurs personnes propose de retrouver leurs photos communes.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · INT-005, FAC-007, FAC-008, FAC-009
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0008](../../adr/0008-face-recognition.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
