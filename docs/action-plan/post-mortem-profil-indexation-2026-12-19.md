# Post-mortem du 19 décembre 2026 · Galerie vide au lancement de la recette U06.3

## Impact

Après le lancement proposé pour U06.3, les dossiers et les photos des sessions précédentes ont disparu de la vue. L’ajout de dossiers dans cette session a laissé la galerie vide avec le message « Indexation terminée avec des problèmes. ». La recette U06.3 est interrompue.

## Causes et preuves

### Le nouveau binaire a chargé un autre catalogue

La commande de recette proposait de générer un identifiant Tauri unique via `TAURI_CONFIG.identifier`. Sur Windows, Photo Finder ouvre le catalogue et les réglages des sources dans la racine `app_local_data_dir()`, qui dépend de cet identifiant. Le changement de profil était prévu pour isoler la recette. La commande présentait insuffisamment l’effet visible au premier lancement et le chemin de retour au profil habituel. Relancer le bloc complet crée encore un profil différent.

Le profil habituel `io.github.mandrakx.photofinder` contient son catalogue et deux sauvegardes de migration. La lecture SQLite de la base principale en mode immuable montre **4 sources et 158 photos**. La base principale du profil `io.github.mandrakx.u063…` contient **0 photo**. Ces relevés n’incluent pas les journaux SQLite. Ils attestent la présence des données déjà persistées dans le catalogue habituel. Une perte de ces données n’est pas constatée. [Ouverture du catalogue](../../src-tauri/src/gallery.rs) · [Persistance des sélections](../../src-tauri/src/source_selection.rs) · [Identifiant habituel](../../src-tauri/tauri.conf.json)

### La nouvelle sortie de compilation a omis le moteur de métadonnées

Le bloc lançait Cargo dans un répertoire neuf et fournissait les ressources faciales via `PHOTO_FINDER_FACE_ASSETS`. Le `worker-runtime` adjacent contient Python, YuNet et SFace. Il ne contient ni `strawberry/perl/bin/perl.exe` ni `exiftool/exiftool`. Ces deux fichiers existent dans la sortie de développement `target/debug/worker-runtime`.

L’import Windows recherche les deux fichiers à côté de l’exécutable et échoue s’ils sont absents. L’import transforme l’erreur en échec générique d’extraction. L’indexeur exige cette extraction avant de créer l’entrée d’une photo. L’absence du runtime explique donc comment un répertoire de photos lisibles peut produire zéro entrée. Le message de fin agrège les problèmes de lecture et les échecs de source. Il ne permet pas à lui seul d’identifier la dépendance manquante. Aucun rejeu des dossiers de l’utilisateur n’a été réalisé. [Accès au moteur](../../src-tauri/src/worker/windows/exiftool.rs) · [Import](../../src-tauri/src/library.rs) · [Création d’une entrée](../../crates/indexer/src/reconcile.rs) · [Message affiché](../../src/components/FolderTree.tsx)

## Reprise

Pour retrouver le catalogue existant, fermer le binaire de recette et utiliser le lancement habituel de Photo Finder avec l’identifiant `io.github.mandrakx.photofinder`. Vérifier l’affichage avant de décider d’une réindexation. Conserver les deux profils et les sauvegardes. Une comparaison entre versions se fait sur une copie cohérente du catalogue, avec la base et ses journaux associés.

Pour reprendre U06.3, qualifier d’abord un lancement sur profil isolé capable d’indexer des copies. Les corrections sont inscrites dans U00 en tête du plan unique. [Plan détaillé](plan-action-profil-indexation.md) · [File du lanceur](plan-action-unique.md)

Le diagnostic a lu les catalogues en mode immuable. Aucun dossier photo ni fichier original n’a été utilisé ou modifié.
