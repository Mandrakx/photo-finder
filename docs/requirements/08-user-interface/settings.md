# REQ-UI-008 — Réglages de la photothèque

**V1 · MUST** · Spécifié

Gérer les dossiers et les formats photo à indexer, les limites de lecture réseau, la taille du cache, les modèles locaux, le GPU et les sauvegardes.

## Critères d’acceptation

- [ ] Dans Performances, activer ou désactiver la planification des calculs lourds. Choisir faible utilisation, plages horaires ou les deux. Régler jours, plages traversant minuit, durée d’inactivité et seuils CPU et GPU. Conserver les réglages à la désactivation et au redémarrage.
- [ ] Afficher la progression, la raison d’attente et la prochaine condition de reprise. Permettre une exécution ponctuelle sans modifier les règles générales.

- [ ] Le panneau permet d’ajouter ou de retirer des dossiers et de choisir les formats d’image à indexer. Il identifie les formats indisponibles et affiche la sélection avant le lancement.
- [ ] Une indexation sur un corpus synthétique traite uniquement les dossiers inscrits et les formats cochés. La configuration des sources et des formats est restaurée au redémarrage.
- [ ] Avant de confirmer un changement de stockage, contrôler la séparation des destinations et des sources. Un refus conserve la configuration précédente.
- [ ] Le panneau identifie le périphérique utilisé et la disponibilité des modèles. Les téléchargements indiquent la taille attendue et leur progression.
- [ ] Les réglages persistent après redémarrage. Aucun réglage ne permet une écriture dans les sources.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · UI-010, IDX-001, IDX-002, INT-001, AI-005, AI-007, AI-011, DIST-001
- [ADR-0034 — Planification des calculs lourds](../../adr/0034-background-scheduling.md)
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0012](../../adr/0012-network-storage.md), [ADR-0013](../../adr/0013-thumbnail-cache.md), [ADR-0017](../../adr/0017-backup-and-recovery.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
