# REQ-UI-006 — Chronologie

**V1 · MUST** · Spécifié

Regrouper les images par année, mois puis jour de prise de vue avec priorité à la date manuelle.

## Critères d’acceptation

- [ ] Une photo prise le dernier soir du mois garde la date locale enregistrée même si le PC utilise un autre fuseau.
- [ ] Une date de secours est identifiée et les fiches sans aucune date restent accessibles ensemble.
- [ ] Ouvrir un mois applique la période et garde les filtres actifs. Les compteurs reflètent la sélection résultante.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · INT-009, SRC-007
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
