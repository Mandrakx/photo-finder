# OBJ-001 · Évaluation locale de RT-DETR

Le 16 décembre 2026, RT-DETR R50-vd a retrouvé les huit instances annotées sur les huit vues de qualification. Son débit a atteint 40,92 images/s par lots de quatre sur une RTX 3090. Ce résultat porte sur cinq catégories COCO et sept images sources distinctes. L’adoption pour la distribution Windows reste en attente d’une recette du runtime natif et d’un échantillon plus représentatif. [Résultats détaillés](resultats-rt-detr.json)

La [qualification Windows sous LPAC](#windows-natif-sous-lpac) a depuis reproduit les 32 régions des vingt vues avec ONNX Runtime. Le fournisseur DirectML atteint 20,41 images/s en lot unitaire.

## Mesures

| Taille du lot | Lots chronométrés | Latence médiane par lot | 95e centile par lot | Images/s |
|---:|---:|---:|---:|---:|
| 1 | 24 | 44,77 ms | 58,00 ms | 21,23 |
| 4 | 6 | 97,40 ms | 100,90 ms | 40,92 |

Le poste utilise WSL2, une NVIDIA GeForce RTX 3090, CUDA 12.8, PyTorch 2.8.0+cu128, Transformers 4.57.0 et des poids FP32. Le chargement du processeur d’images et du modèle, transfert GPU compris, a pris 1,59 s. Le pic alloué par PyTorch est de 684 098 048 octets et le pic réservé de 1 048 576 000 octets. Ces deux compteurs couvrent le modèle et les deux tailles de lot. Les allocations du pilote et des autres processus sortent de leur périmètre.

Chaque série commence par un lot de chauffe, puis parcourt trois fois les huit vues déjà décodées en RAM. La latence comprend le prétraitement RGB vers 640 × 640, le transfert GPU, l’inférence, la conversion des régions et la synchronisation CUDA. Le débit divise le nombre d’images par le temps cumulé. Le 95e centile utilise le rang supérieur et, avec six lots de quatre, correspond au maximum mesuré. Les résultats détaillés correspondent au dernier passage en lot unitaire.

## Images et annotations

Les sept copies d’essai correspondent octet pour octet aux fichiers de scikit-image 0.25.2. Les rectangles de référence ont été tracés par inspection visuelle avant la première inférence. Les images géométriques de QA-001 portent des annotations fictives destinées au parcours applicatif. [Empreintes publiques scikit-image](https://github.com/scikit-image/scikit-image/blob/v0.25.2/skimage/data/_registry.py) · [Corpus QA-001](../../qa/README.md)

| Vue | Instances annotées | Résultat dans les cinq catégories |
|---|---|---|
| astronaut.png | Une personne | Retrouvée |
| camera.png | Une personne | Retrouvée |
| chelsea.png | Un chat | Retrouvé |
| coffee.png | Une tasse et une cuillère | Toutes deux retrouvées |
| horse.png | Un cheval en silhouette | Retrouvé |
| coins.png et rocket.jpg | Aucune | Aucune détection |
| two-cats | Deux copies de chelsea.png juxtaposées en mémoire | Deux régions distinctes, scores 0,951 et 0,948 |

Pour chaque image, les prédictions retenues au seuil de confiance 0,50 sont appariées par score décroissant au rectangle restant de même classe offrant le meilleur recouvrement. Le seuil d’intersection sur union est de 0,50. Sur les cinq classes annotées, on compte huit vrais positifs, zéro faux positif et zéro omission, soit une précision et un rappel de 100 %. Une prédiction supplémentaire de classe `diningtable` sur coffee.png, au score 0,913, figure dans la sortie brute et hors du calcul des cinq classes. Le montage réutilise le même chat et les deux témoins négatifs couvrent seulement deux scènes. Une évaluation d’images encombrées, d’occultations, de petites instances et d’autres catégories reste nécessaire pour estimer les erreurs en bibliothèque réelle.

## Reproduction hors ligne

1. Préparer une destination de qualification isolée avec Python 3.12 et les versions de bibliothèques ci-dessus. Monter en lecture seule `rtdetr_r50vd/` et `samples/` dans le répertoire de travail. Utiliser les sept fichiers originaux de la distribution scikit-image 0.25.2, sans réencodage. Le script contrôle leurs sept empreintes et celles des trois artefacts du modèle avant import de PyTorch.
2. Fournir `config.json`, `preprocessor_config.json` et `model.safetensors` à la révision `df939e661d8c52e80608d1ec566561aabd25a4e7`. L’empreinte SHA-256 des poids est `5263d5521eff3e356f6cd8a371fd5dfb891725beda5f713674f79669115cdc64`. La fiche à cette révision déclare Apache-2.0. Une distribution embarquant les poids devra inclure la licence et les mentions applicables. [Fiche du modèle](https://huggingface.co/PekingU/rtdetr_r50vd/blob/df939e661d8c52e80608d1ec566561aabd25a4e7/README.md)
3. Dans le lanceur de qualification, monter le script comme `/work/evaluation.py` et l’appeler avec `python3 -B evaluation.py` depuis `/work`. La mesure a utilisé bubblewrap 0.9.0 avec espaces de noms isolés, réseau privé, capacités supprimées, système et dépendances en lecture seule, GPU via `/dev/dxg` et espace temporaire en mémoire. Les dossiers de photos, lecteurs Windows, répertoire personnel et NAS étaient hors des montages du processus. Le parent collecte le JSON sur stdout. [Script et rectangles de référence](evaluation.py)

La qualification native Windows reste ouverte. Sur le runtime LPAC préparé avec PyTorch 2.9.1 et Transformers 4.56.2, l’import de PyTorch a échoué avant l’inférence, lors du chargement de `_overlapped` par `asyncio` (WinError 10013). Le résultat GPU ci-dessus est celui du runtime WSL2. Aucun original utilisateur n’est intervenu dans les mesures.

## Douze vues difficiles

Le 16 décembre 2026 à 23 h 40 UTC, RT-DETR a retrouvé **12 des 19 instances annotées** au seuil de confiance de 0,50 et au seuil d’IoU de 0,50. Les six faux positifs correspondent à des fragments d’objets occultés. Les huit vues historiques ont ensuite donné les mêmes comptes par vue que la première qualification. [Annotations, régions prédites et mesures du jeu difficile](resultats-rt-detr-difficiles.json)

| Groupe (trois vues chacun) | Instances | Retrouvées | Faux positifs | Omissions | Prédictions hors des cinq classes |
|---|---:|---:|---:|---:|---:|
| Petites instances | 5 | 1 | 0 | 4 | 2 |
| Occultations | 3 | 0 | 6 | 3 | 0 |
| Montages de plusieurs classes | 11 | 11 | 0 | 0 | 2 |
| Témoins négatifs | 0 | 0 | 0 | 0 | 1 |
| **Total** | **19** | **12** | **6** | **7** | **5** |

Sur les cinq catégories annotées, la précision atteint 66,7 % (12/18) et le rappel 63,2 % (12/19). Les annotations du jeu difficile ont été définies avant l’inférence à partir des rectangles historiques. Le script transforme les copies en mémoire et projette les références avec la même mise à l’échelle et la même translation que les pixels.

- **Petites instances.** Sur des fonds de pièces ou de fusée de 640 × 640 pixels, les cinq rectangles de référence ont chacun une aire inférieure à 1 024 pixels carrés. Le détecteur retrouve le plus grand des deux chevaux, au score de 0,519. Il manque le second cheval, le chat et les deux personnes.
- **Occultations.** Une bande opaque centrale couvre de 30 à 35 % du rectangle du chat, du cheval ou de la personne. Les extrémités restent visibles et la référence englobe l’instance entière. Chaque vue produit deux régions de la bonne classe, de part et d’autre de la bande. Aucune n’atteint l’IoU de 0,50 avec le rectangle attendu.
- **Montages.** Les trois vues réunissent des objets de tailles et de classes différentes sur des fonds texturés. Les onze instances sont retrouvées, dont deux personnes dans une vue et deux chats dans une autre. Les régions collées sont disjointes et leurs bords rectangulaires restent visibles.
- **Témoins négatifs.** Le recadrage des pièces, le montage de pièces devant une fusée et le damier géométrique donnent zéro détection dans les cinq catégories. Le damier reçoit une prédiction de lit au score de 0,508. Les quatre autres prédictions hors périmètre sont deux fours sur les fonds de pièces et deux tables sur les scènes avec tasse.

| Taille du lot | Lots chronométrés | Latence médiane par lot | 95e centile | Images/s |
|---:|---:|---:|---:|---:|
| 1 | 36 | 43,20 ms | 53,60 ms | 22,63 |
| 4 | 9 | 87,24 ms | 91,35 ms | 46,20 |

Sur la RTX 3090 et le runtime WSL2 décrits plus haut, le chargement a pris 1,70 s. Les pics PyTorch atteignent 684 098 048 octets alloués et 1 048 576 000 octets réservés. Chaque taille de lot a reçu un passage de chauffe sur son premier lot puis trois passages chronométrés sur les douze vues. Sur neuf lots de quatre, le 95e centile correspond au maximum mesuré.

Dans le même runtime isolé, exécuter `python3 -B evaluation.py --suite difficult`. Sans argument, le script conserve le protocole de base. Depuis la racine du dépôt, `python -B -m unittest discover -s worker/objects -p test_evaluation.py` vérifie les transformations, les annotations et le recalcul des scores archivés sans GPU.

Les douze vues sont dérivées des mêmes sept copies publiques ou de géométrie synthétique. Les mesures caractérisent ces transformations contrôlées. L’estimation des performances en photothèque demande des scènes indépendantes, des occultations naturelles et davantage de classes annotées. L’adoption reste ouverte sur le runtime de production Windows.

## Windows natif sous LPAC

Le 16 décembre 2026 à 23 h 58 UTC, l’export ONNX FP32 de RT-DETR R50-vd a reproduit les détections de référence sur les huit vues de base et les douze vues difficiles. Les deux fournisseurs natifs ont retrouvé les 32 régions émises sous WSL2, y compris les fragments sur les objets occultés et les détections hors des cinq classes. Les nombres de vrais positifs, faux positifs, omissions et détections hors périmètre coïncident pour chaque vue. La difficulté avec les petites instances et les occultations persiste.

| Mesure (lot unitaire, vingt vues après une chauffe) | CPU Windows | DirectML Windows |
|---|---:|---:|
| Chargement de la session ONNX | 0,96 s | 1,37 s |
| Médiane par vue | 854,87 ms | 35,28 ms |
| Débit sur les vingt vues | 1,17 image/s | 20,41 images/s |
| Régions appariées, même classe et IoU ≥ 0,50 | 32/32 | 32/32 |
| IoU minimale avec la région WSL2 appariée | 0,999639 | 0,999639 |
| Écart absolu maximal de score | 0,002858 | 0,002853 |

Le calcul inclut le redimensionnement RGB à 640 × 640, la conversion des pixels en FP32, l’appel synchrone au modèle, le retour en RAM et le décodage des sorties. Les copies et montages sont déjà décodés en mémoire. Chaque vue a une seule mesure chronométrée. ONNX Runtime déclare le fournisseur demandé en première position. Pour la passe DirectML, il déclare également le fournisseur CPU. La répartition des opérateurs et l’identité de l’adaptateur graphique ne sont pas instrumentées. [Régions et scores CPU](resultats-rt-detr-lpac-cpu.json) · [Régions et scores DirectML](resultats-rt-detr-lpac-dml.json)

Une seconde exécution complète pour chaque fournisseur a servi au relevé mémoire. Le parent Windows a filtré les processus par le chemin exact de l’interpréteur du runtime isolé et interrogé ses compteurs de pic toutes les 50 ms environ. Les maxima observés de `PeakWorkingSet64` sont de 395 771 904 octets en CPU (301 observations) et 496 381 952 octets en DirectML (128 observations). Les pics observés de `PeakPagedMemorySize64` sont respectivement de 912 232 448 et 1 525 301 248 octets. Ces compteurs Windows décrivent le processus. La mémoire dédiée du GPU n’a pas été mesurée. [Compteurs mémoire natifs](memoire-rt-detr-lpac.json)

### Artefacts et reproduction

L’export communautaire `onnx-community/rtdetr_r50vd` désigne `PekingU/rtdetr_r50vd` comme modèle de base. La révision évaluée est `b5266597ef253407995497df94da34f244bbec05`. Le fichier `onnx/model.onnx` de 175 421 119 octets correspond au SHA-256 Git LFS `b1a6aa26c56b7838b02c2b5fa66d312deee1295095ea5e85f5679a6f41eee855`. La fiche du modèle source déclare Apache-2.0. La fiche de cet export n’indique pas de licence distincte. La parité numérique porte sur ces vingt vues. La distribution de l’export exige encore une vérification des mentions et des droits applicables. [Fiche de l’export](https://huggingface.co/onnx-community/rtdetr_r50vd/blob/b5266597ef253407995497df94da34f244bbec05/README.md)

Le test utilise CPython 3.12 AMD64, NumPy 2.5.5, Pillow 13.0.0 et la wheel PyPI `onnxruntime_directml-1.24.4-cp312-cp312-win_amd64.whl`, vérifiée au SHA-256 `f2ecb68b7b7b259d2ef3112ae760149f9b5a1e7c0fbb73d539da6250a648a614`. Il vérifie également les empreintes des fichiers de configuration du modèle source et des sept copies avant inférence. Les imports utilisent les bibliothèques déployées dans le runtime dédié. [Version ONNX Runtime DirectML](https://pypi.org/project/onnxruntime-directml/1.24.4/) · [Point d’entrée évalué](evaluation_native.py)

1. Dans une destination temporaire dédiée, placer le binaire Rust de qualification contenant le test ignoré `worker::windows::tests::confined_model_evaluation`. Sous son répertoire frère `worker-runtime`, déployer le runtime CPython de la recette LPAC et les paquets dans `eval-packages`, avec leurs DLL.
2. Placer l’export sous `model.onnx`, les configurations de la révision PekingU sous leurs noms d’origine, les sept copies sous `samples` et les deux JSON WSL2 sous leurs noms du dépôt. Copier `evaluation_native.py` sous `evaluation.py` et le script de référence `evaluation.py` sous `reference.py`. Écrire `CPUExecutionProvider` ou `DmlExecutionProvider` dans `provider.txt`. Préparer exclusivement des fichiers propres à la qualification dans cette destination.
3. Attribuer au runtime les droits de lecture et d’exécution prévus par la recette LPAC puis lancer le binaire de test avec `--ignored --exact worker::windows::tests::confined_model_evaluation --nocapture`. Le lanceur vérifie le jeton et le SID AppContainer avant de reprendre le processus suspendu. Le processus enfant lit les copies et renvoie le JSON sur stdout. Aucun droit réseau ni accès à une photothèque utilisateur n’a été ajouté.

Cette preuve porte sur le processus natif de qualification et son confinement. L’intégration du modèle dans le protocole de production, la représentativité du corpus et la décision d’adoption restent ouvertes.

### OBJ-001-A · Provenance de l’export avant redistribution

Le 17 décembre 2026, A0 a comparé les pointeurs Git LFS aux révisions publiées. Au dépôt initial des poids ONNX le 28 juin 2024 à 14 h 00 UTC, la dernière révision publique du modèle source était `fabc1056`. Le champ `base_model` ajouté le 8 octobre désigne le dépôt PekingU sans préciser de révision. [Historique source](https://huggingface.co/api/models/PekingU/rtdetr_r50vd/commits/df939e661d8c52e80608d1ec566561aabd25a4e7) · [Historique ONNX](https://huggingface.co/api/models/onnx-community/rtdetr_r50vd/commits/b5266597ef253407995497df94da34f244bbec05)

| Fichier | Pointeur au 28 juin | Pointeur qualifié | SHA-256 commun aux deux pointeurs | Octets |
|---|---|---|---|---:|
| model.safetensors | [fabc1056](https://huggingface.co/PekingU/rtdetr_r50vd/raw/fabc1056d7669580539a5b76e6b11705e14ff96b/model.safetensors) | [df939e66](https://huggingface.co/PekingU/rtdetr_r50vd/raw/df939e661d8c52e80608d1ec566561aabd25a4e7/model.safetensors) | `5263d5521eff3e356f6cd8a371fd5dfb891725beda5f713674f79669115cdc64` | 172 175 856 |
| onnx/model.onnx | [762f7d7b](https://huggingface.co/onnx-community/rtdetr_r50vd/raw/762f7d7b12c4501de98efa0edb15df29ecc1ac52/onnx/model.onnx) | [b5266597](https://huggingface.co/onnx-community/rtdetr_r50vd/raw/b5266597ef253407995497df94da34f244bbec05/onnx/model.onnx) | `b1a6aa26c56b7838b02c2b5fa66d312deee1295095ea5e85f5679a6f41eee855` | 175 421 119 |

Pour reproduire le contrôle, lire chaque URL des pointeurs avec `curl.exe --fail --silent --show-error URL` et comparer les champs `oid` et `size` par ligne. Ces identités établissent la continuité de chaque fichier. La commande de conversion et l’identité des entrées effectivement utilisées restent inconnues.

La fiche PekingU déclare Apache-2.0. À la révision qualifiée, le dépôt ONNX indique le modèle de base, omet le champ `license` et son inventaire ne contient ni LICENSE ni NOTICE. A0 maintient l’export communautaire en qualification interne. Pour lever cette réserve, documenter les droits et mentions applicables à cet export, ou produire une conversion traçable des poids déclarés Apache-2.0 et qualifier ce nouvel artefact. La mesure sur un corpus indépendant reste requise dans les deux cas. [Inventaire source](https://huggingface.co/api/models/PekingU/rtdetr_r50vd/revision/df939e661d8c52e80608d1ec566561aabd25a4e7) · [Inventaire ONNX](https://huggingface.co/api/models/onnx-community/rtdetr_r50vd/revision/b5266597ef253407995497df94da34f244bbec05)

## OBJ-001-B · Scènes indépendantes sous Windows LPAC, CPU

RT-DETR a retrouvé les sept personnes annotées sur trois photos et les sept instances correspondantes sur leurs variantes masquées. Sur les cinq catégories du témoin historique, il a ajouté une région personne sur le bord droit de `zidane.jpg`. Le masque conserve cette région supplémentaire et en ajoute une autre sur la personne de droite. Les deux témoins négatifs donnent zéro région toutes classes confondues. Les seuils de confiance (> 0,50) et d’IoU (≥ 0,50) et l’appariement sont ceux de la recette historique. [Boîtes annotées et masques](evaluation_independent.py) · [Sorties CPU par vue](resultats-rt-detr-independants-cpu.json)

| Vues | Vrais positifs | Faux positifs | Omissions | Régions hors des cinq classes |
|---|---:|---:|---:|---:|
| Trois scènes positives distinctes | 7 | 1 | 0 | 4 |
| Trois variantes avec masque | 7 | 2 | 0 | 4 |
| Deux scènes négatives distinctes | 0 | 0 | 0 | 0 |

Les cinq copies proviennent des exemples installés d’Ultralytics (`assets/bus.jpg`, `assets/zidane.jpg`), Matplotlib (`mpl-data/sample_data/grace_hopper.jpg`), scikit-learn (`datasets/images/flower.jpg`) et scikit-image (`data/brick.png`). Leurs empreintes et les rectangles établis par inspection avant l’inférence figurent dans la sonde. Les masques gris sont appliqués en mémoire. Seule la catégorie personne est représentée parmi les cinq catégories annotées. Les régions bus et cravate restent visibles dans les sorties brutes.

Pour reproduire, préparer une **nouvelle copie** du runtime de la recette Windows ci-dessus et sélectionner `CPUExecutionProvider` dans `provider.txt`. Rejouer d’abord le témoin historique avec `evaluation_native.py` comme `evaluation.py` (20 vues, 32 régions appariées, zéro écart de dénombrement). Dans cette même copie dédiée, placer ensuite les cinq exemples sous `worker-runtime/independent-samples/`, garder `evaluation_native.py` sous son nom et installer `evaluation_independent.py` comme `evaluation.py`. Relancer `qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture`. Le graphe, les configurations et les images sont vérifiés par SHA-256. Le processus enfant dispose de la lecture et de l’exécution sur le runtime. Les noms, SHA-256, dates de modification, attributs et ACL des cinq copies ont été comparés avant et après.

Sur cet hôte, ONNX Runtime 1.24.4 déclare uniquement le CPU, avec quatre threads intra-op. Après une chauffe, huit appels unitaires sur images déjà décodées donnent 1,30 image/s et une médiane de 775 ms. Le parent a interrogé les compteurs Windows du seul processus exécutant le `python.exe` de la copie dédiée, avec une pause de 50 ms entre relevés. Les 161 observations donnent un pic résident de 415 715 328 octets et un pic paginé de 904 101 888 octets. La précision sur l’ensemble des huit vues est de 14/17 (82,4 %) et le rappel de 14/14. Les variantes partagent les mêmes instances que les vues non masquées. Le test porte sur l’indépendance vis-à-vis des vingt vues de qualification précédentes. Le worker standard interrogé par `hello` annonce une liste de modèles vide. L’adoption reste ouverte.

## OBJ-001-C · Comparaison DirectML et CPU sur les huit vues indépendantes

Dans une copie neuve du runtime OBJ-001-B, sélectionner `DmlExecutionProvider` dans `provider.txt` et relancer `qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture`. Le modèle, les configurations et les cinq copies ont passé les contrôles SHA-256. Les noms, empreintes, dates de modification, attributs et ACL des copies sont identiques avant et après le passage. [Résultats DirectML par vue](resultats-rt-detr-independants-dml.json)

Les 25 régions toutes classes confondues retrouvent leur correspondante CPU de même classe sur la même vue. L’IoU minimale vaut 0,9999962 et l’écart absolu maximal de score est inférieur à 0,00000167. Dans les cinq classes évaluées, les décomptes par vue sont identiques avec 14 vrais positifs, 3 faux positifs et 0 omission au total. Les deux témoins négatifs restent vides.

| Mesure | CPU (OBJ-001-B) | DirectML |
|---|---:|---:|
| Chargement de la session | 0,67 s | 1,24 s |
| Médiane par vue après chauffe | 775,42 ms | 44,23 ms |
| Débit sur les huit vues | 1,30 image/s | 18,04 images/s |
| Pic résident observé du processus | 415 715 328 octets | 486 215 680 octets |
| Pic paginé observé du processus | 904 101 888 octets | 1 518 772 224 octets |

Les 157 relevés DirectML ciblent le chemin exact de l’interpréteur de la copie dédiée avec une attente de 50 ms entre interrogations. Une seule passe par fournisseur sur cet hôte, images déjà décodées et un appel par vue après chauffe. ONNX Runtime 1.24.4 déclare DirectML puis CPU. La répartition des opérateurs et la mémoire dédiée du GPU restent inconnues. Le raccordement au worker de production reste à qualifier avant adoption.

## OBJ-001-D · Négociation et inférence par le transport Rust/Python

Le client Rust de production a négocié `rt-detr-r50vd` et la révision du graphe sous LPAC avec DirectML en première position. Une seule requête `infer` a transporté huit références de vues isolées et un témoin inconnu. Le serveur `core.stdio.serve` a découpé le lot en appels unitaires. Les 25 régions reçues par Rust ont les mêmes classes, scores et coordonnées que la passe DirectML directe, vue par vue. Le témoin a reçu `INVALID_REQUEST` et les deux vues négatives ont rendu une liste vide. [Réponse du client Rust](resultats-rt-detr-transport-dml.json)

Pour reproduire dans une copie neuve de la recette OBJ-001-C avec `DmlExecutionProvider` :

1. Compiler le binaire avec `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib --no-run` et le copier sous `qualify.exe` à côté du répertoire `worker-runtime`.
2. Dans ce runtime seul, placer `worker/core` et `contracts/v1/error-codes.json` aux mêmes chemins relatifs que dans le dépôt. Copier à sa racine `transport_probe.py`, `evaluation_native.py` et `evaluation_independent.py`. Garder `reference.py`, les configurations, le graphe et les cinq copies de la recette précédente. Accorder au LPAC la lecture et l’exécution sur ce runtime. Relever noms, SHA-256, dates de modification, attributs et ACL des copies.
3. Exécuter `qualify.exe --ignored --exact worker::windows::tests::confined_detector_batch --nocapture`. Le JSON qui suit le préfixe `OBJ-001-D ` est la réponse décodée par Rust. Pour vérifier une nouvelle exécution, placer ce JSON dans une copie de travail sous le nom de l’archive liée ci-dessus et lancer `python -X utf8 -B -m unittest discover -s worker/objects -v`. Recontrôler l’intégrité des cinq copies.

La sonde utilise le serveur et le transport du worker standard. Son adaptateur de recette résout les jetons dans un dictionnaire fermé des huit vues en mémoire. Le démarrage ordinaire reste sans modèle déclaré. Le provisionnement du backend et la résolution de dérivés préparés par Rust restent à qualifier avant adoption.

## OBJ-001-E · Localisation du bus sous occultation

La grille indépendante B–D comptait les personnes et excluait le bus du calcul. A0 a annoté sa boîte visible sur la copie vérifiée de 810 × 1080 pixels avant de dépouiller les sorties de cette classe. Le nouveau calcul porte uniquement sur le bus. Le seuil de confiance reste strictement supérieur à 0,50 et l’appariement exige une IoU d’au moins 0,50. [Cas et transformations en mémoire](evaluation_bus.py) · [Sorties CPU et DirectML](resultats-rt-detr-bus.json)

| Vues | Vrais positifs | Faux positifs | Omissions |
|---|---:|---:|---:|
| Huit vues d’OBJ-001-D, dont deux avec le même bus | 2 | 0 | 0 |
| Bande opaque de 300 pixels sur le centre du bus | 0 | 2 | 1 |
| Scène réduite au cinquième sur fond uni | 1 | 0 | 0 |
| Même fond uni seul | 0 | 0 | 0 |

Les deux fournisseurs donnent 60 % de précision (3/5) et 75 % de rappel (3/4). Sous le masque central, les deux régions suivent les fragments visibles à gauche et à droite. Les sept vues sans bus ne produisent aucune région de cette classe. Les quatre vues positives partagent un seul véhicule. La mesure décrit sa sensibilité aux transformations et ne permet pas d’estimer la précision sur d’autres véhicules.

Pour reproduire, dupliquer le runtime isolé d’OBJ-001-D, conserver les cinq copies vérifiées et relever leur intégrité. Placer `evaluation.py` sous `worker-runtime/reference.py` et `evaluation_bus.py` sous `worker-runtime/evaluation.py`. Écrire successivement `CPUExecutionProvider` et `DmlExecutionProvider` dans `provider.txt`. Pour chaque fournisseur, lancer `qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture`. Le JSON par fournisseur constitue l’archive. Avec DirectML, relancer `qualify.exe --ignored --exact worker::windows::tests::confined_detector_batch --nocapture` et comparer son JSON à l’archive D. Les 25 régions et le refus individuel sont reproduits. Contrôler de nouveau les noms, SHA-256, dates de modification, attributs et ACL, puis lancer `python -X utf8 -B -m unittest discover -s worker/objects -v` depuis la racine.

## OBJ-001-F · Moto en stéréo sous occultation

Les deux vues de la paire stéréo de scikit-image 0.25.2 montrent la même moto dans un garage. Une troisième vue masque les colonnes 250 à 494 de la vue gauche. La référence conserve la boîte de la moto entière. La texture d’herbe sert de témoin sans véhicule. Les rectangles ont été annotés sur les copies avant inférence. La configuration vérifiée nomme la classe 3 `motorbike`. [Annotations et empreintes](evaluation_motorcycle.py) · [Sorties par vue et mesures du processus](resultats-rt-detr-moto.json)

| Fournisseur demandé | VP / FP / omissions | Débit sur quatre vues | Pic résident observé | Pic paginé observé |
|---|---:|---:|---:|---:|
| CPU | 2 / 2 / 1 | 1,25 image/s | 395 976 704 octets | 892 383 232 octets |
| DirectML | 2 / 2 / 1 | 11,55 images/s | 475 766 784 octets | 1 488 486 400 octets |

Chaque vue stéréo intacte donne une boîte appariée. Le masque scinde la détection en deux fragments, tous deux sous le seuil d’IoU de 0,50 avec la moto entière. L’herbe ne produit aucune région. Sur ces quatre vues, la précision vaut 2/4 et le rappel 2/3 pour la classe 3. Les débits portent sur une passe après chauffe, images décodées. Les pics concernent le processus Windows, avec 116 observations CPU et 110 DirectML. La répartition des opérateurs et la mémoire dédiée du GPU restent inconnues.

Pour reproduire dans une copie neuve de la recette LPAC d’OBJ-001-E, placer les trois copies de scikit-image dans `worker-runtime/motorcycle-samples`, puis copier `evaluation_native.py` sous son nom et `evaluation_motorcycle.py` sous `evaluation.py` à la racine du runtime. Conserver `reference.py`, les configurations et le graphe contrôlés par empreinte. Accorder la lecture et l’exécution au LPAC sur la copie du runtime. Écrire successivement `CPUExecutionProvider` et `DmlExecutionProvider` dans son `provider.txt`. À chaque passage, lancer `worker/objects/measure-motorcycle.ps1 -QualificationRoot <copie>`. Le script compare noms, empreintes, dates de modification, attributs et ACL des trois copies avant et après le test Rust. [Script de mesure](measure-motorcycle.ps1)

## OBJ-001-G · Aperçu préparé par Rust et worker standard sous LPAC

Le client Rust a lancé le point d’entrée habituel du worker avec `--stdio --qualify-rt-detr <UUID>`. Il a obtenu la révision `b5266597ef253407995497df94da34f244bbec05` et le fournisseur principal DirectML. Le moteur a relu une copie vérifiée de `bus.jpg`, contrôlé sa révision par BLAKE3 et produit un aperçu JPEG orienté avec `render_original`. Il a créé le dérivé sous un nom neuf dans une destination distincte validée par `RootRegistry`. Le worker a chargé uniquement cet aperçu au démarrage. Il résout le jeton en mémoire lors de l’inférence.

Dans le même lot, un jeton inconnu a reçu `INVALID_REQUEST` et le jeton préparé a renvoyé un bus et quatre personnes. Les cinq régions s’apparient aux régions DirectML de la copie initiale, avec une IoU minimale de 0,99839 et un écart maximal de score de 0,00168 (bornes arrondies). La recompression de l’aperçu explique que les octets d’entrée diffèrent. Les noms, SHA-256, dates de modification, attributs et ACL de la copie source ont passé le contrôle avant et après exécution. [Réponse de Rust](resultats-rt-detr-apercu-dml.json)

Pour reproduire dans une nouvelle racine de qualification locale :

1. Compiler avec `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib --no-run` et copier l’exécutable de test sous `qualify.exe`. Préparer à côté un `worker-runtime` avec CPython, les DLL, `eval-packages`, le graphe FP32 et les deux configurations d’OBJ-001-F. Placer la copie vérifiée de `bus.jpg` dans le dossier frère `source`, extérieur au runtime.
2. Installer `worker/core` et `contracts/v1/error-codes.json` aux mêmes chemins relatifs dans le runtime. Y placer `worker/objects/stdio_detector.py` et `worker/objects/evaluation_native.py` sous `worker/objects`, puis `worker/objects/evaluation.py` à la racine du runtime sous `reference.py`. Écrire `DmlExecutionProvider` dans `provider.txt`. Accorder au LPAC RX sur ce seul runtime comme dans la recette D.
3. Exécuter `worker/objects/qualify-prepared.ps1 -QualificationRoot <copie>`. Le test crée un UUID neuf à chaque passe. Pour vérifier le JSON émis, le placer sous le nom de l’archive liée ci-dessus dans une copie de travail et lancer `python -X utf8 -B -m unittest discover -s worker/objects -v`.

Le chargement est explicite et limité à un aperçu par processus. Le lancement ordinaire de Tauri conserve sa négociation sans modèle. La décision d’adoption locale reste ouverte.

## OBJ-001-H · Deux révisions dans un lot, avec orientation EXIF

Sur une copie du bus stockée en paysage avec orientation EXIF 6, Rust a produit un aperçu en portrait. Un JPEG gris uni de mêmes dimensions affichées sert de témoin. Le worker a chargé les deux UUID au démarrage. Rust a soumis le témoin puis le bus dans un seul `infer_photo_batch`, dans l’ordre inverse du chargement. Chaque résultat porte la révision source attendue, identifiée côté Rust par l’empreinte BLAKE3 du contenu. DirectML a renvoyé zéro région pour le témoin et cinq pour le bus. Les cinq régions s’apparient par classe à l’aperçu G, avec une IoU minimale de 0,995697 et un écart maximal de score de 0,000624. [Réponse de Rust](resultats-rt-detr-lot-oriente-dml.json)

Reprendre dans une racine neuve la recette G avec le binaire et les modules Python de H. Préparer les deux fixtures dans un répertoire neuf et isolé qui servira de source au test. Avec Pillow 11.1.0, partir de la copie de `bus.jpg` vérifiée en G, appliquer `transpose(Image.Transpose.ROTATE_90)`, puis encoder dans un nouveau `oriented.jpg` avec `quality=98, subsampling=0` et un `Image.Exif()` neuf où la clé 274 vaut 6. Créer `blank.jpg` avec `Image.new("RGB", (810, 1080), (128, 128, 128))` et les mêmes paramètres JPEG, sans EXIF. Seul le runtime reçoit les droits de lecture/exécution LPAC.

Exécuter `worker/objects/qualify-prepared.ps1 -OrientedBatch -QualificationRoot <copie>`. Le script vérifie les SHA-256 attendus avant le lancement et compare noms, empreintes, dates de modification, attributs et ACL des fixtures après le test, y compris en cas d’échec. La recette couvre l’association en mémoire avant publication au catalogue. Le démarrage ordinaire reste sans modèle déclaré.

## OBJ-001-I · Publication après changement de contenu

Reprendre les deux copies et le runtime DirectML de H dans une racine isolée neuve, avec le binaire de test compilé depuis I. Exécuter `worker/objects/qualify-prepared.ps1 -StalePublication -QualificationRoot <copie>` depuis la racine du dépôt. Le script contrôle les empreintes des copies à l’entrée et compare leur état à la sortie.

Le test indexe les deux copies, vérifie le BLAKE3 de chacune lors de la préparation des aperçus et ouvre le worker confiné. Avant la requête d’inférence, il fait passer la fiche du bus de la révision 1 au contenu gris de la révision 2 dans le catalogue. Le worker traite successivement les deux aperçus. Pour les cinq régions du bus, `PublishAnalysis` renvoie `QueryReturnedNoRows`. La réponse vide du témoin est acceptée. À la réouverture du profil, le catalogue contient une seule analyse et la fiche restitue exactement la réponse du témoin. La simulation porte sur la révision en base et préserve les deux fichiers. Le déclenchement automatique depuis Tauri reste à qualifier.

## OBJ-001-J · Avion en vol sous occultation

Une copie de 512 × 512 pixels montre un seul avion en vol devant une montagne. Avant inférence, la boîte de l’avion entier a été fixée à (26, 128, 484, 293) en pixels, bords droit et inférieur exclus. La seconde vue garde cette référence et masque en mémoire les colonnes 194 à 323 incluses. L’herbe d’OBJ-001-F sert de témoin sans avion. L’évaluation compte les prédictions de la classe 4 `aeroplane` avec un score strictement supérieur à 0,50. L’appariement exige une IoU d’au moins 0,50. [Copie amont à la révision évaluée](https://raw.githubusercontent.com/opencv/opencv_extra/10e19c33c276d7a5f551120ff3e27e158eb22bea/testdata/cv/shared/airplane.png) · [Annotations et SHA-256](evaluation_airplane.py)

Dupliquer la recette isolée F dans une racine neuve. Placer les copies `airplane.png` et `grass.png` dans `worker-runtime/airplane-samples`, puis installer `evaluation_airplane.py` sous `worker-runtime/evaluation.py`. Conserver le graphe FP32, les configurations et le prétraitement de F. Accorder au LPAC la lecture et l’exécution sur la seule copie du runtime. Écrire successivement `CPUExecutionProvider` et `DmlExecutionProvider` dans `worker-runtime/provider.txt`. À chaque passage, exécuter `worker/objects/measure-motorcycle.ps1 -QualificationRoot <copie> -SampleDirectory airplane-samples`. Les empreintes des fixtures sont vérifiées avant inférence. Le script compare également les noms, contenus, dates de modification, attributs et ACL des deux copies entre l’entrée et la sortie.

| Fournisseur principal | VP / FP / omissions | Débit sur trois vues | Pic résident observé | Pic paginé observé |
|---|---:|---:|---:|---:|
| CPU | 1 / 2 / 1 | 1,25 image/s | 396 832 768 octets | 889 397 248 octets |
| DirectML | 1 / 2 / 1 | 9,17 images/s | 470 138 880 octets | 1 501 073 408 octets |

Chaque fournisseur retrouve l’avion intact. Sous le masque, les deux boîtes suivent les fragments visibles et manquent le seuil d’IoU avec l’avion entier. Une région de classe personne sur chacune des deux vues positives reste hors périmètre. L’herbe ne produit aucune région. Pour la classe avion, la précision vaut 1/3 et le rappel 1/2. Les deux vues positives représentent le même avion. Le débit couvre une passe après chauffe sur les images décodées. Les pics concernent le processus Windows, avec 140 observations CPU et 103 DirectML. La mémoire dédiée du GPU et le déclenchement dans Tauri restent à mesurer. [Sorties par vue et compteurs Windows](resultats-rt-detr-avion.json)

## OBJ-001-K · Deux aperçus orientés de l’avion transmis au worker

Le moteur Rust a validé chaque révision source par BLAKE3, appliqué l’orientation EXIF et écrit les aperçus JPEG dans le runtime isolé. Le point d’entrée habituel du worker, démarré avec l’option de qualification RT-DETR, a traité les deux jetons sous Windows LPAC avec DirectML. La comparaison porte sur toutes les prédictions de J, y compris les deux régions de classe personne hors annotation. [Sortie du lot](resultats-rt-detr-avion-apercus-dml.json)

| Vue | Régions appariées à J | IoU minimale | Écart maximal de score |
|---|---:|---:|---:|
| Avion intact | 2 sur 2 | 0,965979 | 0,006160 |
| Avion occulté | 3 sur 3 | 0,957931 | 0,031621 |

L’avion intact compte un vrai positif. Sous le masque, les deux fragments restent des faux positifs face à la boîte de l’avion entier, qui compte une omission. Les aperçus conservent donc le résultat de J sur ces deux vues après réorientation et recompression.

Pour reproduire, préparer une nouvelle racine avec le runtime DirectML de H et le binaire de test compilé depuis K. Vérifier le SHA-256 de la copie PNG de J avec la valeur dans `evaluation_airplane.py`. Avec Pillow 11.1.0, convertir cette copie en RGB et créer en mémoire la variante avec le masque de J. Sur les deux vues, appliquer `transpose(Image.Transpose.ROTATE_90)`, puis encoder chaque image dans un nouveau fichier JPEG avec `quality=98, subsampling=0` et un `Image.Exif()` neuf où la clé 274 vaut 6. Placer les deux fixtures obtenues dans le dossier isolé `source` sous les noms `airplane.jpg` et `masked-airplane.jpg`. Exécuter `worker/objects/qualify-prepared.ps1 -AirplaneBatch -QualificationRoot <copie>`. Le script vérifie les empreintes attendues et compare noms, empreintes, dates de modification, attributs et ACL avant et après le test. La prise en charge automatique dans Tauri reste ouverte.

## OBJ-001-L · Deux avions en formation

Les deux F/A-18 occupent des positions distinctes sur la photographie NASA ED07-0294-03. Les deux boîtes des avions entiers ont été relevées avant inférence sur une copie de 1280 × 1024 pixels. La deuxième vue ajoute un masque vertical sur le seul avion inférieur. La troisième isole le ciel au-dessus de la formation. Les coordonnées du masque, du témoin et des boîtes sont fixées dans la recette. [Copie NASA utilisée](https://images-assets.nasa.gov/image/ED07-0294-03/ED07-0294-03~medium.jpg) · [Annotations et SHA-256](evaluation_formation.py)

| Fournisseur principal LPAC | VP / FP / omissions | Débit sur trois vues après chauffe | Pic résident du processus | Pic paginé du processus |
|---|---:|---:|---:|---:|
| CPU | 3 / 2 / 1 | 1,20 image/s | 396 324 864 octets | 899 039 232 octets |
| DirectML | 3 / 2 / 1 | 11,02 images/s | 473 772 032 octets | 1 510 793 216 octets |

Chaque fournisseur retrouve les deux avions intacts. Dans la vue masquée, il retrouve l’avion supérieur et renvoie deux régions pour les fragments de l’avion inférieur. Aucune des deux ne couvre suffisamment l’avion entier au seuil d’IoU de 0,50. Le ciel seul ne produit aucune région. La précision sur ces trois vues vaut 3/5 et le rappel 3/4 au seuil de score strict de 0,50. Les deux vues positives représentent les mêmes avions. Les pics concernent le processus Windows pendant le test, avec 135 observations CPU et 104 DirectML. [Mesures et prédictions par vue](resultats-rt-detr-formation.json)

Pour reproduire, dupliquer la racine isolée de J. Placer la copie NASA sous `worker-runtime/formation-samples/formation.jpg` et installer `evaluation_formation.py` sous `worker-runtime/evaluation.py`. Accorder RX au LPAC sur la copie du runtime. Écrire successivement `CPUExecutionProvider` puis `DmlExecutionProvider` dans `worker-runtime/provider.txt`. À chaque passage, exécuter `worker/objects/measure-motorcycle.ps1 -QualificationRoot <copie> -SampleDirectory formation-samples`. Le script compare le nom, le SHA-256, la date de modification, les attributs et l’ACL de la copie avant et après inférence.

## OBJ-001-M · Formation après préparation des aperçus par Rust

Sur la copie NASA vérifiée par `formation_cases`, produire ses trois vues en mémoire avec Pillow 11.1.0. Dans une nouvelle racine de qualification, les encoder sous `source/<nom-de-vue>.jpg` selon la recette K (rotation de 90°, EXIF 6, qualité 98, sous-échantillonnage 0). Copier le runtime DirectML isolé de K avec ses droits RX pour LPAC et placer le binaire de test de la bibliothèque Rust de M sous le nom `qualify.exe`. Exécuter sur l’hôte `worker/objects/qualify-prepared.ps1 -FormationBatch -QualificationRoot <copie>`. Le test utilise deux lancements du worker standard en mode de qualification, pour les deux vues positives puis pour le témoin. Le script contrôle les empreintes des trois entrées et leur intégrité avant et après le test.

| Vue | Régions appariées à L | IoU minimale | Écart maximal de score | VP / FP / omissions |
|---|---:|---:|---:|---:|
| Formation | 2/2 | 0,995376 | 0,000634 | 2 / 0 / 0 |
| Avion inférieur occulté | 3/3 | 0,993914 | 0,008623 | 1 / 2 / 1 |
| Ciel seul | 0/0 | — | — | 0 / 0 / 0 |

L’aperçu conserve la fragmentation observée sur l’avion occulté. Le déclenchement automatique depuis Tauri reste à vérifier. [Sorties DirectML par lot et empreintes des révisions et aperçus](resultats-rt-detr-formation-apercus-dml.json)

## OBJ-003-D · Publication des zones de la formation

Reprendre une copie isolée du runtime DirectML de M. Dans `source`, copier uniquement `formation.jpg` et `empty-sky.jpg` de M. Placer l’exécutable des tests de la bibliothèque Tauri sous `qualify.exe` et mettre à jour `worker-runtime/worker/core`. Dans `worker-runtime/worker/objects`, copier `evaluation_native.py`, `stdio_detector.py`, `regions.py` et `labels_fr.py`. Placer `detections.py` à la racine du runtime avec `reference.py`. Conserver les droits RX du LPAC sur la copie du runtime. Exécuter sur l’hôte Windows `worker/objects/qualify-prepared.ps1 -PublishedRegions -QualificationRoot <copie>`.

Le lanceur Rust ouvre une session RT-DETR avec les deux UUID d’aperçus orientés. L’adaptateur vérifie les empreintes des artefacts et compare les 80 classes de `config.json` au vocabulaire français. Le worker calcule les zones normalisées. Rust valide chaque zone et ajoute la révision du modèle et l’identifiant du contenu issu du catalogue.

| Vue | Classe et score | x | y | Largeur | Hauteur |
|---|---|---:|---:|---:|---:|
| Formation | 4 · avion · 0,955754 | 0,219255 | 0,263533 | 0,490718 | 0,229862 |
| Formation | 4 · avion · 0,955377 | 0,231182 | 0,617120 | 0,453424 | 0,190631 |
| Ciel seul | Aucune région | — | — | — | — |

Le catalogue relit les deux zones publiées pour la révision 1. Le changement de contenu est simulé dans le catalogue. La fiche de la révision 2 perd les anciennes zones et une nouvelle réponse pour la révision 1 est refusée par CAT-007. Après réouverture, la fiche courante porte l’analyse `[]` du ciel seul. Les deux analyses liées à leurs contenus respectifs restent stockées. Le manifeste des deux copies concorde pour les noms, tailles, SHA-256, dates de modification, attributs et ACL. Le déclenchement depuis la fiche Tauri, le placement des aperçus dans le profil et leur nettoyage restent à raccorder.
