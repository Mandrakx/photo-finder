# Schéma SQLite du catalogue

La [migration initiale](migrations/0001_initial.sql) utilise les tables `STRICT` et les fonctions JSON de SQLite 3.38 ou plus récent. Le moteur de migration active les clés étrangères à l’ouverture de sa connexion. [Identité des données](../../docs/requirements/02-catalog/data-model.md) · [Stockage local](../../docs/architecture/local-storage.md)

| Tables | Responsabilité |
|---|---|
| `sources`, `files` | Racines privées et emplacements. Le moteur conserve le chemin relatif dans `relative_path` et fournit une clé de comparaison `location_key` selon l’identité de l’emplacement Windows. La clé est unique dans une source. |
| `photos`, `contents` | Fiche logique stable et contenu binaire. Plusieurs fichiers peuvent partager un contenu tout en pointant vers des fiches différentes. Une empreinte BLAKE3 absente correspond à un contenu dont l’empreinte reste à établir. |
| `file_metadata`, `file_places` | Métadonnées extraites et lieu obtenu à partir du GPS, rattachés à la révision courante du fichier. |
| `analyses` | Résultats automatiques par contenu, type, modèle et version. |
| `corrections`, `photo_people`, `photo_place_overrides` | Corrections et associations humaines attachées à la fiche logique. Une ligne avec un `place_id` nul efface le lieu affiché. En l’absence de ligne, le lieu issu du GPS reste disponible. |
| `people`, `places` | Identités de personnes et de lieux. Les homonymes gardent des identifiants distincts. |

Les chemins restent dans le moteur local. Pour changer la révision d’un fichier, le dépôt retire les métadonnées de la révision précédente et publie le nouvel état dans la même transaction. Les analyses de contenu et les annotations des photos gardent leur portée propre. Les cascades SQL retirent uniquement des lignes du catalogue. [Cycle de vie](../../docs/requirements/02-catalog/photo-lifecycle.md) · [Protection des originaux](../../docs/requirements/11-non-functional/original-files-immutability.md)

## Migrations

Le moteur Rust utilise `application_id` pour reconnaître le catalogue et `user_version` pour appliquer les scripts SQL dans l’ordre. La version 2 ajoute les [index d’accès](migrations/0002_catalog_indexes.sql) pour les fichiers par photo et contenu, les dates de prise de vue, les personnes et les lieux. La version 3 crée et remplit l’[index textuel des annotations](migrations/0003_annotation_fts.sql). La version 4 introduit les [travaux persistants](migrations/0004_background_jobs.sql). La version 5 conserve les [identités des sources locales](migrations/0005_local_source_identities.sql) et la version 6 ajoute les [albums virtuels](migrations/0006_virtual_albums.sql). La version 7 stocke les [exclusions réversibles](migrations/0007_catalog_exclusions.sql). Un instantané non versionné est accepté si sa structure correspond au schéma initial de CAT-001 ou si sa base est vide.

`migrate_snapshot` travaille en mémoire à partir d’un instantané SQLite autonome, produit sans dépendance à un journal WAL externe. Pour un catalogue existant à migrer, le moteur produit une copie cohérente via l’API de sauvegarde SQLite, l’écrit sous un nom libre dans une racine d’application validée et la synchronise avant la migration. Les scripts s’exécutent dans une transaction qui publie la version cible après le contrôle d’intégrité. L’appel renvoie les octets du catalogue migré. Le raccordement au stockage applicatif doit vérifier l’identité du catalogue et de ses fichiers auxiliaires avant d’ouvrir les connexions. [Évolution du schéma](../../docs/requirements/02-catalog/database-migrations.md) · [Contrat de fichiers](../../docs/requirements/12-interfaces/filesystem-access-contract.md)

Si l’écriture de la sauvegarde échoue, l’appel renvoie une erreur et la migration s’arrête. Une éventuelle sortie partielle exige les contrôles d’intégrité de restauration. [Sauvegarde et restauration](../../docs/adr/0017-backup-and-recovery.md)

La [version 8](migrations/0008_catalog_text.sql) étend FTS5 aux métadonnées et noms liés. Les modifications d’une transaction enregistrent les fiches touchées dans une liste de travail. `CatalogWriter` recalcule leur texte en une passe avant la validation, ce qui publie les résultats avec les données qui les ont produits.

## Connexions et transactions

`CatalogWriter` et `CatalogReader` configurent des connexions déjà ouvertes sur un catalogue local validé. Le premier vérifie le mode WAL, active les clés étrangères et utilise une transaction `IMMEDIATE` pour les écritures. Le second exige une connexion ouverte en lecture seule et garde un instantané cohérent pendant toute la lecture. Chaque nouvelle lecture voit les changements déjà validés. Les connexions attendent au plus cinq secondes la disponibilité d’un verrou SQLite. Le mode `synchronous = FULL` rend durables les validations du journal. Les scripts et opérations groupées s’exécutent sous le contrôle du moteur, qui conserve la maîtrise des transactions et du catalogue ouvert. [Plan du catalogue](../../docs/action-plan/implementation-plan.md#lot-cat)

## Dépôts de données

`edit_photo_preferences` applique les changements de note et de favori avec contrôle de révision. La note zéro est une valeur enregistrée. Réinitialiser une note la retire et retirer un favori conserve la note. `photo_page_by_preference` combine un seuil de note et les favoris sur le même instantané paginé.

`edit_photo_keyword` ajoute ou retire un libellé personnel avec contrôle de révision et synchronise la recherche FTS5 dans la même transaction. Les différences de casse et les espaces superflus ne créent pas un second libellé. `photo_keywords` restitue les valeurs manuelles, importées et suggérées ainsi que les exclusions. Son résultat `effective()` applique les exclusions aux valeurs importées pour les futurs consommateurs de la recherche unifiée. Les valeurs d’origine restent dans leurs champs respectifs.

`CatalogWriter::apply_changes` applique les changements dans l’ordre fourni au sein d’une transaction. Une référence invalide, une contrainte SQLite violée ou une révision de fichier périmée annule tout le lot. Un changement de révision retire les métadonnées de la précédente et permet de publier les nouvelles dans le même lot.

`CatalogChange::MoveFile` actualise l’emplacement dans SQLite en conservant l’identifiant du fichier, la fiche, ses corrections et les métadonnées de la révision. L’opération exige que le fichier corresponde encore à l’emplacement, à la révision et au contenu observés. `CatalogReader::files_by_content` fournit les candidats à l’indexeur, qui doit lever toute ambiguïté avant de confirmer un déplacement.

`CatalogReader::photo_page` parcourt les fiches par identifiant avec une borne exclusive. Le curseur `next_after` est présent lorsque l’instantané contient une page suivante. Entre les appels, une nouvelle fiche triée avant le curseur sera visible lors d’un nouveau parcours. `photo_details` charge dans un même instantané les emplacements, les métadonnées extraites, les analyses mutualisées par contenu et les corrections propres à la fiche.

`CatalogReader::search_annotations` recherche les titres et descriptions textuels et les mots-clés saisis dans les corrections (`title`, `description`, `keywords`). Le champ `keywords` prend un tableau JSON de chaînes. Le tokenizer rapproche « été » et « ete ». L’index suit les corrections dans la même transaction, y compris les ajouts, changements et retraits de mots-clés. Le moteur de recherche raccordera les autres champs et la galerie filtrée. [Recherche dans les champs écrits](../../docs/requirements/03-search/full-text-search.md)

Le moteur demande à `CatalogReader::analysis_for_content` la version exacte du modèle choisi. Si cette version manque, il lance le calcul pour la révision du fichier observée. `CatalogChange::PublishAnalysis` vérifie la révision et le contenu du fichier dans la transaction avant d’enregistrer le résultat. Une répétition pour la même clé conserve le résultat déjà enregistré. Les versions antérieures et les corrections manuelles restent consultables. [Versions de modèles](../../docs/adr/0016-model-versioning.md)

## Inscription d’une source locale

Le moteur reconstruit son registre commun avec `CatalogReader::load_source_registry` en lui transmettant toutes les racines applicatives réservées. `CatalogWriter::register_local_source` reçoit le dossier choisi et conserve les handles de vérification jusqu’à la validation SQLite. Il réutilise l’identifiant d’une racine déjà cataloguée en comparant son identité réelle. Le dossier nouvellement inscrit entre dans le registre d’accès après le commit. Les identités indémontrables, notamment les accès UNC, bloquent l’inscription par cette voie. [Gestion des sources](../../docs/requirements/01-indexing/source-management.md)

## Travaux persistants

`CatalogWriter::enqueue_job` déduplique la même source, opération, cible, révision et configuration. La configuration est un identifiant stable fourni par le moteur. `CatalogChange::EnqueueJob` permet d’enregistrer dans le même lot une opération de suivi, comme la synchronisation d’un index secondaire.

`checkpoint_job` vérifie la séquence courante puis valide ensemble le changement d’état, les compteurs d’étape et les résultats du lot. Au démarrage, `recover_interrupted_jobs` remet les travaux interrompus en attente à leur dernière étape validée et conserve les pauses et l’attente d’une source. L’ordonnanceur appelle cette reprise avant de distribuer les travaux et émet les instantanés à partir de leur état validé. [Travaux de fond](../../docs/adr/0015-background-jobs.md) · [Événements de progression](../../docs/requirements/12-interfaces/indexing-events.md)

```powershell
cargo test --locked --manifest-path crates/catalog/Cargo.toml
python -B -m unittest discover -s crates/catalog/tests
```
