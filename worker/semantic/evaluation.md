# SRC-001 — Évaluation de SigLIP 2 pour les requêtes françaises

**Décision du 16 décembre 2026. Conserver SigLIP 2 Base patch16-224 comme candidat sémantique et différer son adoption dans le worker Windows.** Sur RTX 3090, le modèle place une vue pertinente au premier rang pour les 20 requêtes, contre 10 pour la recherche lexicale. Il retrouve la plage au coucher du soleil en l’absence de tags. La qualification native menée par A0 s’arrête pendant l’import de PyTorch sous LPAC, dans `_overlapped` avec le refus Winsock 10013. Aucune inférence SigLIP 2 de production sous Windows n’a donc été qualifiée. Le statut de l’ADR et le registre des modèles relèvent d’A0. [ADR-0007](../../docs/adr/0007-semantic-search.md) · [REQ-SRC-002](../../docs/requirements/03-search/semantic-search.md)

## Corpus et méthode

Sept copies des témoins scikit-image représentent une astronaute, un photographe avec son appareil, un chat, une tasse de café, un cheval de profil, des pièces de monnaie et une fusée sur son pas de tir. Trois scènes dessinées en mémoire ajoutent une plage au soleil couchant, une plage en plein jour et une montagne au soleil couchant. Les deux dernières permettent de contrôler séparément la composition de la scène et l’heure représentée. Chaque famille fournit la vue de base, un miroir horizontal et un recadrage central qui retire un douzième de chaque côté. Le corpus comprend ainsi **30 vues de 10 scènes**. Les sept fichiers copiés sont identifiés par SHA-256 dans les résultats. Les poids et les copies ont été montés en lecture seule. Aucune photographie de photothèque n’a été ouverte. [Témoins scikit-image](https://scikit-image.org/docs/stable/api/skimage.data.html) · [Empreintes et classements](results.json)

Les tags français, les deux phrases par scène et les trois vues jugées pertinentes pour chacune ont été fixés dans le script avant l’inférence. Une phrase emploie le vocabulaire usuel du tag, l’autre reformule le même besoin. Par exemple, « des pièces de monnaie » devient « des disques métalliques qui servent à payer ». L’annotation correspond au sujet principal visible. Ce petit jeu de conception n’a pas fait l’objet d’une annotation indépendante. Les transformations d’une même scène sont corrélées. [Corpus et jugements de pertinence](evaluation_corpus.py)

La référence BM25 recherche dans les tags français saisis pour chaque scène, avec normalisation des accents, suppression des mots outils, paramètres k1 = 1,2 et b = 0,75. Elle restitue les scores strictement positifs. Les noms des fichiers et des familles sont exclus. SigLIP 2 reçoit uniquement les pixels ou la phrase française. Le processeur du modèle convertit les entrées RGB en 224 × 224 et normalise chaque canal avec moyenne et écart type de 0,5. Le tokenizer utilise un remplissage à droite jusqu’à 64 jetons. Les deux encodeurs produisent des vecteurs de 768 valeurs, normalisés L2. Le classement porte sur le produit scalaire exhaustif des vecteurs compatibles, avec départage des égalités par identifiant.

## Résultats de recherche

P@1 désigne la proportion des requêtes dont la première vue est pertinente. P@10 divise le nombre de vues pertinentes dans les dix premières places par dix, même si BM25 rend moins de dix résultats. Avec trois vues pertinentes par question, sa valeur maximale ici est de **30 %**. Le rappel@10 divise ce même nombre par trois.

| Requêtes | Méthode | P@1 | P@10 | Rappel@10 |
|---|---|---:|---:|---:|
| 10 formulations directes | SigLIP 2 | 100 % | 30 % | 100 % |
| 10 formulations directes | BM25 | 100 % | 30 % | 100 % |
| 10 reformulations | SigLIP 2 | 100 % | 30 % | 100 % |
| 10 reformulations | BM25 | 0 % | 0 % | 0 % |
| 20 requêtes | SigLIP 2 | 100 % | 30 % | 100 % |
| 20 requêtes | BM25 | 50 % | 15 % | 50 % |

Pour chaque phrase, SigLIP 2 place les trois variantes pertinentes aux rangs 1 à 3. En conservant uniquement les dix vues de base, le premier résultat reste pertinent dans les 20 cas. BM25 retrouve les dix formulations directes et ne retourne aucun document pour les dix reformulations. Celles-ci n’ont aucun terme indexé commun avec les tags disponibles après normalisation. Un vocabulaire enrichi de synonymes modifierait cette comparaison.

| Requête | Premier résultat SigLIP 2 | Cosinus | Premier résultat non pertinent | Cosinus |
|---|---|---:|---|---:|
| plage au coucher du soleil | plage au crépuscule, miroir | 0,114850 | plage de jour, miroir | 0,109614 |
| le disque orangé descend sur le rivage | plage au crépuscule, recadrage | 0,083663 | plage de jour, base | 0,074295 |
| une fusée sur son pas de tir | fusée, recadrage | 0,098177 | photographe, miroir | 0,084972 |
| un félin aux yeux clairs vu de près | chat, recadrage | 0,119326 | photographe, miroir | 0,027029 |

Dans le test sans légende ni tag sur les trois vues de la plage au crépuscule, BM25 renvoie les trois vues de la montagne au coucher du soleil puis les trois de la plage de jour. SigLIP 2 conserve les trois vues attendues en tête. L’écart entre les meilleurs résultats des deux plages est de seulement 0,005236 pour la formulation directe. Ces scores justifient un ordre de consultation. Ils ne permettent pas d’établir un seuil de certitude ni d’évaluer les requêtes sans aucune image pertinente. [Vingt classements et scores](results.json)

## Coût mesuré

Exécution isolée hors ligne dans WSL Ubuntu avec NVIDIA GeForce RTX 3090, 24 Gio, pilote Windows 621.01, Python 3.12.3, PyTorch 2.8.0+cu128, CUDA 12.8, Transformers 4.57.0 et Pillow 11.3.0. Calcul en FP32, TF32 désactivé. L’initialisation du processeur, du modèle et son chargement sur le GPU ont pris **10,90 s** une fois les empreintes vérifiées.

| Opération à chaud | Mesures | Médiane | P95 | Débit |
|---|---:|---:|---:|---:|
| Prétraitement et encodage, lots de 1 | 90 images, 90 appels | 10,45 ms/appel | 15,44 ms/appel | 89,0 images/s |
| Prétraitement et encodage, lots de 4 | 90 images, 24 appels, dernier lot de 2 à chaque passage | 20,35 ms/appel | 23,26 ms/appel | 187,7 images/s |
| Tokenisation, encodage et top 10 parmi 30 vecteurs | 100 appels, 20 phrases répétées 5 fois | 8,07 ms/appel | 17,38 ms/appel | — |

Les images étaient décodées en RAM. Chaque mesure synchronise le GPU. Les temps incluent le prétraitement CPU et le transfert des entrées. La mesure texte comprend aussi le retour des indices sur CPU. Le pic d’allocation PyTorch sur GPU atteint **1,45 Gio** et le pic réservé **1,54 Gio**. Le maximum RSS du processus Linux atteint **2,33 Gio**. Les poids occupent 1 500 800 904 octets. Un vecteur FP32 occupe 3 072 octets, soit 175,8 Mio pour 60 000 vecteurs avant métadonnées et index. La mesure à 30 vues laisse à qualifier le coût de l’index réel, l’affichage du premier résultat et la contention pendant l’indexation. [Objectifs de performance](../../docs/requirements/11-non-functional/performance.md)

## Version, licence et reproduction

La fiche officielle publie `google/siglip2-base-patch16-224` sous **Apache-2.0**. La révision évaluée est `75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2` et le SHA-256 de `model.safetensors` est `612923381c76ec5a9bed335d1c48827e3f2e506ac31b044b63b2031fadee6a0b`. L’annexe conserve également les empreintes des fichiers du tokenizer et du processeur d’images. Toute redistribution devra accompagner les poids des mentions et de la licence applicables. [Fiche du modèle à la révision évaluée](https://huggingface.co/google/siglip2-base-patch16-224/blob/75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2/README.md) · [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0)

Dans l’espace de qualification Linux isolé et sans réseau, monter le modèle dans `siglip2-base-patch16-224/`, les sept copies nommées dans le script dans `samples/` et les scripts `evaluate.py` et `evaluation_corpus.py` côte à côte en lecture seule. Le lanceur de cette recette utilise Bubblewrap, un répertoire temporaire en mémoire et le périphérique GPU fourni par WSL. Depuis ce répertoire de qualification, la commande suivante écrit le rapport JSON sur la sortie standard.

```sh
HF_HUB_OFFLINE=1 TRANSFORMERS_OFFLINE=1 python3 -B evaluate.py
```

La qualification de production demande un backend qui charge ces poids sous le confinement Windows prévu ou un runtime compatible dont on vérifie la concordance des vecteurs et les classements. Une recette sur des scènes photographiques indépendantes, comportant des négatifs difficiles et des requêtes absentes, devra ensuite établir la généralisation des résultats. [Confinement du worker](../../docs/adr/0024-windows-worker-confinement.md)

## Qualification numérique Windows LPAC du 17 décembre 2026

Le test natif `worker::windows::tests::confined_model_evaluation` a exécuté les deux encodeurs sur CPU en FP32, avec les poids d’origine, les trois copies publiques et le tokenizer contrôlés par les empreintes de `results.json`. Le script reproduit le calcul du modèle avec NumPy 2.1.3, Pillow 11.1.0 et tokenizers 0.22.1 sous CPython 3.13.4. Il charge les tenseurs par projection mémoire en lecture seule. La durée totale du test est de 11,09 secondes, vérification des empreintes comprise. [Recette CPU](windows_cpu_probe.py)

| Requête | Premier témoin sur trois | Cosinus CPU LPAC | Référence CUDA, vue de base |
|---|---|---:|---:|
| portrait d’une astronaute | astronaut | 0,110886171 | 0,110886 |
| le visage d’un chat | chelsea | 0,119099349 | 0,119099 |
| une tasse de café | coffee | 0,126658246 | 0,126658 |

Les trois premiers rangs correspondent au témoin attendu. L’écart maximal aux scores CUDA publiés à six décimales est de 0,000000349. Cette qualification couvre les trois vues de base et trois formulations directes. L’intégration du backend de production reste ouverte, ainsi que l’exécution sur tout le corpus et la mesure du débit. Aucun runtime ONNX, GPU Windows ou modèle distribué avec le produit n’a été qualifié dans cet essai.

Depuis la racine du dépôt sous Windows x64, compiler le test avec `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib --no-run --message-format=json`. Dans la sortie Cargo, relever le chemin `executable` de la cible bibliothèque `photo_finder`. Dans une racine de test locale neuve, copier cet exécutable sous `qualify.exe` et préparer son `worker-runtime` adjacent avec CPython, sa bibliothèque standard et les trois paquets aux versions indiquées. Copier dans ce runtime le script sous `evaluation.py`, le manifeste `results.json`, les fichiers `model.safetensors` et `tokenizer.json` de la révision identifiée dans le manifeste, ainsi que `astronaut.png`, `chelsea.png` et `coffee.png` issus des copies publiques du corpus. Accorder au groupe LPAC les seuls droits RX sur ce runtime. Dans la racine de test, lancer la commande suivante.

```powershell
./qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture
```

Le test attend un rapport JSON avec `ok: true`, vérifie les trois premiers rangs et impose un écart inférieur à 0,0001 pour chaque score de référence. Les entrées sont fixes et locales au runtime. Aucun dossier de photothèque ne participe à cet essai.

## SRC-001-B · Concordance CPU sous LPAC sur le corpus complet

Le 17 décembre 2026, le témoin NumPy FP32 a encodé les trente vues et les vingt formulations françaises sous Windows LPAC. Les vingt listes de dix résultats reproduisent exactement les identifiants et l’ordre de la référence CUDA. Sur les 200 cosinus publiés à six décimales, l’écart absolu maximal atteint 0,000000712 (arrondi supérieur). Pour « plage au coucher du soleil », la vue miroir de la plage au crépuscule arrive en tête.

Sur un passage en lot unitaire, la médiane atteint 449,03 ms par vue pour le redimensionnement et l’encodage d’images déjà décodées, et 140,23 ms par requête pour la tokenisation, l’encodage et le classement de trente vecteurs. Le test Rust a duré 21,23 s. La mesure porte sur le témoin CPU à deux threads OpenBLAS et sur dix scènes corrélées par leurs variantes. Le pic mémoire et les performances du backend de distribution restent à mesurer.

Pour reproduire cette recette, reprendre la racine isolée et les versions de SRC-001-A dans une copie neuve. Fournir la bibliothèque standard CPython et le paquet Pillow complets. Dans `worker-runtime`, copier `windows_full_corpus.py` sous le nom `evaluation.py`, puis placer `windows_cpu_probe.py`, `evaluation_corpus.py` et `results.json` à côté. Placer les sept copies publiques dans `worker-runtime/samples/` avec les noms du manifeste. Lancer `./qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture`. Le script contrôle les empreintes des copies, des poids et du tokenizer, puis exige les vingt top 10 dans l’ordre et une erreur inférieure à 0,0001 pour chaque score publié. [Sonde du corpus complet](windows_full_corpus.py)

## SRC-001-C · Mémoire du témoin NumPy sous LPAC

Le 17 décembre 2026, un passage complet du témoin CPU a reproduit les vingt top 10 de la référence sur les trente vues. Le parent Windows a interrogé les compteurs de pic du processus Python du runtime isolé à intervalles d’environ 50 ms, pendant le contrôle des empreintes, le chargement des poids et les deux encodages. Les 321 observations donnent les maxima suivants.

| Compteur du processus | Maximum observé |
|---|---:|
| Mémoire résidente (`PeakWorkingSet64`) | 845 185 024 octets |
| Mémoire paginée (`PeakPagedMemorySize64`) | 488 759 296 octets |

Sur ce passage instrumenté, les durées médianes sont de 451,18 ms par vue et 143,51 ms par requête. Les deux compteurs Windows se recouvrent et se lisent séparément. La mesure concerne le témoin NumPy FP32 sur CPU. La qualification du backend de distribution reste ouverte.

Depuis le dépôt, lancer la commande suivante avec la racine isolée préparée selon SRC-001-B, réservée à cette exécution. Le script compare les empreintes des trois scripts Python et du manifeste avec le dépôt avant de lancer le test Rust. Il exige un classement validé et des compteurs positifs pour rendre les mesures.

```powershell
pwsh -NoProfile -File worker/semantic/measure-windows-memory.ps1 -QualificationRoot <racine-SRC-001-B>
```

## SRC-001-D · Conversion ONNX des deux encodeurs

La conversion locale utilise la configuration et les poids Google de la révision indiquée dans `results.json`. Le script vérifie les deux empreintes et charge strictement tous les paramètres. Les deux graphes opset 17 produisent chacun un vecteur FP32 normalisé de forme (1, 768). Le graphe image reçoit `pixel_values` en FP32 (1, 3, 224, 224), le graphe texte reçoit `input_ids` en INT64 (1, 64). Le prétraitement des images et la tokenisation restent externes aux graphes.

Depuis la racine du dépôt Windows x64, dans un environnement virtuel CPython 3.13 dédié, installer les dépendances ci-dessous. Fournir des copies isolées de la configuration et des poids de la révision épinglée. Le script crée un répertoire neuf sous le dossier de qualification `target` du dépôt et affiche son chemin. Il écrit le manifeste seulement après validation des deux graphes. [Script de conversion](export_onnx.py)

```powershell
python -m pip install torch==2.9.0 transformers==4.56.2 safetensors==0.6.2 onnx==1.19.1 onnxruntime==1.23.0 numpy==2.5.5 pillow==11.1.0
python -B worker/semantic/export_onnx.py <config.json> <model.safetensors>
```

Le 17 décembre 2026, le vérificateur ONNX a accepté les deux graphes. ONNX Runtime CPU a encodé une rampe de pixels et une séquence de 64 identifiants, chacune inversée sur son dernier axe par rapport à l’entrée de traçage. Le contrôle compare chacune des 768 composantes avec PyTorch, avec une tolérance absolue de 0,00001. Le tableau donne les écarts maximaux arrondis par excès.

| Graphe | Octets | SHA-256 | Écart maximal |
|---|---:|---|---:|
| pixel_values.onnx | 371 682 381 | `37ec3aebbc791f1d65022796719a1202a5d87a09f5f96b015079894947bc0615` | 2,80 × 10⁻⁷ |
| input_ids.onnx | 1 129 345 663 | `7a12dde4eec97824d3063625fce30bbafd3479eddc28e6196fdbe8c2111a06b1` | 5,97 × 10⁻⁸ |

Les mesures sous LPAC du corpus complet, de la latence et de la mémoire restent à réaliser pour ces artefacts.

## SRC-001-E · Qualification des graphes ONNX sur CPU sous Windows LPAC

Le 17 décembre 2026, ONNX Runtime 1.23.0 avec CPUExecutionProvider et deux threads intra-op a reproduit dans l’ordre les vingt top 10 de la référence CUDA sur trente vues. Le plus grand écart absolu sur les 200 cosinus publiés est inférieur à 0,000000797. Les mêmes sept copies publiques et trois scènes dessinées ont servi aux deux mesures.

| Mesure sur un passage | NumPy FP32 (SRC-001-C) | ONNX CPU FP32 |
|---|---:|---:|
| Médiane par vue décodée, prétraitement inclus | 451,18 ms | 169,95 ms |
| Médiane par requête, classement inclus | 143,51 ms | 58,85 ms |
| Pic résident observé | 845 185 024 octets | 2 354 327 552 octets |
| Pic de mémoire paginée observé | 488 759 296 octets | 2 911 072 256 octets |

Les 227 observations du processus ONNX couvrent aussi la vérification des empreintes et le chargement des deux graphes en mémoire. Les deux pics Windows se lisent séparément. Le résultat qualifie ces artefacts sur le CPU de cet hôte. L’adoption dans le worker distribué reste à décider au regard de la mémoire nécessaire.

Pour reproduire, préparer une nouvelle racine de qualification selon SRC-001-B avec le même lanceur et les mêmes droits LPAC de lecture et d’exécution. Copier le paquet Windows x64 ONNX Runtime 1.23.0 pour CPython 3.13 dans la bibliothèque site-packages du runtime isolé. Dans worker-runtime, placer les deux graphes de SRC-001-D, tokenizer.json, results.json, les sept copies dans samples/, evaluation_corpus.py, windows_full_corpus.py et windows_onnx_corpus.py sous le nom evaluation.py. La sonde vérifie les empreintes des graphes, du tokenizer et des sept fichiers avant toute inférence. Exécuter depuis le dépôt sur l’hôte Windows.

```powershell
pwsh -NoProfile -File worker/semantic/measure-windows-memory.ps1 -QualificationRoot <racine-SRC-001-E> -Onnx
```

## SRC-001-F · Effet des optimisations de graphe sur la mémoire CPU

Le 17 décembre 2026, deux processus neufs ont chargé les mêmes graphes FP32 et le même tokenizer sous Windows LPAC avec ONNX Runtime 1.23.0 CPU et deux threads intra-op. Seul le niveau d’optimisation de graphe a varié. Chaque passage a reproduit dans l’ordre les vingt top 10 de SRC-001-E sur trente vues. L’écart absolu maximal avec les 200 scores de référence est inférieur à 0,000000797 dans les deux cas.

| Mesure du processus Python | ORT_ENABLE_ALL | ORT_DISABLE_ALL |
|---|---:|---:|
| Observations | 228 | 195 |
| Pic résident observé (octets) | 2 353 893 376 | 2 353 750 016 |
| Pic de mémoire paginée observé (octets) | 2 910 441 472 | 2 909 667 328 |
| Médiane par vue décodée (ms) | 172,24 | 167,15 |
| Médiane par requête (ms) | 61,93 | 57,42 |

L’écart entre les pics reste inférieur à 1 Mio sur chacun des deux compteurs. Désactiver les optimisations ne procure donc pas d’économie substantielle sur ce passage. Les mesures couvrent tout le processus, du contrôle des empreintes à la fin du classement. Un passage par mode ne suffit pas pour conclure sur la latence. AI-007 régit la VRAM. Aucun plafond de RAM du processus Python sur le poste cible n’a été identifié dans les exigences V1. La décision d’adoption pour la distribution reste ouverte.

Pour reproduire, utiliser une copie isolée de la racine SRC-001-E. Placer la version courante de `windows_onnx_corpus.py` dans le runtime sous son nom et sous `evaluation.py`, puis exécuter la commande SRC-001-E. Dans cette même copie, remplacer uniquement `evaluation.py` par `windows_onnx_unoptimized.py` et relancer la commande avec `-Onnx -DisableGraphOptimizations`. Le script vérifie les empreintes des sondes et le mode rapporté avant de restituer les mesures.

## SRC-001-G · Marge mémoire avec la photothèque ouverte

Le 17 décembre 2026, la recette WebView2 a importé 61 fichiers isolés, redémarré l’application et vérifié la pagination, la fiche et les recherches. Avec cette galerie ouverte, elle a lu les compteurs système Windows juste avant de lancer les deux encodeurs CPU sous LPAC. Les vingt classements sur trente vues concordent avec la référence. La recette a ensuite revérifié la galerie et l’état des fichiers sources.

| Ressource | Disponible avant lancement (octets) | Pic du processus Python (octets) | Part du disponible initial |
|---|---:|---:|---:|
| Mémoire physique | 50 321 592 320 | 2 353 844 224 résidents | 4,68 % |
| Engagement Windows | 49 229 152 256 | 2 910 027 776 engagés | 5,91 % |

Windows rapportait une limite d’engagement de 72 932 331 520 octets et 23 703 179 264 octets déjà engagés. Les deux pics tiennent chacun dans la marge correspondante sur cet hôte. Ces marges sont instantanées et dépendent des autres processus. Elles ne fixent aucun minimum matériel pour la distribution. Le passage comporte 248 observations, avec ONNX Runtime 1.23.0 sans optimisations de graphe. Les médianes sont de 240,64 ms par vue et 95,02 ms par requête. La vérification de l’interface encadre le calcul, sans mesure de sa latence pendant l’inférence.

Depuis la racine du dépôt avec le frontend construit, utiliser le runtime ExifTool qualifié d’INT-014 et la racine préparée de SRC-001-F contenant la sonde sans optimisations. La recette crée un profil de galerie neuf.

```powershell
pwsh -NoProfile -File src-tauri/tests/qualify-gallery-webview.ps1 -RuntimeRoot <runtime-ExifTool> -SemanticQualificationRoot target/src001f-86d785e
```

## SRC-001-H · Compatibilité avec CPython 3.12.10 embarqué

Le 17 décembre 2026, le runtime neuf préparé par DIST-004 a réussi la négociation V1, puis les deux encodeurs ont reproduit sous LPAC les vingt top 10 sur trente vues. L’écart absolu maximal sur les 200 cosinus est de 7,961 × 10⁻⁷ (arrondi supérieur). ONNX Runtime 1.23.0 a employé le fournisseur CPU avec optimisations activées. Sur 232 observations, les pics résident et paginé ont atteint 2 354 364 416 et 2 911 387 648 octets. Les médianes étaient de 169,33 ms/vue et 60,68 ms/requête. Ce passage qualifie l’inférence locale sur un hôte Windows AMD64.

Depuis la racine du dépôt, initialiser une copie neuve avec le ZIP officiel épinglé par DIST-004. Fournir dans `$wheels` les cinq wheels du fichier d’empreintes. La commande installe les modules utilisés par le parcours d’inférence hors ligne dans un répertoire privé de cette copie.

```powershell
$runtime = ./worker/distribution/prepare-runtime.ps1 -Archive $archive
$root = Split-Path $runtime
python -m pip install --no-index --no-deps --no-compile --require-hashes --only-binary=:all: --platform win_amd64 --implementation cp --python-version 3.12 --abi cp312 --find-links $wheels --target "$runtime/packages" -r worker/semantic/requirements-windows-cpu-qualification.txt
if ($LASTEXITCODE) { throw 'Échec de préparation des dépendances.' }
Add-Content -LiteralPath "$runtime/python312._pth" -Encoding ascii -Value 'packages'
```

Placer le lanceur de SRC-001-E dans `$root/qualify.exe` et les mêmes graphes, tokenizer, copies publiques, manifeste et sondes dans `$runtime` selon la recette SRC-001-E. Accorder la lecture et l’exécution LPAC à ce seul runtime et lancer la mesure sur l’hôte.

```powershell
icacls.exe $runtime /grant '*S-1-15-2-2:(OI)(CI)(RX)'
pwsh -NoProfile -File worker/semantic/measure-windows-memory.ps1 -QualificationRoot $root -Onnx
```

La décision de redistribution et le raccordement des encodeurs au worker applicatif restent ouverts.

## SRC-001-AZ · Encodeurs ONNX dans le worker

Sur Windows x64, le worker négocie `siglip2` à la révision `75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2` et annonce `CPUExecutionProvider`. Il vérifie les SHA-256 des graphes FP32 de SRC-001-D et du tokenizer de SRC-001-H avant chargement. Les deux modes utilisent ONNX Runtime 1.23.0, CPython embarqué 3.12.10 et deux threads intra-op. Les sorties image et texte contiennent chacune 768 composantes normalisées, l’identifiant du modèle, la révision et la clé d’invalidation. [Adaptateur du worker](stdio_encoder.py) · [Sonde de qualification](qualify_worker.py)

Le témoin CPU direct et le worker reproduisent les vingt top 10 de la référence sur trente vues. L’écart maximal aux 200 cosinus de référence vaut respectivement 7,9601 × 10⁻⁷ et 7,8623 × 10⁻⁷. La sonde réutilise les pixels décodés du corpus pour comparer les encodeurs à entrée identique. Un second essai lance le point d’entrée embarqué, transmet un JPEG de plage par stdin et demande les deux vecteurs dans une même trame. Au rejeu, la réponse image est identique. Le vecteur texte est identique entre les deux modes. Un jeton inconnu et une phrase trop longue renvoient chacun `INVALID_REQUEST`. Le manifeste des sept copies concorde avant et après.

Pour reproduire dans un espace dédié, préparer une copie de SRC-001-H avec ses dépendances et le registre d’erreurs. Installer les graphes et le tokenizer sous `worker-runtime/siglip2/`, le dossier `worker/core` courant et les quatre modules `encode_images.py`, `encode_texts.py`, `vector_payload.py` et `stdio_encoder.py` sous `worker-runtime/worker/semantic/`. Placer `qualify_worker.py`, `evaluation_corpus.py`, `windows_full_corpus.py`, `results.json` et `samples/` dans le dossier `qualification` voisin de `worker-runtime`. Depuis `worker-runtime`, lancer la recette.

```powershell
./python.exe -I -B -S -u -c "import sys,runpy;sys.path[:0]=['worker','../qualification'];runpy.run_module('qualify_worker',run_name='__main__')"
```

`--stdio --siglip2` accepte les requêtes texte. `--stdio --siglip2-preview JETON OCTETS` reçoit le JPEG avant les trames JSON et permet d’encoder aussi l’aperçu avec ce jeton. L’essai par flux porte sur un aperçu JPEG. Les trente vues de référence sont corrélées et ne mesurent pas la généralisation en photothèque. Le déclenchement dans Tauri, le maintien d’un worker entre les aperçus et la publication des vecteurs par révision de contenu restent à qualifier.

## OBJ-005-A · Libellés de scène et abstention

Le vocabulaire `scenes-fr-v1` définit huit catégories avec un identifiant stable, un libellé français et une phrase d'encodage. Le module calcule le cosinus entre le vecteur d'image de SRC-002 et les vecteurs texte de SigLIP 2. Il peut retenir plusieurs catégories et rend une liste vide si aucun score n'atteint le seuil reçu. Il contrôle la révision du modèle, la clé liée à chaque phrase et celle de l'aperçu. Le cosinus sert de score de similarité.

La recette utilise quatre illustrations de calibration et neuf vues de validation, dont quatre illustrations et cinq copies photographiques d'[OBJ-001-B](../objects/qualification-rt-detr.md#obj-001-b--scènes-indépendantes-sous-windows-lpac-cpu). Aucune de ces vues ne figure dans SRC-001-AZ. Les catégories attendues décrivent ce que montre la vue. La façade est visible derrière le bus, la scène de Zidane se déroule sur un terrain de sport et la fleur cadrée de près, la texture de brique et le portrait sont des témoins sans catégorie. La crique synthétique combine plage, paysage et montagne. La calibration privilégie les seuils globaux sans faux positif sur la grille au centième, puis ceux avec le moins d'omissions. En cas d'égalité, elle retient le seuil le plus bas.

La recette transmet les illustrations et les copies redécodées sous forme d'aperçus JPEG et les phrases via les flux du worker. Celui-ci vérifie les empreintes des deux graphes FP32 et du tokenizer avant chargement. Les cinq copies sont vérifiées par SHA-256 avant la passe. Noms, tailles, dates de modification et empreintes concordent après la passe. La vérification Windows indépendante confirme aussi les attributs et ACL.

Pour rejouer, reprendre le `python.exe` du runtime de SRC-001-AZ et placer les cinq fichiers d'OBJ-001-B dans un nouveau dossier de copies dédié. Depuis la racine du dépôt, renseigner `$runtime` et `$copies` avec ces deux chemins absolus, puis exécuter :

```powershell
$env:PHOTO_FINDER_SCENES_WORKER = (Resolve-Path worker).Path
& "$runtime/python.exe" -I -B -S -u -c "import os,runpy,sys;sys.path.insert(0,os.environ['PHOTO_FINDER_SCENES_WORKER']);runpy.run_module('semantic.qualify_scenes',run_name='__main__')" $copies
```

Le [rapport par vue](scene_results.json) contient les entrées attendues, les libellés proposés et les huit scores cosinus. Les valeurs sont liées aux graphes, au fournisseur et au vocabulaire identifiés dans ce rapport.

| Corpus au seuil 0,06 | Vrais positifs | Faux positifs | Omissions | Abstentions | Témoins négatifs étiquetés |
|---|---:|---:|---:|---:|---:|
| Calibration, 4 vues | 5 | 0 | 0 | 1 | 0 sur 1 |
| Validation indépendante, 9 vues | 6 | 4 | 1 | 3 | 2 sur 4 |

La crique rend bien les trois catégories attendues. La plaine reçoit aussi « montagne » et la vue du bus reçoit aussi « événement ». L'aplat reçoit « paysage » et le mur recadré « bâtiment ». La vue du terrain de sport reste sans catégorie. Le seuil 0,06 est écarté pour l'activation dans Photo Finder. Jardin, repas et événement n'ont aucun exemple positif dans ces deux jeux. La prochaine mesure doit séparer la calibration et la validation sur des copies de scènes photographiques pour chaque catégorie, avec des témoins sans catégorie. Le classement du témoin SRC-001-AZ reste reproductible sur les 20 requêtes, avec un écart maximal de 7,8623 × 10⁻⁷ sur les 200 cosinus de référence.

## OBJ-005-B · Abstention sur des scènes photographiques

Deux lots de 20 copies issues du jeu de validation Open Images couvrent chacun les huit catégories de `scenes-fr-v1`. Le lot de calibration comprend quatre témoins sans catégorie, celui de validation cinq. Les étiquettes Open Images servent à présélectionner des vues. A0 a annoté visuellement les 40 vues avant le calcul des scores, en retenant les scènes suffisamment visibles et en étiquetant les combinaisons. Un gros plan sur une fleur sert de témoin, un jardin avec façade reçoit les deux catégories et une vue de paddle reçoit « activité » et « plage ». Les lots sont disjoints et distincts des corpus des recettes précédentes. L'identifiant Open Images, le SHA-256, l'observation et les catégories attendues sont conservés par vue. [Manifeste](scene_photo_corpus.json)

La recette reprend la règle d'OBJ-005-A. Sur les seules vues de calibration, elle minimise les faux positifs, puis les omissions, puis la valeur du seuil sur la grille au centième. Elle applique ensuite ce seuil à la validation. Le seuil 0,06 est rejoué sur les mêmes scores comme témoin. Le rapport conserve les huit cosinus par vue, les mesures par catégorie et les versions utilisées. [Résultats](scene_photo_results.json)

Reprendre le runtime de SRC-001-AZ. Renseigner `$runtime` avec son chemin absolu et `$copies` avec un dossier de copies isolé, neuf et distinct des sources photo. Depuis la racine du dépôt, ces commandes récupèrent les JPEG du manifeste et lancent la recette.

```powershell
$corpus = Get-Content -LiteralPath worker/semantic/scene_photo_corpus.json -Raw -Encoding utf8 | ConvertFrom-Json
foreach ($sample in @($corpus.calibration) + @($corpus.validation)) {
    $name = "$($sample.image_id).jpg"
    Invoke-WebRequest "https://open-images-dataset.s3.amazonaws.com/validation/$name" -OutFile (Join-Path $copies $name)
}
$env:PHOTO_FINDER_SCENES_WORKER = (Resolve-Path worker).Path
& "$runtime/python.exe" -I -B -S -u -c "import os,runpy,sys;sys.path.insert(0,os.environ['PHOTO_FINDER_SCENES_WORKER']);runpy.run_module('semantic.qualify_scene_photos',run_name='__main__')" $copies
```

Le script vérifie les empreintes des copies et l'intégrité de leur dossier avant et après le traitement. Le worker reçoit les aperçus JPEG et les phrases par flux. Les graphes FP32 et le tokenizer restent ceux de SRC-001-AZ.

| Lot | Seuil | Vrais positifs | Faux positifs | Omissions | Abstentions | Témoins étiquetés |
|---|---:|---:|---:|---:|---:|---:|
| Calibration | 0,06 | 13 | 3 | 5 | 8 | 0 sur 4 |
| Calibration | 0,08 | 8 | 0 | 10 | 12 | 0 sur 4 |
| Validation | 0,06 | 15 | 4 | 4 | 7 | 2 sur 5 |
| Validation | 0,08 | 7 | 1 | 12 | 14 | 0 sur 5 |

Le seuil 0,08 est écarté pour l'activation locale. Sur la validation, il omet 12 des 19 libellés attendus, dont tous les exemples de jardin, repas et activité. Un panorama rocheux reçoit « plage », ce qui créerait une correspondance erronée sur un filtre exact. La vallée alpine reçoit « paysage » et « montagne ». Les 40 vues ont été choisies et annotées par une seule personne, sans prétention de représentativité. La suite consiste à comparer des formulations ou des seuils par catégorie sur la calibration, puis à confirmer sur des copies nouvelles et distinctes. Les résultats actuels servent de référence de régression.

## OBJ-005-C · Décision sur les seuils par catégorie

Depuis `worker`, exécuter `python -X utf8 -B -m semantic.compare_scene_thresholds`. La recette reprend les cosinus archivés de SigLIP 2 CPU et le vocabulaire `scenes-fr-v1` dans [le rapport OBJ-005-B](scene_photo_results.json). Pour chaque catégorie, elle minimise les faux positifs, puis les omissions, puis la valeur du seuil sur la même grille au centième que le seuil global. Seules les 20 vues de calibration déterminent les seuils. Les 20 vues de validation déjà connues servent au rejeu comparatif.

| Lot | Seuils | Vrais positifs | Faux positifs | Omissions | Abstentions | Témoins étiquetés |
|---|---|---:|---:|---:|---:|---:|
| Calibration | Par catégorie | 15 | 0 | 3 | 5 | 0 sur 4 |
| Validation | Global 0,06 | 15 | 4 | 4 | 7 | 2 sur 5 |
| Validation | Global 0,08 | 7 | 1 | 12 | 14 | 0 sur 5 |
| Validation | Par catégorie | 14 | 5 | 5 | 5 | 3 sur 5 |

| Catégorie | Seuil retenu | Vrais positifs sur la validation | Faux positifs | Omissions |
|---|---:|---:|---:|---:|
| Activité | 0,05 | 3 | 0 | 0 |
| Plage | 0,07 | 1 | 1 | 1 |
| Bâtiment | 0,06 | 2 | 1 | 0 |
| Événement | 0,04 | 2 | 2 | 0 |
| Jardin | 0,04 | 1 | 1 | 1 |
| Paysage | 0,08 | 2 | 0 | 2 |
| Repas | 0,03 | 2 | 0 | 0 |
| Montagne | 0,07 | 1 | 0 | 1 |

A0 écarte ce jeu de seuils pour l’activation locale. Sur la validation, il récupère les trois activités et les deux repas omis à 0,08. Par rapport à 0,06, il introduit un faux positif et une omission supplémentaires. Trois témoins sur cinq reçoivent un libellé et le panorama rocheux reçoit encore « plage ». La suite consiste à comparer des formulations françaises sur la calibration, puis à figer le candidat avant de le tester sur de nouvelles copies annotées. La recette lit uniquement le rapport JSON. La publication des scènes et son invalidation applicative restent à vérifier.

## U07.4 · Qualification CPU des scènes VIS-06 et OBJ-005

La recette étend les huit catégories historiques à la ville, la forêt, la campagne, la forêt tropicale et le lac. Le vocabulaire d’essai `scenes-fr-vis06-v1` associe « jungle » à l’identifiant `tropical_forest` et déclare `forest` comme parent. L’annotation comporte les deux catégories quand la forêt tropicale constitue la scène. Les libellés attendus décrivent le décor visible. Le worker reçoit des aperçus JPEG et des phrases, puis restitue des identifiants de scène et des cosinus. Aucune coordonnée, aucun nom de ville et aucune identité ne sont produits. [VIS-06](../../docs/action-plan/recherche-visuelle.md) · [REQ-OBJ-002](../../docs/requirements/05-object-recognition/scene-classification.md) · [ADR-0031](../../docs/adr/0031-visual-tags-captions.md)

Le manifeste U07.4 fixe deux lots de 26 copies Open Images annotées visuellement avant l’inférence. Chaque lot couvre les 13 catégories et inclut quatre témoins sans catégorie. Les fichiers proviennent de candidats inutilisés du lot OBJ-005-B et d’une sélection supplémentaire dans Open Images Validation. Les identifiants et les empreintes des JPEG sont distincts entre les deux lots et par rapport aux 40 copies mesurées dans OBJ-005-B. La sélection visuelle a privilégié la diversité des décors et les combinaisons ville + montagne et forêt + montagne en validation. Une seule annotation a servi de référence par vue. [Manifeste et observations](scene_photo_corpus.json)

La calibration compare le vecteur de la phrase descriptive, celui de la formulation française alternative et leur moyenne renormalisée. Les trois familles reçoivent le même vecteur image par vue. Pour chacune, la grille au centième compare un seuil global à treize seuils par catégorie. À chaque ajustement, la préférence va au minimum de faux positifs, puis au minimum d’omissions, puis au seuil le plus bas. Le choix de la famille et de la méthode utilise les mêmes deux premiers critères. En cas d’égalité, il privilégie le seuil global puis l’ordre descriptive, alternative, moyenne. La validation applique uniquement la famille et les seuils ainsi figés. Une abstention signifie qu’aucun des 13 scores n’atteint son seuil.

### Résultats

| Lot | Formulation | Seuil | Vrais positifs | Faux positifs | Omissions | Abstentions | Témoins étiquetés |
|---|---|---|---:|---:|---:|---:|---:|
| Calibration | Descriptive | Global 0,10 | 1 | 0 | 33 | 25 | 0/4 |
| Calibration | Descriptive | Par catégorie | 21 | 0 | 13 | 10 | 0/4 |
| Calibration | Alternative | Global 0,10 | 5 | 0 | 29 | 21 | 0/4 |
| Calibration | Alternative | Par catégorie | 17 | 0 | 17 | 10 | 0/4 |
| Calibration | Moyenne | Global 0,09 | 9 | 0 | 25 | 17 | 0/4 |
| Calibration | Moyenne | Par catégorie | 20 | 0 | 14 | 10 | 0/4 |
| Validation | Descriptive | Par catégorie | 21 | 2 | 17 | 11 | 0/4 |

| Catégorie | Seuil figé | Vrais positifs en validation | Faux positifs | Omissions |
|---|---:|---:|---:|---:|
| Paysage | 0,09 | 1 | 0 | 5 |
| Plage | 0,04 | 2 | 1 | 0 |
| Montagne | 0,06 | 3 | 0 | 1 |
| Jardin | 0,07 | 1 | 0 | 1 |
| Bâtiment | 0,07 | 1 | 0 | 2 |
| Repas | 0,01 | 2 | 0 | 0 |
| Événement | 0,08 | 0 | 0 | 2 |
| Activité | 0,10 | 0 | 0 | 4 |
| Ville | 0,08 | 1 | 0 | 1 |
| Forêt | 0,05 | 3 | 0 | 1 |
| Campagne | 0,03 | 3 | 0 | 0 |
| Forêt tropicale | 0,04 | 2 | 1 | 0 |
| Lac | 0,07 | 2 | 0 | 0 |

**Aucun seuil n’est proposé pour l’activation.** La précision globale sur les suggestions vaut 21/23 (91,3 %) et le rappel 21/38 (55,3 %). Onze vues sur 26 restent sans suggestion, dont sept avec au moins une catégorie attendue. La rive d’un lac déclenche « plage » et un sous-bois déclenche à tort « forêt tropicale ». La forêt tropicale est retrouvée sur ses deux vues positives. La vue ville + montagne suscite une abstention complète et la vue forêt + montagne ne reçoit que « lac » et « montagne ». La vue rurale en montagne reçoit les trois libellés attendus. Les deux à six occurrences positives par catégorie sur ce lot limitent la portée des résultats, y compris pour les catégories sans erreur observée.

### Recette

Depuis la racine du worktree, copier le runtime SRC-001-AZ sous `target/u07.4/worker-runtime`, puis y copier les modules `worker/core/*.py`, les quatre modules `stdio_encoder.py`, `encode_images.py`, `encode_texts.py`, `vector_payload.py` et les contrats JSON de la révision testée, en conservant leur arborescence. Créer un dossier neuf pour les 52 copies du manifeste. Les requêtes suivantes téléchargent les JPEG publics identifiés, puis écrivent le rapport brut dans le profil de recette local.

```powershell
$runtime = (Resolve-Path target/u07.4/worker-runtime).Path
$copies = (New-Item -ItemType Directory -Path target/u07.4/vis06-copies).FullName
$corpus = Get-Content worker/semantic/scene_photo_corpus.json -Raw -Encoding utf8 | ConvertFrom-Json
foreach ($sample in @($corpus.u07_4.calibration) + @($corpus.u07_4.validation)) {
    $name = "$($sample.image_id).jpg"
    Invoke-WebRequest "https://open-images-dataset.s3.amazonaws.com/validation/$name" -OutFile (Join-Path $copies $name)
}
$env:PHOTO_FINDER_SCENES_WORKER = (Resolve-Path worker).Path
& "$runtime/python.exe" -I -B -S -u -c "import os,runpy,sys;sys.path.insert(0,os.environ['PHOTO_FINDER_SCENES_WORKER']);runpy.run_module('semantic.qualify_scene_photos',run_name='__main__')" --vis06 $copies > target/u07.4/vis06-results.json
```

Depuis la même racine, la suite ciblée rejoue également les scores archivés et charge les graphes réels pour les deux tests d’encodage.

```powershell
$env:SIGLIP2_TEXT_ONNX = Join-Path $runtime 'siglip2/input_ids.onnx'
$env:SIGLIP2_VISION_ONNX = Join-Path $runtime 'siglip2/pixel_values.onnx'
Push-Location worker
python -B -m pytest -p no:cacheprovider semantic
Pop-Location
```

Le worker embarqué CPython 3.12.10 utilise ONNX Runtime 1.23.0, les deux graphes FP32 et le tokenizer épinglés par SRC-001-AZ. Le script contrôle le manifeste des copies (noms, tailles, dates de modification et SHA-256) avant et après le traitement. Les lectures des JPEG se font en mémoire et l’aperçu est transmis par flux. Les écritures de recette sont dans le profil local du worktree. Aucun dossier source ni original de photothèque n’a été utilisé. [Rapport archivé, clé `u07_4`](scene_photo_results.json)

Les 36 tests ciblés ont réussi, y compris les tests ONNX réels et le rejeu des scores historiques et U07.4. Les fichiers touchés sont le vocabulaire `scene_labels.py`, les recettes `qualify_scene_photos.py` et `qualify_scenes.py`, la comparaison `compare_scene_thresholds.py`, leurs tests `test_scene_labels.py` et `test_compare_scene_thresholds.py`, le manifeste `scene_photo_corpus.json`, les scores `scene_photo_results.json` et le présent rapport.

La publication des tags, la recherche exacte et avec descendants ou alias, la conservation des corrections après réanalyse et l’invalidation après changement de génération restent à vérifier par A0 dans WebView2 lors du raccordement. La mesure de mémoire, de débit avec sessions persistantes et de concurrence sur l’hôte cible relève également de la recette A0. La vague U07.4 utilise uniquement le CPU, sans interface au premier plan.

## SRC-001-I · Notices de la copie Windows qualifiée

Le 17 décembre 2026, `python -B worker/semantic/audit_windows_notices.py <racine-SRC-001-H>` a vérifié les SHA-256 des deux graphes ONNX, du tokenizer JSON et des cinq wheels. Le contrôle compare octet par octet les fichiers de licence et de mentions repérés par leur nom dans les wheels avec les fichiers installés dans `worker-runtime/packages`. La sortie JSON donne les chemins à conserver. Une liste vide signale une pièce à rechercher en amont.

| Wheel qualifiée | Fichiers présents dans la copie | Contenu à prendre en compte pour la distribution |
|---|---:|---|
| NumPy 2.1.3 | 4 | Licence BSD à trois clauses et mentions des composants embarqués, dont OpenBLAS et le runtime GCC avec son exception. Conserver le texte intégral et vérifier les obligations des bibliothèques liées. |
| ONNX Runtime 1.23.0 | 2 | Licence MIT et fichier distinct `ThirdPartyNotices.txt`. |
| packaging 25.0 | 3 | Déclaration de double licence, textes Apache-2.0 et BSD. |
| Pillow 11.1.0 | 1 | Le fichier MIT-CMU inclut aussi les mentions des bibliothèques natives, dont FreeType et libjpeg-turbo. |
| tokenizers 0.22.1 | 0 | Les métadonnées déclarent une licence Apache. La wheel contient l’extension native `tokenizers.pyd` et omet le texte de licence. |

Le tag amont `v0.22.1` de tokenizers désigne le commit `afaae088837b277c19f90604a1111a272838857b`. Le texte Apache-2.0 récupéré à la racine porte le SHA-256 `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4`. Inclure ce texte dans le lot et confronter les composants compilés dans l’extension aux mentions requises. Le verrou Rust des bindings Python fournit un point de départ pour cette revue. [Licence épinglée](https://github.com/huggingface/tokenizers/blob/afaae088837b277c19f90604a1111a272838857b/LICENSE) · [Verrou des bindings](https://github.com/huggingface/tokenizers/blob/afaae088837b277c19f90604a1111a272838857b/bindings/python/Cargo.lock)

La fiche Google à la révision qualifiée déclare Apache-2.0. Son dépôt liste les poids et `tokenizer.json` sans fichier LICENSE ou NOTICE distinct. Pour accompagner les deux graphes dérivés, identifier les poids d’origine, la révision, la conversion ONNX de SRC-001-D et les empreintes des sorties. Pour le tokenizer JSON conservé à l’identique, indiquer sa provenance et son empreinte. Joindre le texte Apache-2.0 et préserver les attributions applicables. [Révision du modèle](https://huggingface.co/google/siglip2-base-patch16-224/tree/75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2) · [Conditions de redistribution, article 4](https://www.apache.org/licenses/LICENSE-2.0#redistribution)

La redistribution reste en attente du lot de notices et de la revue des dépendances natives. Le contrôle porte sur la copie d’inférence SRC-001-H. La recette de l’installeur devra vérifier que le lot effectivement livré conserve ces pièces.

## SRC-001-J · Premières notices natives de tokenizers 0.22.1

La [copie locale des notices](notices/tokenizers-0.22.1/) contient la licence de la révision tokenizers identifiée en SRC-001-I, les deux fichiers LICENSE.md des crates onig 6.5.1 et onig_sys 69.9.1 et le fichier oniguruma/COPYING de cette dernière. Les quatre textes conservent leurs octets amont. Les SHA-256 des archives des crates ont été comparés aux entrées correspondantes du verrou des bindings Python avant extraction. [Verrou épinglé](https://github.com/huggingface/tokenizers/blob/afaae088837b277c19f90604a1111a272838857b/bindings/python/Cargo.lock) · [Archive onig](https://static.crates.io/crates/onig/onig-6.5.1.crate) · [Archive onig_sys](https://static.crates.io/crates/onig_sys/onig_sys-69.9.1.crate)

La commande d’audit de SRC-001-I vérifie aussi ces quatre textes et compare l’extension installée à celle de la wheel épinglée. Le champ `tokenizers_native_path_evidence` énumère 42 noms de crates avec version repérés dans des chemins compilés, dont onig-6.5.1. La version d’onig_sys provient du verrou amont. Les chemins visibles donnent une borne inférieure. Les dépendances sans chemin conservé et les bibliothèques natives embarquées demandent encore une revue de la configuration de compilation.

## SRC-001-K · Graphe des bindings Python sur Windows x64

Le [graphe Cargo conservé](notices/tokenizers-0.22.1/windows-cargo-tree.txt) contient 101 couples nom/version, racine comprise. Il conserve les arêtes et les fonctionnalités résolues pour la cible MSVC x64. La bibliothèque tokenizers active notamment `onig` et `esaxx_fast`. Cette dernière entraîne la compilation C++ de `esaxx-rs 0.1.10`. Le lot de notices doit donc couvrir aussi les sources natives embarquées dans cette crate.

Pour reproduire le relevé, vérifier le SHA-256 de la [distribution source PyPI 0.22.1](https://pypi.org/project/tokenizers/0.22.1/#files) (`61de6522785310a309b3407bac22d99c4db5dba349935e99e4d15ea2226af2d9`), puis extraire l’archive dans un dossier de qualification vide. Le verrou `bindings/python/Cargo.lock` porte le SHA-256 `6670f2b198a5016e8c75d704d2808745d30f39657f391055f2a3d81cc955ea68`. À la racine extraite, avec Cargo 1.90.0 :

```powershell
cargo fetch --locked --manifest-path bindings/python/Cargo.toml --target x86_64-pc-windows-msvc
cargo tree --locked --offline --manifest-path bindings/python/Cargo.toml --target x86_64-pc-windows-msvc --edges normal,no-proc-macro --charset ascii --format '{p}|{f}' --features pyo3/extension-module
```

La commande reprend la fonctionnalité maturin du pyproject.toml et les fonctionnalités par défaut du manifeste. Le relevé omet les chemins absolus des deux paquets locaux. Cargo marque les sous-arbres déjà développés par `(*)`. Les arêtes de développement, de build et de macros procédurales sont exclues. Une dépendance normale peut être éliminée à l’édition de liens.

Sur les 42 couples extraits de la wheel vérifiée en SRC-001-J, 40 figurent dans le graphe. Les deux autres apparaissent dans le binaire sous `/rust/deps\hashbrown-0.15.4\src\raw\mod.rs` et `/rust/deps\rustc-demangle-0.1.25\src\legacy.rs`. Conserver ces deux composants dans la revue des mentions de la chaîne Rust. Ce rapprochement ne démontre ni l’identité du compilateur utilisé par l’éditeur ni l’exhaustivité des composants liés.

## SRC-001-L · Notices d’esaxx-rs 0.1.10

L’archive Cargo qualifiée porte le SHA-256 `d817e038c30374a4bcb22f94d0a8a0e216958d4c3dcde369b1439fec4bdda6e6`, conforme au verrou des bindings. Avec la fonctionnalité `cpp` relevée en SRC-001-K, le script de compilation Windows construit la bibliothèque statique esaxx à partir de `src/esaxx.cpp`. Cette unité inclut `esa.hxx`, qui inclut à son tour `sais.hxx`. [Archive esaxx-rs](https://static.crates.io/crates/esaxx-rs/esaxx-rs-0.1.10.crate)

Le fichier LICENSE de la crate est identique, octet pour octet, au texte Apache-2.0 déjà conservé pour tokenizers. Les deux notices supplémentaires reproduisent le premier commentaire complet de chaque en-tête C++, y compris les conditions MIT et la limitation de garantie. Elles attribuent esa.hxx à Daisuke Okanohara (2010) et sais.hxx à Yuta Mori (2008–2009). L’audit vérifie les empreintes des trois pièces. [Licence commune](notices/tokenizers-0.22.1/LICENSE) · [Notice esa.hxx](notices/tokenizers-0.22.1/esaxx-rs-0.1.10-esa.hxx-NOTICE) · [Notice sais.hxx](notices/tokenizers-0.22.1/esaxx-rs-0.1.10-sais.hxx-NOTICE)

## SRC-001-M · Licence de spm_precompiled 0.1.4

L’extension Windows contient un chemin de source de spm_precompiled 0.1.4, version également présente dans le graphe Cargo de SRC-001-K. Le SHA-256 de l’archive correspond à l’entrée de cette version dans le verrou des bindings. Son manifeste indique Nicolas Patry comme auteur et Apache-2.0 comme licence. Le fichier LICENSE de l’archive est identique aux 11 357 octets du LICENSE conservé pour tokenizers. L’archive ne contient aucun fichier NOTICE séparé. La fiche de provenance reprend la révision de `.cargo_vcs_info.json` et identifie le texte commun à joindre. L’audit contrôle le chemin compilé et les empreintes des deux pièces. [Fiche de provenance](notices/tokenizers-0.22.1/spm_precompiled-0.1.4-NOTICE) · [Licence commune](notices/tokenizers-0.22.1/LICENSE)

## SRC-001-N · Notices de base64 et unicode-segmentation

Le graphe Windows relie spm_precompiled 0.1.4 à base64 0.13.1 et unicode-segmentation 1.12.0. Les chemins compilés dans tokenizers.pyd confirment les deux versions. Les empreintes SHA-256 des archives Cargo correspondent au verrou de SRC-001-K.

| Archive | SHA-256 | Pièces retenues dans l’archive |
| --- | --- | --- |
| base64-0.13.1.crate | `9e1b586273c5702936fe7b7d6896644d8be71e6314cfe09d3167c95f712589e8` | LICENSE-MIT (Alice Maz, 2015) |
| unicode-segmentation-1.12.0.crate | `f6ccf251212114b54433ec949fd6a7841275f9ada20dddd2f29e9ceea4501493` | LICENSE-MIT (The Rust Project Developers, 2015) et COPYRIGHT |

Le lot de qualification retient l’option MIT proposée par les deux crates. Les trois pièces reproduisent les octets amont. L’audit contrôle leur SHA-256 et la présence des deux versions dans l’extension Windows qualifiée.

## SRC-001-O · Licence de unicode-normalization-alignments 0.1.12

L’archive Cargo correspond au SHA-256 du verrou des bindings vérifié en SRC-001-K. Ses fichiers LICENSE-MIT et COPYRIGHT sont identiques octet pour octet aux deux textes déjà joints pour unicode-segmentation 1.12.0. La fiche de provenance associe ces textes à la crate et reprend l’attribution de la table générée dans `src/tables.rs`. L’audit vérifie les empreintes des trois pièces et la présence de la version dans les chemins compilés de l’extension Windows. [Fiche de provenance et pièces communes](notices/tokenizers-0.22.1/unicode-normalization-alignments-0.1.12-NOTICE)

## SRC-001-P · Licence de smallvec 1.15.1

Dans le graphe Windows, unicode-normalization-alignments 0.1.12 dépend de smallvec 1.15.1. L’archive Cargo de smallvec porte le SHA-256 `67b1b7a3b5fe4f1376887184045fcf45c69e92af734b7aaddc05fb777b6fbd03` du verrou des bindings de SRC-001-K. Le lot retient l’option MIT du manifeste et reproduit les 1 072 octets de LICENSE-MIT, avec l’attribution de 2018 à The Servo Project Developers. L’audit contrôle le chemin de cette version dans l’extension Windows épinglée et l’empreinte de la notice. [Archive Cargo](https://static.crates.io/crates/smallvec/smallvec-1.15.1.crate) · [Notice MIT](notices/tokenizers-0.22.1/smallvec-1.15.1-LICENSE-MIT-NOTICE)

## SRC-001-Q · Licence d’aho-corasick 1.1.3

L’archive Cargo porte le SHA-256 `8e60d3430d3a69478ad0993f19238d2df97c507009a52b3c10addcd7f6bcb916` inscrit dans le verrou des bindings de SRC-001-K. Le manifeste et COPYING autorisent le choix entre Unlicense et MIT. Le lot retient MIT et reproduit les 1 081 octets de LICENSE-MIT, attribuée à Andrew Gallant en 2015. L’audit vérifie l’empreinte de cette copie et le chemin de version dans l’extension Windows qualifiée. [Archive Cargo](https://static.crates.io/crates/aho-corasick/aho-corasick-1.1.3.crate) · [Notice MIT](notices/tokenizers-0.22.1/aho-corasick-1.1.3-LICENSE-MIT-NOTICE)

## SRC-001-R · Licence de memchr 2.7.5

Le graphe Windows relie aho-corasick 1.1.3 à memchr 2.7.5. Le SHA-256 de l’archive de memchr correspond au verrou des bindings de SRC-001-K. Le manifeste et COPYING autorisent l’option MIT. Les 1 081 octets de LICENSE-MIT sont identiques à la notice déjà jointe pour aho-corasick, attribution à Andrew Gallant (2015) comprise. La fiche de provenance associe memchr à ce texte commun. L’audit contrôle les deux pièces et recherche le chemin de cette version dans l’extension Windows épinglée. [Fiche de provenance](notices/tokenizers-0.22.1/memchr-2.7.5-NOTICE) · [Notice MIT commune](notices/tokenizers-0.22.1/aho-corasick-1.1.3-LICENSE-MIT-NOTICE)

## SRC-001-S · Licence de regex-automata 0.4.10

L’archive Cargo de regex-automata 0.4.10 porte le SHA-256 `6b9458fa0bfeeac22b5ca447c63aaf45f28439a709ccd244698632f9aa6394d6` du verrou des bindings vérifié en SRC-001-K. Le manifeste propose MIT ou Apache-2.0. Le lot retient MIT et reproduit les 1 071 octets de LICENSE-MIT, avec l’attribution de 2014 à The Rust Project Developers. L’audit vérifie l’empreinte de la notice et la présence de cette version dans les chemins compilés de tokenizers.pyd. [Archive Cargo](https://static.crates.io/crates/regex-automata/regex-automata-0.4.10.crate) · [Notice MIT](notices/tokenizers-0.22.1/regex-automata-0.4.10-LICENSE-MIT-NOTICE)

## SRC-001-T · Licence de regex-syntax 0.8.6 et de ses tables Unicode

Le SHA-256 de l’archive Cargo, `caf4aa5b0f434c91fe5c7f1ecb6a5ece2130b02ad2a590589dda5146df959001`, correspond au verrou des bindings de SRC-001-K. Le lot retient l’option MIT du manifeste. Les 1 071 octets de LICENSE-MIT sont identiques à la notice de regex-automata 0.4.10, attribution comprise. Le graphe Windows active les tables Unicode de regex-syntax. Le lot reprend les 2 847 octets de `src/unicode_tables/LICENSE-UNICODE`, attribués à Unicode, Inc. (1991–2018). L’audit contrôle les deux empreintes et le chemin de regex-syntax 0.8.6 dans l’extension Windows. [Archive Cargo](https://static.crates.io/crates/regex-syntax/regex-syntax-0.8.6.crate) · [Notice MIT commune](notices/tokenizers-0.22.1/regex-automata-0.4.10-LICENSE-MIT-NOTICE) · [Licence des tables Unicode](notices/tokenizers-0.22.1/regex-syntax-0.8.6-LICENSE-UNICODE-NOTICE)

## SRC-001-U · Licence de regex 1.11.2

Le verrou des bindings vérifié en SRC-001-K identifie l’archive de regex 1.11.2 par le SHA-256 `23d7fd106d8c02486a8d64e778353d1cffe08ce79ac2e82f540c86d0facf6912`. Le lot retient l’option MIT du manifeste. Les 1 071 octets de LICENSE-MIT sont identiques au texte déjà joint pour regex-automata 0.4.10, attribution de 2014 à The Rust Project Developers comprise. L’audit vérifie la fiche de provenance, le texte commun et la présence de regex 1.11.2 dans les chemins compilés de tokenizers.pyd. [Fiche de provenance](notices/tokenizers-0.22.1/regex-1.11.2-NOTICE) · [Notice MIT commune](notices/tokenizers-0.22.1/regex-automata-0.4.10-LICENSE-MIT-NOTICE)

## SRC-001-V · Licence d’itertools 0.14.0

Le SHA-256 de l’archive Cargo d’itertools 0.14.0, `2b192c782037fadd9cfa75548310488aabdbf3d2da73885b31bd0abd03351285`, correspond au verrou des bindings vérifié en SRC-001-K. Le manifeste et l’en-tête de `src/adaptors/mod.rs` permettent de choisir MIT. Le lot reproduit les 1 043 octets de LICENSE-MIT, y compris la mention « Copyright (c) 2015 ». L’audit contrôle leur empreinte et retrouve cette version dans les chemins compilés de tokenizers.pyd. [Archive Cargo](https://static.crates.io/crates/itertools/itertools-0.14.0.crate) · [Notice MIT](notices/tokenizers-0.22.1/itertools-0.14.0-LICENSE-MIT-NOTICE)

## SRC-001-W · Licence d’either 1.15.0

Dans le graphe Cargo Windows, itertools 0.14.0, rayon 1.11.0 et rayon-cond 0.4.0 dépendent d’either 1.15.0. Le verrou des bindings de SRC-001-K confirme l’empreinte de l’archive. Son manifeste propose MIT ou Apache-2.0. Les 1 043 octets de LICENSE-MIT sont identiques à la notice déjà jointe pour itertools. L’audit vérifie la fiche de provenance et cette notice commune. La recherche de chemins dans tokenizers.pyd retrouve itertools et rayon. La présence d’either dans le binaire reste indéterminée. [Graphe Windows](notices/tokenizers-0.22.1/windows-cargo-tree.txt) · [Fiche de provenance](notices/tokenizers-0.22.1/either-1.15.0-NOTICE) · [Notice MIT commune](notices/tokenizers-0.22.1/itertools-0.14.0-LICENSE-MIT-NOTICE)

## SRC-001-X · Licence de rayon 1.11.0

Le SHA-256 de l’archive Cargo de rayon 1.11.0, `368f01d005bf8fd9b1206fb6fa653e6c4a81ceb1466406b81792d87c5677a58f`, correspond au verrou des bindings vérifié en SRC-001-K. Le lot retient l’option MIT du manifeste et reproduit les 1 071 octets de LICENSE-MIT, avec l’attribution de 2010 à The Rust Project Developers. L’audit contrôle leur empreinte et retrouve le chemin de rayon 1.11.0 dans l’extension Windows qualifiée. [Archive Cargo](https://static.crates.io/crates/rayon/rayon-1.11.0.crate) · [Notice MIT](notices/tokenizers-0.22.1/rayon-1.11.0-LICENSE-MIT-NOTICE)

## SRC-001-Y · Licence de rayon-core 1.13.0

L’archive de rayon-core 1.13.0 correspond au SHA-256 du verrou des bindings vérifié en SRC-001-K. Le manifeste autorise MIT ou Apache-2.0. Pour l’option MIT retenue, les 1 071 octets de LICENSE-MIT sont identiques au texte joint pour rayon 1.11.0, attribution de 2010 à The Rust Project Developers comprise. L’audit vérifie la fiche de provenance, le texte commun et le chemin de rayon-core 1.13.0 dans tokenizers.pyd. [Fiche de provenance](notices/tokenizers-0.22.1/rayon-core-1.13.0-NOTICE) · [Notice MIT commune](notices/tokenizers-0.22.1/rayon-1.11.0-LICENSE-MIT-NOTICE)

## SRC-001-Z · Licence de crossbeam-deque 0.8.6

Le graphe Windows relie rayon-core 1.13.0 à crossbeam-deque 0.8.6. Le SHA-256 de l’archive Cargo, `9dd111b7b7f7d55b72c0a6ae361660ee5853c9af73f70c3c2ef6858b950e2e51`, correspond au verrou des bindings de SRC-001-K. Le lot retient l’option MIT du manifeste et reproduit les 1 099 octets de LICENSE-MIT, avec l’attribution de 2019 à The Crossbeam Project Developers. L’audit contrôle leur empreinte et retrouve le chemin de cette version dans tokenizers.pyd. [Archive Cargo](https://static.crates.io/crates/crossbeam-deque/crossbeam-deque-0.8.6.crate) · [Notice MIT](notices/tokenizers-0.22.1/crossbeam-deque-0.8.6-LICENSE-MIT-NOTICE)

## SRC-001-AA · Licence de crossbeam-epoch 0.9.18

Le verrou des bindings de SRC-001-K relie crossbeam-deque à crossbeam-epoch 0.9.18. L’archive correspond à son SHA-256 verrouillé. Pour l’option MIT du manifeste, les 1 099 octets de LICENSE-MIT sont identiques à la notice déjà jointe pour crossbeam-deque, attribution de 2019 comprise. L’audit contrôle le chemin de cette version dans tokenizers.pyd ainsi que les empreintes de la fiche de provenance et du texte commun. [Fiche de provenance](notices/tokenizers-0.22.1/crossbeam-epoch-0.9.18-NOTICE) · [Notice MIT commune](notices/tokenizers-0.22.1/crossbeam-deque-0.8.6-LICENSE-MIT-NOTICE)

## SRC-001-AB · Licence de crossbeam-utils 0.8.21

Le graphe Windows rattache crossbeam-utils 0.8.21 à crossbeam-epoch, crossbeam-deque et rayon-core. Le SHA-256 de l’archive correspond au verrou de SRC-001-K. Le manifeste autorise l’option MIT et les 1 099 octets de LICENSE-MIT correspondent à la notice de crossbeam-deque. L’audit contrôle la fiche de provenance et le texte commun. La recherche de chemins dans tokenizers.pyd laisse la présence de crossbeam-utils dans le binaire indéterminée. [Graphe Windows](notices/tokenizers-0.22.1/windows-cargo-tree.txt) · [Fiche de provenance](notices/tokenizers-0.22.1/crossbeam-utils-0.8.21-NOTICE) · [Notice MIT commune](notices/tokenizers-0.22.1/crossbeam-deque-0.8.6-LICENSE-MIT-NOTICE)

## SRC-001-AC · Notice MIT de compact_str 0.9.0

Le SHA-256 de l’archive Cargo, `3fdb1325a1cece981e8a296ab8f0f9b63ae357bd0784a9faaf548cc7b480707a`, correspond au verrou des bindings vérifié en SRC-001-K. Le manifeste déclare MIT. Le lot reproduit les 1 073 octets de LICENSE, avec l’attribution de 2021 à Parker Timmerman. L’audit vérifie la notice et retrouve le chemin de cette version dans tokenizers.pyd. [Archive Cargo](https://static.crates.io/crates/compact_str/compact_str-0.9.0.crate) · [Notice MIT](notices/tokenizers-0.22.1/compact_str-0.9.0-LICENSE-NOTICE)

Deux fichiers de l’archive signalent des adaptations de Rust. Pour la revue de redistribution, examiner la révision citée dans `src/repr/num.rs` et identifier la version des tables utilisées dans `src/unicode_data.rs`, qui renvoie à la documentation nightly. Le graphe Windows active les fonctionnalités default, serde et std. L’adaptation de Diesel relève d’une fonctionnalité inactive. [Graphe Windows](notices/tokenizers-0.22.1/windows-cargo-tree.txt)

## SRC-001-AD · Attribution du formatage numérique de compact_str

Dans l’archive vérifiée en SRC-001-AC, `src/repr/num.rs` cite les lignes 188 à 266 de Rust, dont la table des paires de chiffres. Le fichier amont porte le SHA-256 `0d5cef99d0de1262396950f709a66b5b4a8737cbeb36a28eaef53eafb2d430e0`. Son en-tête attribue le code aux Rust Project Developers en 2014 et autorise l’option MIT. La notice reprend cet en-tête. Les 1 071 octets du LICENSE-MIT à cette révision sont identiques au texte déjà joint pour rayon, attribution de 2010 comprise. L’audit contrôle les deux pièces. La provenance des tables Unicode de compact_str reste à établir. [Source Rust](https://github.com/rust-lang/rust/blob/b8214dc6c6fc20d0a660fb5700dca9ebf51ebe89/src/libcore/fmt/num.rs#L188-L266) · [Licence amont](https://github.com/rust-lang/rust/blob/b8214dc6c6fc20d0a660fb5700dca9ebf51ebe89/LICENSE-MIT) · [Notice](notices/tokenizers-0.22.1/compact_str-0.9.0-rust-num-NOTICE) · [Texte MIT commun](notices/tokenizers-0.22.1/rayon-1.11.0-LICENSE-MIT-NOTICE)

## SRC-001-AE · Origine des tables Unicode de compact_str

Le 25 juillet 2023, compact_str a introduit les tables `case_ignorable` et `cased` en citant la documentation nightly de Rust. Les quatre tableaux de l’archive 0.9.0 (35 et 875 entiers, puis 22 et 315) sont identiques, valeur par valeur, à ceux de cette introduction et à ceux de la révision Rust `54f55efb`, antérieure à l’introduction. Cette source déclare Unicode 15.0.0. La version 15.1.0 de Rust 1.78.0 donne aussi les mêmes valeurs. La chronologie rattache les tables à Unicode 15.0 sans identifier le nightly exact. [Introduction dans compact_str](https://github.com/ParkMyCar/compact_str/commit/3f576628dde12a29f994f5ba5a10c6d6cdf06de9) · [Tables Rust de référence](https://github.com/rust-lang/rust/blob/54f55efb9a147e8a7b5073d24c0cc67f0aad5a13/library/core/src/unicode/unicode_data.rs)

Après contrôle de l’archive de SRC-001-AC, le SHA-256 de `src/unicode_data.rs` est `2161286a07678d84f5b4834e587e75b57ec998398aaa2b406d2931f9c6e7a457`. La notice jointe reproduit l’attribution aux contributeurs Rust, le texte MIT de cette révision et la section de COPYRIGHT consacrée aux données Unicode (1991–2022). L’audit Windows contrôle son empreinte avec les autres pièces du lot. [COPYRIGHT](https://github.com/rust-lang/rust/blob/54f55efb9a147e8a7b5073d24c0cc67f0aad5a13/COPYRIGHT) · [LICENSE-MIT](https://github.com/rust-lang/rust/blob/54f55efb9a147e8a7b5073d24c0cc67f0aad5a13/LICENSE-MIT) · [Notice jointe](notices/tokenizers-0.22.1/compact_str-0.9.0-rust-unicode-NOTICE)

## SRC-001-AF · Licence de dary_heap 0.3.8

L’archive Cargo porte le SHA-256 `06d2e3287df1c007e74221c49ca10a95d557349e54b3a75dc2fb14712c751f04` du verrou des bindings vérifié en SRC-001-K. Le manifeste désigne Han Mertens comme auteur et propose MIT ou Apache-2.0. L’archive contient LICENSE-MIT et LICENSE-APACHE. Pour l’option MIT, le lot reproduit les 1 023 octets de LICENSE-MIT, dont le texte ne nomme aucun titulaire. L’audit contrôle leur empreinte et retrouve le chemin de dary_heap 0.3.8 dans tokenizers.pyd. Le README indique que l’implémentation dérive de BinaryHeap dans la bibliothèque standard de Rust 1.89.0. Les attributions de cette adaptation restent à vérifier. [Archive Cargo](https://static.crates.io/crates/dary_heap/dary_heap-0.3.8.crate) · [README à la révision de l’archive](https://github.com/hanmertens/dary_heap/blob/5f8dc73b642e4f6d29cb35d2be76e75ab244fddb/README.md) · [Notice MIT](notices/tokenizers-0.22.1/dary_heap-0.3.8-LICENSE-MIT-NOTICE)

## SRC-001-AG · Attribution de BinaryHeap dans dary_heap 0.3.8

Le README de l’archive contrôlée en SRC-001-AF identifie BinaryHeap de Rust 1.89.0 comme base de l’adaptation. À la révision `29483883eed69d5fb4db01964cdf2af4d86e9cb2` de cette version, le module `library/alloc/src/collections/binary_heap/mod.rs` porte le SHA-256 `c5173afa7b95241fd3047a24d750e2db7bff0c829412d04f929c114d14ad3b35`. Le manifeste d’alloc autorise MIT ou Apache-2.0. Pour les sources de la bibliothèque, REUSE.toml indique « The Rust Project Developers (see https://thanks.rust-lang.org) ». [Module BinaryHeap](https://github.com/rust-lang/rust/blob/29483883eed69d5fb4db01964cdf2af4d86e9cb2/library/alloc/src/collections/binary_heap/mod.rs) · [Manifeste](https://github.com/rust-lang/rust/blob/29483883eed69d5fb4db01964cdf2af4d86e9cb2/library/alloc/Cargo.toml) · [Attributions](https://github.com/rust-lang/rust/blob/29483883eed69d5fb4db01964cdf2af4d86e9cb2/REUSE.toml)

Le lot retient l’option MIT pour cette adaptation. La notice reproduit les 1 068 octets du LICENSE-MIT de Rust, y compris « Copyright (c) The Rust Project Contributors ». L’audit Windows vérifie cette copie en plus de la licence propre à dary_heap. [Licence amont](https://github.com/rust-lang/rust/blob/29483883eed69d5fb4db01964cdf2af4d86e9cb2/LICENSE-MIT) · [Notice jointe](notices/tokenizers-0.22.1/dary_heap-0.3.8-rust-binary-heap-NOTICE)

## SRC-001-AH · Licence de serde 1.0.225

Le SHA-256 de l’archive Cargo de serde correspond à l’entrée du verrou des bindings vérifié en SRC-001-K. Le manifeste désigne Erick Tryzelaar et David Tolnay comme auteurs et propose MIT ou Apache-2.0. Les 1 023 octets de LICENSE-MIT sont identiques au texte joint pour dary_heap 0.3.8. L’audit vérifie les empreintes de ce texte et de la fiche de provenance, ainsi que la présence du chemin de serde 1.0.225 dans tokenizers.pyd. Les licences de serde_core et serde_json restent à examiner séparément. [Archive Cargo](https://static.crates.io/crates/serde/serde-1.0.225.crate) · [Fiche de provenance](notices/tokenizers-0.22.1/serde-1.0.225-NOTICE) · [Texte MIT commun](notices/tokenizers-0.22.1/dary_heap-0.3.8-LICENSE-MIT-NOTICE)

## SRC-001-AI · Licence de serde_core 1.0.225

Le graphe Windows relie serde à serde_core 1.0.225. L’audit retrouve le chemin de cette version dans l’extension tokenizers.pyd qualifiée. Le SHA-256 de l’archive correspond à l’entrée du verrou SRC-001-K. Le manifeste désigne Erick Tryzelaar et David Tolnay comme auteurs et propose MIT ou Apache-2.0. Pour l’option MIT, les 1 023 octets de LICENSE-MIT sont identiques au texte distribué pour dary_heap. L’audit contrôle les empreintes de la fiche de provenance et du texte commun. [Archive Cargo](https://static.crates.io/crates/serde_core/serde_core-1.0.225.crate) · [Fiche de provenance](notices/tokenizers-0.22.1/serde_core-1.0.225-NOTICE) · [Texte MIT commun](notices/tokenizers-0.22.1/dary_heap-0.3.8-LICENSE-MIT-NOTICE)

## SRC-001-AJ · Licence de serde_json 1.0.145

Le SHA-256 de l’archive correspond à l’entrée serde_json du verrou de SRC-001-K. Ses 1 023 octets de LICENSE-MIT correspondent au texte MIT déjà joint pour dary_heap. Le module src/lexical crédite Alexander Huszagh pour l’adaptation de lexical et précise que la double licence MIT ou Apache-2.0 couvre cette adaptation. La fiche conserve cette attribution avec les noms des auteurs du paquet. L’audit vérifie la fiche, le texte commun et la présence du chemin de serde_json 1.0.145 dans tokenizers.pyd. [Archive Cargo](https://static.crates.io/crates/serde_json/serde_json-1.0.145.crate) · [Fiche de provenance](notices/tokenizers-0.22.1/serde_json-1.0.145-NOTICE) · [Texte MIT commun](notices/tokenizers-0.22.1/dary_heap-0.3.8-LICENSE-MIT-NOTICE)

## SRC-001-AK · Licence de once_cell 1.21.3

L’empreinte SHA-256 de l’archive correspond à l’entrée once_cell 1.21.3 du verrou des bindings vérifié en SRC-001-K. Le manifeste désigne Aleksey Kladov comme auteur et autorise MIT ou Apache-2.0. Les 1 023 octets de LICENSE-MIT sont identiques au texte joint pour dary_heap. L’audit contrôle ce texte, la fiche de provenance et le chemin de cette version dans tokenizers.pyd. Le module src/imp_std.rs indique que son code de synchronisation adapte std::sync::Once de Rust. La provenance précise de cette adaptation et les mentions applicables restent à établir avant redistribution. [Archive Cargo](https://static.crates.io/crates/once_cell/once_cell-1.21.3.crate) · [Fiche de provenance](notices/tokenizers-0.22.1/once_cell-1.21.3-NOTICE) · [Texte MIT commun](notices/tokenizers-0.22.1/dary_heap-0.3.8-LICENSE-MIT-NOTICE)

## SRC-001-AL · Attribution du code de synchronisation adapté par once_cell

Le 23 août 2019, le commit `39c5a44` remplace l’appel à `Once::call_once` et déclare deux adaptations de la bibliothèque standard Rust. L’initialisation peut échouer et un échec ne rend pas la cellule définitivement inutilisable. Le commentaire et la déclaration de `Waiter` (174 octets) sont identiques à ceux de Rust 1.37.0. Ce bloc est absent du parent du commit. Le 1er janvier 2020, `fc5ba2c` incorpore d’autres changements de la bibliothèque standard. La version 1.37.0 sert de témoin daté, la révision Rust exacte copiée reste inconnue. [Import initial](https://github.com/matklad/once_cell/commit/39c5a442dab990e0b0be2af1ffda557d0b6fdc82) · [Synchronisation ultérieure](https://github.com/matklad/once_cell/commit/fc5ba2cfa82cd4116b5acf05233d7908a0b3aac2) · [Source Rust comparée](https://github.com/rust-lang/rust/blob/eae3437dfe991621e8afdc82734f4a172d7ddf9b/src/libstd/sync/once.rs)

Le COPYRIGHT de Rust attribue les droits aux contributeurs et propose l’option MIT. Les 1 023 octets du LICENSE-MIT de cette révision sont déjà joints au lot. La fiche de once_cell rattache désormais ce texte aux contributeurs de Rust. L’audit vérifie les empreintes des deux pièces. [COPYRIGHT](https://github.com/rust-lang/rust/blob/eae3437dfe991621e8afdc82734f4a172d7ddf9b/COPYRIGHT) · [LICENSE-MIT](https://github.com/rust-lang/rust/blob/eae3437dfe991621e8afdc82734f4a172d7ddf9b/LICENSE-MIT) · [Notice du lot](notices/tokenizers-0.22.1/once_cell-1.21.3-NOTICE)

## SRC-001-AM · Notices à examiner dans le graphe Cargo Windows

La rubrique `cargo_notice_inventory` de l’audit rapproche les 101 couples nom/version de SRC-001-K des 33 pièces supplémentaires dont il vérifie les empreintes. Elle rattache une ou plusieurs pièces à 28 paquets, dont les deux paquets locaux tokenizers qui partagent le LICENSE amont. Ce rattachement documente les pièces disponibles. La décision de redistribution reste ouverte.

Pour les 73 couples sans pièce rattachée, le rapport donne deux listes nominatives. Un chemin de source apparaît dans la wheel qualifiée pour 17 d’entre eux, dont anstream 0.6.20. Les 56 autres figurent dans le graphe sans chemin repéré dans le binaire. Leur présence après édition de liens reste indéterminée. Deux chemins issus de la chaîne Rust, hashbrown 0.15.4 et rustc-demangle 0.1.25, restent à examiner en dehors de ces 101 couples. Le périmètre et les exclusions du graphe sont ceux de SRC-001-K.

## SRC-001-AN · Licence d’anstream 0.6.20

Le SHA-256 de l’archive Cargo, `3ae563653d1938f79b1ab1b5e668c87c76a9930414574a6583a7b7e11a8e6192`, correspond à l’entrée anstream 0.6.20 du verrou des bindings vérifié en SRC-001-K. Le manifeste propose MIT ou Apache-2.0. Pour l’option MIT, le lot reproduit les 1 062 octets de LICENSE-MIT, avec la mention « Copyright (c) Individual contributors ». L’audit vérifie l’empreinte de cette copie et le chemin d’anstream 0.6.20 dans tokenizers.pyd. Sur les 101 paquets du graphe Windows, 29 ont désormais une pièce rattachée. Parmi les 72 restants, 16 ont un chemin visible dans le binaire et 56 restent sans chemin repéré. [Archive Cargo](https://static.crates.io/crates/anstream/anstream-0.6.20.crate) · [Notice MIT](notices/tokenizers-0.22.1/anstream-0.6.20-LICENSE-MIT-NOTICE)

## SRC-001-AO · Licence d’anstyle 1.0.11

L’archive Cargo d’anstyle 1.0.11 porte le SHA-256 `862ed96ca487e809f1c8e5a8447f6ee2cf102f846893800b20cebdf541fc6bbd` inscrit dans le verrou des bindings vérifié en SRC-001-K. Le manifeste propose MIT ou Apache-2.0. Le lot retient MIT et reproduit les 1 062 octets de LICENSE-MIT, y compris « Copyright (c) Individual contributors ». L’audit contrôle l’empreinte de cette notice et la présence du chemin d’anstyle 1.0.11 dans tokenizers.pyd. Sur 101 paquets du graphe Windows, 30 ont une pièce rattachée. Parmi les 71 restants, 15 ont un chemin visible et 56 restent sans chemin repéré. [Archive Cargo](https://static.crates.io/crates/anstyle/anstyle-1.0.11.crate) · [Notice MIT](notices/tokenizers-0.22.1/anstyle-1.0.11-LICENSE-MIT-NOTICE)

## SRC-001-AP · Licence et provenance d’anstyle-parse 0.2.7

L’archive Cargo porte le SHA-256 `4e7644824f0aa2c7b9384579234ef10eb7efb6a0deb83f9630a49594dd9c15c2` inscrit dans le verrou des bindings de SRC-001-K. Le manifeste propose MIT ou Apache-2.0. Pour l’option MIT, le lot reproduit les 1 062 octets de LICENSE-MIT, avec la mention « Copyright (c) Individual contributors ». Le README identifie anstyle-parse comme un dérivé de vte et remercie chrisduerr et le projet Alacritty. Les mentions de la révision de vte à l’origine du fork restent à vérifier. [Archive Cargo](https://static.crates.io/crates/anstyle-parse/anstyle-parse-0.2.7.crate) · [Notice MIT](notices/tokenizers-0.22.1/anstyle-parse-0.2.7-LICENSE-MIT-NOTICE) · [Discussion du fork](https://github.com/alacritty/vte/issues/82)

L’audit retrouve le chemin d’anstyle-parse 0.2.7 dans l’extension Windows qualifiée et vérifie l’empreinte de la notice. Sur les 101 paquets du graphe, 31 ont désormais une pièce rattachée. Parmi les 70 restants, 14 ont un chemin visible dans le binaire et 56 restent sans chemin repéré.

## SRC-001-AQ · Attribution de vte dans anstyle-parse

La branche importée part de vte 0.11.0 (`dc861b1`), parent de la première adaptation `89039f8`. La fusion `7058d0b` introduit le parseur dans anstyle. Elle est ancêtre de `886539c`, révision indiquée par le fichier .cargo_vcs_info.json de l’archive qualifiée et par le tag anstyle-parse-v0.2.7. Les fichiers lib.rs, params.rs, state/definitions.rs et state/table.rs de l’archive correspondent octet pour octet à cette révision. Dans params.rs, 136 lignes consécutives sont identiques à celles de vte 0.11.0. [Source vte](https://github.com/alacritty/vte/tree/dc861b1dae166183c66848fcbd47b8e81a43d972) · [Fusion dans anstyle](https://github.com/rust-cli/anstyle/commit/7058d0bf3df5a25cc5808736be5b5adf709de31e)

Le manifeste de vte propose Apache-2.0 ou MIT. À la fusion, seule la première ligne du LICENSE-MIT de vte change et devient « Copyright (c) 2016 Joe Wilm and individual contributors ». Le lot joint les 1 080 octets de cette version en complément de la licence livrée par anstyle-parse 0.2.7. L’audit vérifie les deux empreintes et rattache les deux pièces au même paquet. [Notice de la fusion](notices/tokenizers-0.22.1/anstyle-parse-0.2.7-vte-LICENSE-MIT-NOTICE)

## SRC-001-AR · Licence de console 0.15.11

Le SHA-256 de l’archive Cargo de console 0.15.11, `054ccb5b10f9f2cbf51eb355ca1d05c2d279ce1804688d0db74b4733a5aeafd8`, correspond au verrou des bindings vérifié en SRC-001-K. Le manifeste déclare MIT. La notice reproduit les 1 112 octets du LICENSE de l’archive, avec l’attribution de 2017 à Armin Ronacher. L’audit contrôle son empreinte et retrouve le chemin de cette version dans tokenizers.pyd. Sur 101 paquets du graphe Windows, 32 ont au moins une pièce rattachée. Parmi les 69 autres, 13 ont un chemin visible dans le binaire et 56 restent sans chemin repéré. [Archive Cargo](https://static.crates.io/crates/console/console-0.15.11.crate) · [Notice MIT](notices/tokenizers-0.22.1/console-0.15.11-LICENSE-NOTICE)

## SRC-001-AS · Licence d’env_filter 0.1.3

Le SHA-256 de l’archive Cargo d’env_filter 0.1.3 est `186e05a59d4c50738528153b83b0b0194d3a29507dfec16eccd4b342903397d0`, identique à l’entrée du verrou des bindings de SRC-001-K. Le manifeste propose MIT ou Apache-2.0. Le lot retient MIT et reproduit les 1 062 octets de LICENSE-MIT, y compris « Copyright (c) Individual contributors ». L’audit retrouve le chemin de cette version dans tokenizers.pyd et vérifie l’empreinte de sa notice. Sur 101 paquets, 33 ont désormais au moins une pièce rattachée. Parmi les 68 autres, 12 ont un chemin visible et 56 restent sans chemin repéré. [Archive Cargo](https://static.crates.io/crates/env_filter/env_filter-0.1.3.crate) · [Notice MIT](notices/tokenizers-0.22.1/env_filter-0.1.3-LICENSE-MIT-NOTICE)

## SRC-001-AT · Licence d’env_logger 0.11.8

Le SHA-256 de l’archive Cargo d’env_logger 0.11.8, `13c863f0904021b108aa8b2f55046443e6b1ebde8fd4a15c399893aae4fa069f`, correspond au verrou des bindings vérifié en SRC-001-K. Le manifeste propose MIT ou Apache-2.0. La notice retenue reproduit les 1 062 octets de LICENSE-MIT et conserve l’attribution « Copyright (c) Individual contributors ». L’audit retrouve le chemin d’env_logger dans tokenizers.pyd et rattache la notice à cette version. Sur 101 paquets, 34 disposent d’au moins une pièce. Parmi les 67 autres, 11 ont un chemin visible et 56 restent sans chemin repéré. [Archive Cargo](https://static.crates.io/crates/env_logger/env_logger-0.11.8.crate) · [Notice MIT](notices/tokenizers-0.22.1/env_logger-0.11.8-LICENSE-MIT-NOTICE)

## SRC-001-AU · Licences de futures-channel 0.3.31

L’archive Cargo porte le SHA-256 `2dff15bf788c671c1934e366d07e30c1814a8ef514e1af724a602e8a2fbe1b10` du verrou des bindings vérifié en SRC-001-K. Le manifeste propose MIT ou Apache-2.0. Pour l’option MIT, le lot reproduit les 1 094 octets de LICENSE-MIT, avec les attributions à Alex Crichton et aux auteurs de Tokio. Le module `src/mpsc/queue.rs` contient aussi des conditions de redistribution binaire attribuées à Dmitry Vyukov (2010–2011). La seconde notice reproduit les 1 571 octets de son en-tête, conditions et clause de non-garantie comprises. [Archive Cargo](https://static.crates.io/crates/futures-channel/futures-channel-0.3.31.crate) · [Licence MIT](notices/tokenizers-0.22.1/futures-channel-0.3.31-LICENSE-MIT-NOTICE) · [En-tête de queue.rs](notices/tokenizers-0.22.1/futures-channel-0.3.31-queue.rs-NOTICE)

L’audit retrouve le chemin de futures-channel 0.3.31 dans tokenizers.pyd et rattache les deux notices à cette version. Sur 101 paquets du graphe Windows, 35 disposent d’au moins une pièce. Parmi les 66 autres, 10 ont un chemin visible dans l’extension et 56 restent sans chemin repéré.

## SRC-001-AV · Licence d’indicatif 0.17.11

L’archive Cargo d’indicatif 0.17.11 porte le SHA-256 `183b3088984b400f4cfac3620d5e076c84da5364016b4f49473de574b2586235` inscrit dans le verrou des bindings vérifié en SRC-001-K. Le manifeste déclare MIT. La notice reproduit les 1 112 octets du LICENSE, dont l’attribution de 2017 à Armin Ronacher. L’audit retrouve le chemin de cette version dans tokenizers.pyd et vérifie l’empreinte de sa notice. Sur les 101 paquets du graphe Windows, 36 ont au moins une pièce. Parmi les 65 autres, neuf ont un chemin visible dans l’extension. [Archive Cargo](https://static.crates.io/crates/indicatif/indicatif-0.17.11.crate) · [Notice MIT](notices/tokenizers-0.22.1/indicatif-0.17.11-LICENSE-NOTICE)

## SRC-001-AW · Licence de jiff 0.2.15

Le SHA-256 de l’archive Cargo, `be1f93b8b1eb69c77f24bbb0afdf66f54b632ee39af40ca21c4365a1d7347e49`, correspond à l’entrée jiff 0.2.15 du verrou vérifié en SRC-001-K. Le manifeste propose Unlicense ou MIT et COPYING confirme le choix. Le lot retient MIT et reproduit les 1 081 octets de LICENSE-MIT, avec l’attribution de 2015 à Andrew Gallant. L’audit retrouve jiff 0.2.15 dans les chemins de tokenizers.pyd et contrôle l’empreinte de sa notice. Sur les 101 paquets du graphe Windows, 37 disposent désormais d’au moins une pièce. Huit des 64 autres ont un chemin visible dans l’extension. [Archive Cargo](https://static.crates.io/crates/jiff/jiff-0.2.15.crate) · [Notice MIT](notices/tokenizers-0.22.1/jiff-0.2.15-LICENSE-MIT-NOTICE)

## SRC-001-AX · Notices de ndarray 0.16.1

Le SHA-256 de l’archive Cargo de ndarray 0.16.1 est `882ed72dce9365842bf196bdeedf5055305f11fc8c03dee7bb0194a6cad34841`, conforme au verrou des bindings de SRC-001-K. Le manifeste autorise MIT ou Apache-2.0. Le lot retient MIT et reproduit les 1 119 octets de LICENSE-MIT, qui nomme Ulrik Sverdrup, Jim Turner et les développeurs de ndarray. L’exemple documentaire `src/doc/ndarray_for_numpy_users/rk_step.rs` contient aussi une licence SciPy à trois clauses. La seconde pièce reprend le texte intégral de ce bloc, préfixes de commentaire retirés. La trace dans tokenizers.pyd établit la présence de ndarray. La provenance du texte SciPy est l’exemple documentaire. [Archive Cargo](https://static.crates.io/crates/ndarray/ndarray-0.16.1.crate) · [Notice MIT](notices/tokenizers-0.22.1/ndarray-0.16.1-LICENSE-MIT-NOTICE) · [Notice SciPy](notices/tokenizers-0.22.1/ndarray-0.16.1-SciPy-NOTICE)

## SRC-001-AY · Licence de la crate numpy 0.25.0

Le SHA-256 de l’archive Cargo de rust-numpy est `29f1dee9aa8d3f6f8e8b9af3803006101bb3653866ef056d530d53ae68587191`, conforme au verrou des bindings Python de SRC-001-K. Le manifeste déclare BSD-2-Clause. Pour une redistribution binaire, la licence demande de reproduire la mention de copyright, les conditions et la clause de non-responsabilité dans la documentation ou les pièces jointes. La copie reprend les 1 321 octets du LICENSE de Toshiki Teramura (2017). L’audit contrôle son empreinte et la trace de la crate dans tokenizers.pyd. [Archive Cargo](https://static.crates.io/crates/numpy/numpy-0.25.0.crate) · [Notice BSD](notices/tokenizers-0.22.1/numpy-0.25.0-LICENSE-NOTICE)

## OBJ-005-D · Validation puis confirmation sur des copies inédites

Sur 52 copies Open Images annotées avant le calcul, les seuils de la moyenne
renormalisée des formulations U07.4 donnent 40 vrais positifs, 21 faux positifs,
29 omissions et 14 abstentions. Les cosinus et le bilan concordent entre le
worker stdio et la session ONNX réutilisée. [Annotations](scene_obj005_validation.json) · [Scores](scene_obj005_calibration.json)

Ces 52 vues deviennent des données de calibration, avec les 26 vues de
calibration U07.4. La minimisation des faux positifs, puis des omissions, fixe
plage à 0,05, montagne à 0,09 et jardin à 0,09 avant une nouvelle inférence sur
[44 copies inédites](scene_obj005_confirmation.json). Les vues côtières
montagneuses viennent de [Paal Svendsen](https://commons.wikimedia.org/wiki/File:Hauklandsanden,_Vestv%C3%A5g%C3%B8y,_Lofoten.JPG)
et [Sberla_](https://commons.wikimedia.org/wiki/File:Hauklandstrand_beach.jpg).

| Catégorie | Vrais positifs | Faux positifs | Omissions |
|---|---:|---:|---:|
| Plage | 6 | 3 | 2 |
| Montagne | 4 | 0 | 9 |
| Jardin | 3 | 1 | 4 |

Le second lot donne 27 abstentions. Les deux vues côtières reçoivent « plage »
seule. A0 écarte ce réglage pour l’activation. Reprendre le diagnostic sur les
confusions rivage/étendue d’eau et montagne au second plan. Le classificateur
accepte un seuil par catégorie et ignore les catégories sans seuil.

Pour reproduire, télécharger les JPEG des manifestes dans deux dossiers dédiés.
Utiliser le champ URL quand il existe et sinon
`https://open-images-dataset.s3.amazonaws.com/validation/<image_id>.jpg`.
Avec le runtime embarqué SRC-001-AZ et la commande U07.4 ci-dessus, remplacer
`--vis06` par `--obj005` pour le lot de 52 copies puis par `--obj005-confirm`
pour le lot de 44 copies. Les recettes vérifient les empreintes des copies et
le manifeste avant et après lecture. Aucun original de photothèque utilisé.

## OBJ-005-E · Rivage et relief lointain

Le [diagnostic CPU](diagnose_scene_confusions.py) réutilise les 52 copies OBJ-005-D pour déterminer tous les seuils, puis vérifie les profils sur les 44 copies de confirmation déjà utilisées. Les profils comparent la moyenne U07.4 à deux paires de formulations ciblant le rivage et le relief visible à l’horizon. « Jardin » conserve les mêmes formulations. Les résultats portent sur trois catégories et documentent les confusions avant une qualification sur des vues inédites.

| Profil | Seuil plage / montagne / jardin | Vrais positifs | Faux positifs | Omissions | Abstentions |
|---|---|---:|---:|---:|---:|
| Moyenne U07.4 | 0,05 / 0,09 / 0,05 | 17 | 7 | 11 | 20 |
| Premier plan et arrière-plan | 0,04 / 0,11 / 0,05 | 14 | 8 | 14 | 22 |
| Vagues, crêtes et pentes visibles | 0,05 / 0,10 / 0,05 | 17 | 7 | 11 | 20 |

Les deux vues d’Haukland reçoivent uniquement « plage » avec les trois profils. La dernière variante fait monter leurs cosinus « montagne » de 0,0758 et 0,0819 à 0,0941 et 0,0988. Tous deux restent sous le seuil 0,10. Les trois mêmes témoins continuent à recevoir « plage ». Le profil premier plan et arrière-plan ajoute un faux positif « plage » sur une vue de montagne. A0 écarte les deux variantes pour l’activation. Desserrer le seuil « montagne » sans nouveau corpus ne permettrait pas de qualifier l’abstention. Reprendre sur plusieurs sites côtiers distincts, avec des témoins couvrant mer au large, rives de lac et rivages sans plage, et des annotations sur la place du relief dans le cadre.

Pour reproduire, utiliser la commande CPU SRC-001-AZ ci-dessus avec `semantic.diagnose_scene_confusions` et les dossiers des 52 puis des 44 copies OBJ-005-D en arguments. Le script recalcule les seuils avant d’encoder les 44 copies et vérifie avant et après lecture les noms, tailles, dates et SHA-256. Les deux sorties de recette sont identiques. Aucun original de photothèque utilisé.
