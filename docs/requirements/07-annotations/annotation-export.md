# REQ-ANN-006 — Export séparé des annotations

**V1 · MUST** · Spécifié

Exporter à la demande vers un répertoire extérieur à toutes les sources. Fournir un JSON complet, un CSV tabulaire et des fichiers XMP séparés pour les champs compatibles.

Le nom d’export dérive de l’identifiant catalogue. Le JSON V1 et le CSV UTF-8 contiennent les annotations de la fiche et leurs provenances. Le XMP représente les titres, descriptions, mots-clés, dates et notes compatibles et renvoie la liste des champs omis. Les trois formats créent un fichier distinct dans la destination validée. [Espaces de noms XMP](https://developer.adobe.com/xmp/docs/xmp-namespaces/)

## Critères d’acceptation

- [ ] Le JSON identifie photos, régions, corrections et provenances. Le CSV conserve les accents, guillemets et textes multilignes. Les champs non représentés en XMP sont signalés.
- [ ] Deux photos homonymes produisent des noms distincts grâce à leur identifiant. Aucun fichier existant n’est écrasé.
- [ ] Une destination dans une source, redirigée vers elle ou impossible à vérifier est refusée avant toute écriture.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ANN-008, SEC-008
- ADR · [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
