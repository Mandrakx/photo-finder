# Validation de Photo Finder

## Corpus de référence QA-001

Le [manifeste](corpus/reference-v1/manifest.json) décrit trois PNG géométriques de 48 × 32 pixels, leurs métadonnées EXIF et les réponses attendues du parcours de référence. Les images se trouvent sous [`sources/local`](corpus/reference-v1/sources/local/) et [`sources/nas`](corpus/reference-v1/sources/nas/). Le manifeste reste en dehors des dossiers à indexer.

| Cas | Résultat attendu |
|---|---|
| Marie et Paul, en Bretagne en 2022 avec un chien | Deux Marie sont proposées. Après sélection de Marie A., la recherche retourne `p-nas`. Retirer la période ajoute `p-hors-periode` et garde les deux personnes. |
| Photo sans coordonnées | `p-sans-gps` conserve sa date de prise de vue. Son GPS extrait et son lieu inféré restent vides. |
| NAS interrompu | La miniature de `p-nas` est visible avant la fin des analyses. Après correction du lieu puis déconnexion, la fiche et sa miniature restent visibles et la disponibilité vaut `source_offline`. |

Les pixels abstraits sont générés sans image d’entrée, et les dates EXIF et coordonnées GPS sont encodées dans les fichiers. Les personnes et objets de `fixture_labels` sont des résultats fictifs à injecter dans les doublures de reconnaissance. Le lieu de ces étiquettes est une annotation du scénario, y compris pour les photos sans GPS. Le GPS et les dates sont vérifiables par un vrai décodeur.

Pour un essai d’indexation, copier les deux sous-dossiers de sources dans deux emplacements de recette dédiés, dont un partage SMB de test si le parcours l’exige. Inscrire ces deux racines en lecture seule et placer le catalogue, les caches et les rapports dans un espace applicatif distinct. Pour reproduire la coupure du manifeste, isoler uniquement le partage de recette. [Protection des originaux](../docs/requirements/11-non-functional/original-files-immutability.md) · [Parcours de référence](../docs/requirements/00-product/user-stories.md)

`python -B qa/reference_corpus.py` vérifie les PNG versionnés octet par octet. Son option `--archive` produit sur la sortie standard une archive ZIP avec les mêmes trois images et le manifeste. Le générateur ne modifie aucun fichier.

## Benchmark d’indexation

### Mesure sur le poste

Préparer environ 1 000 photos représentatives des formats, résolutions et usages de la photothèque, avec des exemples comportant des visages, des objets et des données GPS. Pour une photothèque sur disque dur mécanique, lire l’échantillon directement depuis ce disque. Pour comparer le HDD, le SSD et le NAS, utiliser le même échantillon sur chaque support. Le moteur accède aux dossiers de test en lecture seule. Garder les modèles, les données de géocodage, les catalogues neufs et les caches dans un espace applicatif privé sur SSD, distinct de toutes les sources.

Pour la mesure précoce INT-014, compiler `cargo build --manifest-path src-tauri/Cargo.toml --locked --example import_benchmark`. Copier l’exécutable dans l’espace applicatif de qualification, à côté du dossier `worker-runtime` Strawberry Perl et ExifTool qualifié sous LPAC. Depuis la racine du dépôt, exécuter `python -B -m qa.import_benchmark EXE SOURCE_SYNTHETIQUE ESPACE_APPLICATIF NOMBRE` avec Python 3.11 ou ultérieur. Chaque passage ouvre un catalogue neuf, démarre l’import réel et consulte la galerie toutes les 25 ms jusqu’à la première fiche. Le temps final inclut la lecture paginée de toutes les fiches. Le lanceur contrôle les chemins, tailles, dates de modification, attributs et empreintes de la source avant et après chaque passage. Le champ `partial_gallery_observed` indique si la première page a prouvé qu’une partie seulement de l’échantillon était visible. Pour observer deux lots, prévoir au moins 33 images distinctes.

La projection précoce concerne uniquement l’import local des métadonnées. Le protocole QA-003 complet ci-dessous exige aussi le décodage, les miniatures, les analyses, le géocodage, les mesures par phase et l’essai sur NAS. [Lanceur complet](indexing_benchmark.py)

- Appeler `benchmark(index_sample, source=…, workspace=…, medium=…, sample_size=…)` une fois par support mesuré. Utiliser `medium="hdd"` pour un disque dur mécanique local, `medium="ssd"` pour un SSD ou `medium="nas"` pour un partage réseau. Le nombre attendu correspond aux photos distinctes à publier. Écarter les doublons exacts lors de la préparation de cet échantillon de débit.
- Préinstaller les modèles et les ressources GPS. Bloquer les communications Internet pendant les passages et autoriser l’accès au NAS uniquement pendant le scénario qui l’utilise. Vérifier une recherche locale après indexation dans cet environnement.
- Chronométrer de la première lecture jusqu’à la publication du catalogue. Renvoyer les durées des phases `read`, `decode`, `thumbnails`, `image_analysis`, `face_analysis`, `object_detection`, `gps_geocoding` et `catalog`. Une photo sans visage ou GPS peut être indexée avec un résultat vide pour cette étape. La localisation visuelle relève de la V2.
- Consigner les versions, les modèles, le matériel, les réglages de lots et l’état du cache système. Relever l’occupation et la mémoire GPU, l’activité CPU et le débit disque ou SMB. Les durées des phases peuvent se chevaucher. La projection repose sur le temps écoulé de bout en bout.
- Le lanceur effectue trois passages avec des répertoires neufs et retient la projection la plus lente pour 60 000 photos. La cible est 12 heures, soit environ 1,39 photo/s. Si des passages se trouvent de part et d’autre du seuil, agrandir l’échantillon et reprendre les trois mesures. Conserver les rapports et répertoires de travail dans l’espace applicatif local.

### Qualification des ouvertures sur la source

Sur Windows, lancer `python -B -m qa.qualify_import_access DOSSIER_DE_QUALIFICATION` avec le dossier temporaire privé `photo-finder-idx005-*` créé par `src-tauri/tests/qualify-exiftool.ps1`. Le script compile hors ligne une copie du commit courant avec une sonde au point d’appel de `NtCreateFile` du module `source-access`. Il vérifie d’abord deux demandes d’accès en écriture sur un fichier texte témoin, l’une refusée pour incompatibilité de partage et l’autre accordée. Aucun octet n’est écrit via ces handles.

Le second processus importe une copie synthétique JPEG et confirme sa publication en galerie. Pendant l’import, la sonde identifie par handles la racine de la copie et ses enfants directs. Elle rapporte la portée, le masque d’accès, la disposition d’ouverture, les options et le statut Windows de chaque groupe d’appels. Un droit hors de la liste de lecture, une disposition autre que `FILE_OPEN` ou l’option de suppression à la fermeture fait échouer la recette, même si Windows a refusé la demande. Les instantanés de la source encadrent l’exécution.

La mesure couvre les ouvertures relatives de ce module dans le processus instrumenté, sur une arborescence synthétique plate. Les appels hors du module, les processus enfants et les opérations sur des handles déjà acquis demandent des contrôles complémentaires. Le système conserve sa configuration d’audit.

### Si la RTX 3090 manque la cible

Traiter le goulot mesuré. Par exemple, si le NAS domine, essayer une zone de travail sur le SSD local pour les dérivés. Si le décodage domine, ajuster la concurrence CPU. Si la mémoire GPU sature, tester des lots plus petits. Refaire le test sur les supports mesurés après chaque modification significative.

Si le GPU reste limitant, la [NVIDIA RTX PRO 6000 Blackwell Workstation Edition](https://www.nvidia.com/en-us/products/workstations/professional-desktop-gpus/rtx-pro-6000/) et ses 96 Go constituent une option sur le poste, sous réserve de compatibilité matérielle et d’un gain mesuré. Pour une première comparaison ponctuelle, AWS propose [EC2 G7e à Francfort](https://aws.amazon.com/about-aws/whats-new/2026/07/amazon-g7e-additional-regions/) avec la variante serveur du GPU. Les différences de CPU, de stockage et de pilotes limitent la transposition des résultats. Valider le débit end-to-end sur le poste avant de retenir une configuration.

Pour cet essai facultatif, préparer un environnement distant isolé avec les modèles et un corpus public ou synthétique constitué indépendamment. Récupérer ou générer le corpus depuis cet environnement si possible. Contrôler sa provenance et son manifeste avant exécution. Le NAS, le catalogue, les identifiants locaux, les originaux et leurs dérivés sont exclus de cet environnement. Comparer les deux GPU avec le même corpus de référence, les mêmes modèles et les mêmes réglages. Conserver la preuve du périmètre des données reçues et supprimer les ressources temporaires après l’essai.

## Tests de validation

Depuis la racine du dépôt, exécuter `python -B -m unittest discover -s qa`. Les tests du corpus contrôlent la reproductibilité, les métadonnées des PNG et la cohérence du manifeste. Les tests du lanceur simulent les résultats du moteur. La validation sur la RTX 3090 exige le pipeline local, ses modèles et un dossier témoin sur le support mesuré.
