# REQ-PRD-001 — Une photothèque personnelle sous Windows

**V1 · MUST** · Spécifié

Permettre à une personne de retrouver ses photos sur son PC et son NAS, même sans les avoir classées.

## Critères d’acceptation

- [ ] Après installation des ressources, l’utilisateur parcourt et interroge le catalogue en français sans accès à Internet.
- [ ] Une collection de 60 000 photos sert de référence pour l’usage courant. Un catalogue de 500 000 entrées sert à mesurer la montée en charge.
- [ ] Les opérations quotidiennes ne nécessitent ni compte distant ni envoi de photos ou d’empreintes à un tiers.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ARCH-001, INT-001, QA-004, QA-005
- ADR · [ADR-0001](../../adr/0001-local-first.md), [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
