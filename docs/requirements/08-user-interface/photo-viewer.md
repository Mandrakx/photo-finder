# REQ-UI-003 — Visionneuse et détails

**V1 · MUST** · Spécifié

Ouvrir une photo en plein écran avec zoom, déplacement, navigation au clavier et accès aux métadonnées. Proposer de révéler le fichier dans l’Explorateur.

## Critères d’acceptation

- [ ] Les flèches suivent l’ordre de la galerie filtrée. Échap rétablit le focus sur la fiche courante.
- [ ] Les zones de visages, d’objets et d’annotations sont masquables et suivent le zoom. Les transformations d’affichage restent virtuelles.
- [ ] Hors ligne, la meilleure miniature disponible est identifiée comme aperçu. L’accès à l’original est indiqué indisponible.
- [x] Le panneau distingue les valeurs extraites, suggérées, corrigées et absentes. Une date de fichier affichée en secours est identifiée comme telle.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · UI-005, UI-006, INT-006, INT-011
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0013](../../adr/0013-thumbnail-cache.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
