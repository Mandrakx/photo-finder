# REQ-IDX-008 — Miniatures locales

**V1 · MUST** · Spécifié

Créer des miniatures orientées dans un cache local borné, identifiées par contenu, version du rendu et taille.

## Critères d’acceptation

- [ ] Une image orientée par EXIF apparaît dans le bon sens sans réécriture du fichier source.
- [ ] Deux demandes concurrentes du même aperçu ne produisent pas de cache partiel visible.
- [ ] Après éviction, une source disponible permet de régénérer l’aperçu. Sinon la galerie présente un emplacement réservé.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-009, UI-004, SEC-004
- ADR · [ADR-0013](../../adr/0013-thumbnail-cache.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
