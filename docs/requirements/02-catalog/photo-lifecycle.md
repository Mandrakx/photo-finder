# REQ-CAT-002 — Cycle de vie d’une photographie

**V1 · MUST** · Spécifié

Distinguer une source hors ligne, une absence constatée après parcours complet, et un retrait explicite du catalogue.

Le retrait explicite persiste dans le catalogue et masque la fiche dans la galerie, les recherches, les albums et les doublons. La fiche conserve ses chemins, ses annotations et ses associations. L’import peut vérifier l’exclusion avec l’identifiant de source et la clé de chemin normalisée. Un déplacement reconnu ou une mise à jour de la révision conserve le retrait. Une réintégration volontaire restaure la visibilité et les associations.

## Critères d’acceptation

- [ ] Une source indisponible ne transforme pas les photos en fichiers disparus.
- [ ] Un déplacement externe identifié sans ambiguïté conserve la fiche et ses annotations. En cas de plusieurs correspondances, ne pas réaffecter automatiquement les corrections.
- [ ] Après retrait explicite, la photo disparaît des résultats. Une exclusion persistante évite sa réapparition au prochain parcours jusqu’à réintégration volontaire. Le fichier reste intact.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · CAT-005, IDX-011, IDX-012, SEC-010
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0012](../../adr/0012-network-storage.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
