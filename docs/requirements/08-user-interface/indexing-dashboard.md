# REQ-UI-007 — Tableau de bord des travaux

**V1 · MUST** · Spécifié

Montrer par source les phases de découverte, lecture, génération des miniatures et analyse IA avec compteurs et dernier état.

## Critères d’acceptation

- [ ] Pendant la découverte, l’interface affiche le nombre observé sans annoncer un total définitif.
- [ ] La pause empêche le départ de nouveaux travaux concernés. Le tableau distingue les opérations en cours, en pause, en attente du NAS et en erreur.
- [ ] La reprise permet de relancer uniquement les travaux incomplets et de consulter les diagnostics sans interrompre les recherches.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · UI-009, ARCH-008, IDX-013, INT-003
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0015](../../adr/0015-background-jobs.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
