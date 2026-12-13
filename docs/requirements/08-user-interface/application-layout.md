# REQ-UI-001 — Navigation générale

**V1 · MUST** · Spécifié

Présenter en français une barre de recherche commune, une navigation latérale, une zone centrale et un panneau de détails repliable, avec un thème sombre.

## Critères d’acceptation

- [ ] La navigation donne accès à la photothèque, aux dossiers, favoris, personnes, objets, lieux, albums, doublons, à la chronologie, à l’indexation et aux paramètres.
- [ ] Le retour à une galerie restaure les filtres, la position de défilement et la sélection encore valide.
- [ ] Le clavier permet d’accéder aux commandes avec un indicateur de focus visible. Aucune commande ne propose de supprimer un fichier original.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · UI-001, UI-002, UI-003, INT-011
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
