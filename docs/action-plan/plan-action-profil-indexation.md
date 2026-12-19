# Plan correctif · Profil et indexation Windows

Ce plan détaille les critères U00 du lanceur. A0 coche les critères du plan unique après revue de la recette. [Incident et preuves](post-mortem-profil-indexation-2026-12-19.md) · [Plan piloté](plan-action-unique.md)

## U00.1 · Distinguer et qualifier les profils

- [ ] Relever l’identifiant et le catalogue résolu pour le binaire de développement, la distribution Windows et les recettes. Vérifier que les lancements ordinaires successifs partagent l’identifiant stable `io.github.mandrakx.photofinder`.
- [ ] Fournir un point d’entrée documenté pour le lancement ordinaire et un mode de recette explicite. Afficher l’identifiant et la racine applicative au démarrage de la recette. Garder le même profil lors d’une relance de ce cas.
- [ ] Créer sur une version de référence un profil de validation contenant deux sources de copies, des photos indexées et une annotation témoin. Fermer l’application et conserver un instantané cohérent du catalogue.
- [ ] Ouvrir ce profil de validation avec la version candidate, puis redémarrer. Relever les sources, les compteurs et l’annotation avant et après. Vérifier aussi qu’un profil de recette distinct démarre vide.
- [ ] Documenter le retour au profil habituel et consigner le résultat de migration. En cas d’écart, garder les bases et journaux pour diagnostic avant de proposer une réindexation.

## U00.2 · Rendre l’indexation possible depuis une sortie neuve

- [ ] Identifier le runtime Perl/ExifTool déjà qualifié et réutiliser sa préparation avec la sortie Cargo du binaire testé. Vérifier les chemins adjacents consommés par le worker Windows et la coexistence avec Python, YuNet et SFace.
- [ ] Ajouter au lancement un contrôle des fichiers attendus et une sonde du worker sur un JPEG synthétique. Consigner le chemin du binaire et la provenance du runtime qualifié dans le rapport.
- [ ] Avec une sortie Cargo et un profil de recette neufs, sélectionner un dossier de JPEG de test, indexer et comparer le nombre de fichiers attendus au nombre de photos créées. Vérifier l’affichage des vignettes dans la galerie et la navigation depuis l’arbre.
- [ ] Rouvrir le même profil, retrouver le dossier et les photos, puis rejouer l’indexation. Vérifier que le passage rend les entrées déjà à jour et ne crée aucun doublon.

## U00.3 · Identifier la panne et permettre la reprise

- [ ] Distinguer une source hors ligne, une photo en erreur et un worker de métadonnées indisponible. Contrôler le worker une fois avant le parcours et propager une erreur dédiée avec une consigne compréhensible.
- [ ] Donner au journal une cause exploitable et les compteurs pertinents. Vérifier que l’interface distingue zéro résultat dans un dossier vide, un échec total et une indexation partielle.
- [ ] Lancer une recette avec une copie du runtime privée de Perl ou d’ExifTool. Vérifier que l’erreur unique explique le blocage, que l’index existant est conservé et que l’indexation réussit après remise en état.
- [ ] Comparer pour chaque parcours les noms, tailles, dates de modification et empreintes des copies avant et après. Consigner les commandes, les résultats et les limites dans U00, puis reprendre U06.3.
