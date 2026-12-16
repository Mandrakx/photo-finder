# OBJ-001 · Évaluation locale de RT-DETR

Le 16 décembre 2026, RT-DETR R50-vd a retrouvé les huit instances annotées sur les huit vues de qualification. Son débit a atteint 40,92 images/s par lots de quatre sur une RTX 3090. Ce résultat porte sur cinq catégories COCO et sept images sources distinctes. L’adoption pour la distribution Windows reste en attente d’une recette du runtime natif et d’un échantillon plus représentatif. [Résultats détaillés](resultats-rt-detr.json)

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
