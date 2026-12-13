# Benchmark d’indexation Photo Finder

## Mesure sur le poste

Préparer environ 1 000 photos représentatives des formats, résolutions et usages de la photothèque, avec des exemples comportant des visages, des objets et des données GPS. Pour une photothèque sur disque dur mécanique, lire l’échantillon directement depuis ce disque. Pour comparer le HDD, le SSD et le NAS, utiliser le même échantillon sur chaque support. Le moteur accède aux dossiers de test en lecture seule. Garder les modèles, les données de géocodage, les catalogues neufs et les caches dans un espace applicatif privé sur SSD, distinct de toutes les sources.

Le lanceur Python de [`indexing_benchmark.py`](indexing_benchmark.py) appelle le futur adaptateur d’indexation locale. Cet adaptateur recevra le dossier source et un espace de travail vide pour chaque passage. Il utilisera le pipeline de production et renverra un `IndexingResult` quand les résultats de toutes les étapes seront consultables dans le catalogue. Le dépôt contient actuellement le lanceur et ses tests. Le raccordement au moteur est suivi dans le [plan](../docs/action-plan/implementation-plan.md#qa-003).

- Appeler `benchmark(index_sample, source=…, workspace=…, medium=…, sample_size=…)` une fois par support mesuré. Utiliser `medium="hdd"` pour un disque dur mécanique local, `medium="ssd"` pour un SSD ou `medium="nas"` pour un partage réseau. Le nombre attendu correspond aux photos distinctes à publier. Écarter les doublons exacts lors de la préparation de cet échantillon de débit.
- Préinstaller les modèles et les ressources GPS. Bloquer les communications Internet pendant les passages et autoriser l’accès au NAS uniquement pendant le scénario qui l’utilise. Vérifier une recherche locale après indexation dans cet environnement.
- Chronométrer de la première lecture jusqu’à la publication du catalogue. Renvoyer les durées des phases `read`, `decode`, `thumbnails`, `image_analysis`, `face_analysis`, `object_detection`, `gps_geocoding` et `catalog`. Une photo sans visage ou GPS peut être indexée avec un résultat vide pour cette étape. La localisation visuelle relève de la V2.
- Consigner les versions, les modèles, le matériel, les réglages de lots et l’état du cache système. Relever l’occupation et la mémoire GPU, l’activité CPU et le débit disque ou SMB. Les durées des phases peuvent se chevaucher. La projection repose sur le temps écoulé de bout en bout.
- Le lanceur effectue trois passages avec des répertoires neufs et retient la projection la plus lente pour 60 000 photos. La cible est 12 heures, soit environ 1,39 photo/s. Si des passages se trouvent de part et d’autre du seuil, agrandir l’échantillon et reprendre les trois mesures. Conserver les rapports et répertoires de travail dans l’espace applicatif local.

## Si la RTX 3090 manque la cible

Traiter le goulot mesuré. Par exemple, si le NAS domine, essayer une zone de travail sur le SSD local pour les dérivés. Si le décodage domine, ajuster la concurrence CPU. Si la mémoire GPU sature, tester des lots plus petits. Refaire le test sur les supports mesurés après chaque modification significative.

Si le GPU reste limitant, la [NVIDIA RTX PRO 6000 Blackwell Workstation Edition](https://www.nvidia.com/en-us/products/workstations/professional-desktop-gpus/rtx-pro-6000/) et ses 96 Go constituent une option sur le poste, sous réserve de compatibilité matérielle et d’un gain mesuré. Pour une première comparaison ponctuelle, AWS propose [EC2 G7e à Francfort](https://aws.amazon.com/about-aws/whats-new/2026/07/amazon-g7e-additional-regions/) avec la variante serveur du GPU. Les différences de CPU, de stockage et de pilotes limitent la transposition des résultats. Valider le débit end-to-end sur le poste avant de retenir une configuration.

Pour cet essai facultatif, préparer un environnement distant isolé avec les modèles et un corpus public ou synthétique constitué indépendamment. Récupérer ou générer le corpus depuis cet environnement si possible. Contrôler sa provenance et son manifeste avant exécution. Le NAS, le catalogue, les identifiants locaux, les originaux et leurs dérivés sont exclus de cet environnement. Comparer les deux GPU avec le même corpus de référence, les mêmes modèles et les mêmes réglages. Conserver la preuve du périmètre des données reçues et supprimer les ressources temporaires après l’essai.

## Tests du lanceur

Depuis la racine du dépôt, exécuter `python -B -m unittest discover -s qa`. Les tests simulent les résultats du moteur. La validation sur la RTX 3090 exige le pipeline local, ses modèles et un dossier témoin sur le support mesuré.
