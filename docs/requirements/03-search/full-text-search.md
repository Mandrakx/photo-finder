# REQ-SRC-003 — Recherche dans les champs écrits

**V1 · MUST** · Spécifié

Indexer localement avec FTS5 titres, descriptions, mots-clés, noms de fichiers, albums et libellés validés des personnes et lieux.

## Critères d’acceptation

- [ ] La saisie « ete » retrouve une légende « Été ». La ponctuation saisie ne provoque aucune erreur de syntaxe.
- [ ] Modifier une description retire les termes obsolètes et rend les nouveaux disponibles sans recalcul des vecteurs.
- [ ] Une requête vide rend la galerie filtrée ou la photothèque si aucun filtre n’est actif.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · CAT-006, SRC-006
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0018](../../adr/0018-natural-language-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
