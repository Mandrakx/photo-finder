# REQ-ANN-006 — Export séparé des annotations

**V1 · MUST** · Spécifié

Exporter à la demande vers un répertoire extérieur à toutes les sources. Fournir un JSON complet, un CSV tabulaire et des fichiers XMP séparés pour les champs compatibles.

## Critères d’acceptation

- [ ] Le JSON identifie photos, régions, corrections et provenances. Le CSV conserve les accents, guillemets et textes multilignes. Les champs non représentés en XMP sont signalés.
- [ ] Deux photos homonymes produisent des noms distincts grâce à leur identifiant. Aucun fichier existant n’est écrasé.
- [ ] Une destination dans une source, redirigée vers elle ou impossible à vérifier est refusée avant toute écriture.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ANN-008, SEC-008
- ADR · [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
