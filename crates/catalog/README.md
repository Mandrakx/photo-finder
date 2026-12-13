# Schéma SQLite du catalogue

Le [schéma initial](schema.sql) utilise SQLite 3.38 ou plus récent pour les tables `STRICT` et les fonctions JSON. Le moteur active les clés étrangères à l’ouverture de chaque connexion. [Identité des données](../../docs/requirements/02-catalog/data-model.md) · [Stockage local](../../docs/architecture/local-storage.md)

| Tables | Responsabilité |
|---|---|
| `sources`, `files` | Racines privées et emplacements. Le moteur conserve le chemin relatif dans `relative_path` et fournit une clé de comparaison `location_key` selon l’identité de l’emplacement Windows. La clé est unique dans une source. |
| `photos`, `contents` | Fiche logique stable et contenu binaire. Plusieurs fichiers peuvent partager un contenu tout en pointant vers des fiches différentes. Une empreinte BLAKE3 absente correspond à un contenu dont l’empreinte reste à établir. |
| `file_metadata`, `file_places` | Métadonnées extraites et lieu obtenu à partir du GPS, rattachés à la révision courante du fichier. |
| `analyses` | Résultats automatiques par contenu, type, modèle et version. |
| `corrections`, `photo_people`, `photo_place_overrides` | Corrections et associations humaines attachées à la fiche logique. Une ligne avec un `place_id` nul efface le lieu affiché. En l’absence de ligne, le lieu issu du GPS reste disponible. |
| `people`, `places` | Identités de personnes et de lieux. Les homonymes gardent des identifiants distincts. |

Les chemins restent dans le moteur local. Pour changer la révision d’un fichier, le dépôt retire les métadonnées de la révision précédente et publie le nouvel état dans la même transaction. Les analyses de contenu et les annotations des photos gardent leur portée propre. Les cascades SQL retirent uniquement des lignes du catalogue. [Cycle de vie](../../docs/requirements/02-catalog/photo-lifecycle.md) · [Protection des originaux](../../docs/requirements/11-non-functional/original-files-immutability.md)

CAT-002 versionnera le schéma et ses migrations. CAT-003 configurera les transactions, le WAL et les index d’accès. Les tables FTS5 relèvent de CAT-006. [Plan du catalogue](../../docs/action-plan/implementation-plan.md#lot-cat)

Depuis la racine du dépôt, `python -B -m unittest discover -s crates/catalog/tests` exécute les essais dans une base en mémoire.
