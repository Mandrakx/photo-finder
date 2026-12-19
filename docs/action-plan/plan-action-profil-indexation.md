# Plan correctif · Profil et indexation Windows

Ce plan détaille les critères U00 du lanceur. A0 coche les critères du plan unique après revue de la recette. [Incident et preuves](post-mortem-profil-indexation-2026-12-19.md) · [Plan piloté](plan-action-unique.md)

## U00.1 · Distinguer et qualifier les profils

- [x] Relever l’identifiant et le catalogue résolu pour le binaire de développement, la distribution Windows et les recettes. Vérifier que les lancements ordinaires successifs partagent l’identifiant stable `io.github.mandrakx.photofinder`.
- [x] Fournir un point d’entrée documenté pour le lancement ordinaire et un mode de recette explicite. Afficher l’identifiant et la racine applicative au démarrage de la recette. Garder le même profil lors d’une relance de ce cas.
- [x] Créer sur une version de référence un profil de validation contenant deux sources de copies, des photos indexées et une annotation témoin. Fermer l’application et conserver un instantané cohérent du catalogue.
- [x] Ouvrir ce profil de validation avec la version candidate, puis redémarrer. Relever les sources, les compteurs et l’annotation avant et après. Vérifier aussi qu’un profil de recette distinct démarre vide.
- [x] Documenter le retour au profil habituel et consigner le résultat de migration. En cas d’écart, garder les bases et journaux pour diagnostic avant de proposer une réindexation.

## U00.2 · Rendre l’indexation possible depuis une sortie neuve

- [x] Identifier le runtime Perl/ExifTool déjà qualifié et réutiliser sa préparation avec la sortie Cargo du binaire testé. Vérifier les chemins adjacents consommés par le worker Windows et la coexistence avec Python, YuNet et SFace.
- [x] Ajouter au lancement un contrôle des fichiers attendus et une sonde du worker sur un JPEG synthétique. Consigner le chemin du binaire et la provenance du runtime qualifié dans le rapport.
- [x] Avec une sortie Cargo et un profil de recette neufs, indexer un premier dossier et vérifier le nombre et le contenu des photos affichées dans la galerie.
- [x] Ajouter d’autres dossiers et vérifier qu’ils sont correctement indexés.
- [x] Rouvrir le même profil et vérifier que les photos du premier dossier sont toujours présentes.
- [x] Vérifier séparément la sélection d’un sous-dossier et la navigation depuis l’arbre.
- [x] Rejouer l’indexation du même dossier et vérifier que les entrées restent à jour sans doublon.

**Recette manuelle du 19 décembre 2026.** Sous Windows, dans le profil isolé `io.github.mandrakx.u00…`, le premier dossier affiche les 7 photos attendues et les conserve après réouverture. L’utilisateur confirme aussi avoir ajouté et indexé de nouveaux dossiers. L’essai utilise le binaire de recette construit avec une copie adjacente de Perl et d’ExifTool. L’automatisation de cette préparation, le contrôle du runtime au lancement et le diagnostic de panne restent à valider. Le bandeau d’import ne distingue pas encore les dossiers en attente du dossier en traitement.

**Validation automatisée sur main.** La préparation Cargo et la sonde de métadonnées ont réussi. La sélection du sous-dossier, l’affichage des deux JPEG et le rejeu sont vérifiés dans la recette WebView2. Voir le [résultat U00.2 et les journaux](plan-action-unique.md#p0--corriger-les-bugs-prioritaires).

## U00.3 · Identifier la panne et permettre la reprise

- [x] Distinguer une source hors ligne, une photo en erreur et un worker de métadonnées indisponible. Contrôler le worker une fois avant le parcours et propager une erreur dédiée avec une consigne compréhensible.
- [x] Donner au journal une cause exploitable et les compteurs pertinents. Vérifier que l’interface distingue zéro résultat dans un dossier vide, un échec total et une indexation partielle.
- [x] Lancer une recette avec une copie du runtime privée de Perl ou d’ExifTool. Vérifier que l’erreur unique explique le blocage, que l’index existant est conservé et que l’indexation réussit après remise en état.
- [x] Comparer pour chaque parcours les noms, tailles, dates de modification et empreintes des copies avant et après. Consigner les commandes, les résultats et les limites dans U00, puis reprendre U06.3.

Depuis la racine, sur le binaire Cargo Windows x64 debug avec runtime adjacent, utiliser `./docs/action-plan/controler-lot.ps1 -Phase Recette -Commande pwsh -Rejouer -Arguments @('-NoProfile','-File','src-tauri/tests/qualify-gallery-webview.ps1','-IndexingExecutable','target/u00.2-main/debug/photo-finder.exe','-MetadataRecovery')`. La recette retire le script ExifTool de sa propre copie du runtime, conserve le profil entre les essais et compare les manifestes des photos synthétiques. [Résultats et journaux U00](plan-action-unique.md#p0--corriger-les-bugs-prioritaires)
