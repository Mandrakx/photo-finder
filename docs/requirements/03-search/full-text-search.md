# REQ-SRC-003 — Recherche dans les champs écrits

**V1 · MUST** · Spécifié

Indexer localement avec FTS5 titres, descriptions actives, mots-clés importés, personnels et visuels actifs, noms de fichiers, albums et libellés confirmés des personnes et lieux.

Le catalogue alimente l’index de texte dans la même transaction que les modifications de fiches, de métadonnées et d’associations. Les recherches combinent des termes littéraux et ignorent les diacritiques. Les titres et descriptions manuels priment sur les valeurs extraites. Le nom de fichier est indexé sans ses dossiers, et un lieu corrigé prime sur le lieu associé au fichier.

## Critères d’acceptation

- [ ] La saisie « ete » retrouve une légende « Été ». La ponctuation saisie ne provoque aucune erreur de syntaxe.
- [ ] Modifier la description active retire les termes obsolètes du plein texte et rend les nouveaux disponibles sans recalcul du vecteur d’image. L’ancienne représentation sémantique de la description est écartée jusqu’à la publication de la nouvelle.
- [ ] Une requête vide rend la galerie filtrée ou la photothèque si aucun filtre n’est actif.

- [ ] Dès l’import, retrouver une fiche par appareil ou mot-clé intégré. Après analyse, combiner texte importé, description automatique active et filtre par mot-clé exact. Une mention dans le seul texte ne satisfait pas ce filtre.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · CAT-006, SRC-006, INT-014, INT-015
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0018](../../adr/0018-natural-language-search.md), [ADR-0035](../../adr/0035-scene-descriptions-in-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
