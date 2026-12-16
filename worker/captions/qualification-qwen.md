# OBJ-008 · Qualification de Qwen2-VL-2B-Instruct

**Qwen2-VL-2B reconnaît les sept sujets et les décrit en français, mais les deux recettes dépassent vingt-quatre heures projetées pour la seule génération.** Des affirmations non vérifiables restent fréquentes. Le modèle est un candidat de comparaison pour la revue humaine. L’activation automatique et la validation d’OBJ-008 restent en attente.

## Protocole comparatif

Les sept copies, leurs empreintes, les catégories de référence et les quatorze détails attendus sont ceux de la [qualification SmolVLM](qualification.md). Le modèle reçoit uniquement les pixels et la consigne. Le premier passage reprend la consigne française initiale et le plafond de 48 nouveaux tokens. Après lecture des sorties, un second passage demande huit à douze mots et un détail évident, écarte les suppositions de marque, matériau, époque ou lieu et limite la génération à 32 tokens. Ce réglage a donc été choisi sur le jeu évalué.

Le calcul utilise Torch 2.8.0+cu128, Transformers 4.57.0, une RTX 3090, FP16, SDPA, un décodage glouton et une image par requête. Le prétraitement Qwen conserve la géométrie sur sa grille de patches, pour une surface entre 3 136 et 262 144 pixels. Le compteur « tronquée » signale un plafond atteint avant un jeton de fin. Les textes bruts restent disponibles, y compris les sorties interrompues. [Premier passage](results-qwen.json) · [Consigne courte](results-qwen-concise.json)

L’évaluateur humain distingue un sujet juste, un détail présent, un ajout invérifiable et une contradiction visible. Le score strict accepte une description française complète en une phrase, dont le sujet et les assertions sont reconnaissables sur l’image. Une phrase nominale est recevable. Un sous-type, une marque ou une datation plausible mais impossible à confirmer sur les pixels suffit à classer une sortie comme incertaine. Un détail composite reçoit un point lorsque les mots en identifient l’essentiel. Les matériaux et couleurs attendus doivent être exprimés lorsqu’ils font partie du détail de référence.

## Qualité observée

| Mesure | Référence par catégorie humaine | SmolVLM, consigne française | Qwen, 48 tokens | Qwen, consigne courte, 32 tokens |
|---|---:|---:|---:|---:|
| Sorties non vides | 7/7 | 7/7 | 7/7 | 7/7 |
| Sujets reconnus | 7/7 | 1/7 | 7/7 | 7/7 |
| Phrases françaises utilisables selon le critère strict | 7/7 | 0/7 | 2/7 | 2/7 |
| Détails attendus présents | 0/14 | 0/14 | 5/14 | 3/14 |
| Détails attendus omis | 14/14 | 14/14 | 9/14 | 11/14 |
| Sorties Qwen interrompues à la limite | — | — | 1/7 | 0/7 |

Les quatorze sorties Qwen emploient le français. Dans le passage court, seules la tasse et les pièces respectent la consigne de huit à douze mots en comptant les groupes séparés par un espace. Les autres réponses comportent quatorze à dix-neuf mots. Toutes rendent le sujet identifiable. La complétude en français ne suffit donc pas à établir la fidélité visuelle.

| Image | Réponse à la consigne initiale | Effet de la consigne courte |
|---|---|---|
| Astronaute | Le casque est reconnu. Le drapeau américain et la maquette de navette sont effectivement visibles. La couleur orange est omise. La seconde phrase affirme qu’elle est debout, ce que le cadrage ne démontre pas. | Le casque reste décrit. « Prête pour une mission spatiale » attribue une intention invérifiable à la personne. |
| Photographe | La caméra sur trépied et les gants sont visibles. La scène extérieure est omise. Le vêtement sombre est visible, mais « en costume noir » suppose une tenue dont la coupe complète reste hors cadre. | Réponse identique. Ce cas plausible est classé incertain dans les deux scores stricts. |
| Chat | Les yeux verts et les moustaches blanches sont reconnaissables. Le gros plan est omis. Description utilisable. | Le regard fixe décrit le chat sans reprendre les yeux jaune-vert ni le cadrage. « Intense » est une appréciation du regard. Description utilisable. |
| Café | La cuillère et le support sous la tasse sont reconnus. « Assiette » reçoit le point pour la soucoupe dans cette relation visible. Le type espresso est plausible et la céramique aussi, mais le seul visuel ne permet pas de confirmer ces précisions. | La cuillère disparaît. Les mêmes précisions incertaines persistent. |
| Pièces | Les motifs et les figures sont reconnaissables. L’argent et l’époque antique restent invérifiables sur cette copie monochrome. Les rangées et le fond sombre sont omis. | L’Antiquité est désormais affirmée sans réserve. Les deux détails restent omis. |
| Cheval | La silhouette du cheval est correctement reconnue. Le noir et le fond blanc ne sont pas explicités. Description utilisable. | Le museau décrit appartient à la silhouette. Les deux détails attendus restent omis. Description utilisable. |
| Fusée | « SpaceX », l’usage pour lancer des satellites et la fonction de télécommunication des tours ne sont pas établis par les pixels. La sortie incomplète cite les lampes sans situer l’éclairage au sol. | La marque et la télécommunication disparaissent. La sortie décrit l’éclairage du site, sans le situer au sol. « Prêt à lancer » attribue un état opérationnel invérifiable. |

Dans chacun des deux passages, cinq images comportent au moins une précision incertaine ou spéculative. La moindre spéculation compte ici pour l’ensemble de la phrase. La tenue du photographe et la matière de la soucoupe sont des interprétations plausibles. La mission imminente, la marque de la fusée et la fonction des tours sont des ajouts plus conséquents. Une marque effectivement correcte par hasard ne constituerait pas une preuve de reconnaissance visuelle.

La série ne contient que sept sujets, choisis et annotés par un seul lecteur. Elle ne permet pas d’estimer une précision de production ou un seuil de confiance par photo. Aucun score probabiliste de la fidélité n’est calculé. La référence par catégorie connaît le sujet par construction, et ses performances n’incluent aucune erreur de détecteur.

## Temps et mémoire

| Mesure sur RTX 3090 | Qwen, 48 tokens | Qwen, 32 tokens |
|---|---:|---:|
| Chargement hors vérification des empreintes | 19,24 s | 13,98 s |
| Sept générations, première incluse | 10,26 s | 10,11 s |
| Tokens produits, jetons de fin compris | 206 | 168 |
| Temps moyen par photo | 1,466 s | 1,445 s |
| Temps médian par photo | 1,254 s | 1,190 s |
| Débit | 0,682 photo/s | 0,692 photo/s |
| Formatage seul de la référence par catégorie | 0,67 µs | 0,57 µs |
| Pic CUDA alloué pendant la génération, poids inclus | 4 346,1 Mio | 4 354,4 Mio |
| Pic CUDA réservé | 4 720 Mio | 4 726 Mio |
| Pic de mémoire résidente du processus | 8 370,9 Mio | 8 371,0 Mio |
| Projection linéaire de la seule génération pour 60 000 photos | 24,44 h | 24,08 h |

Le chronomètre par image inclut la lecture et la vérification de la copie locale, le prétraitement, la génération et la synchronisation CUDA. Les deux projections dépassent douze heures avant inventaire, autres modèles et publication des résultats. Même en excluant la première photo, les moyennes sont de 1,12 s et 1,16 s par photo, au-dessus des 0,72 s que représente le budget total. L’état du cache système n’a pas été contrôlé entre les passages. La mesure ne couvre ni un partage NAS, ni trois parcours SSD complets sur un échantillon mixte représentatif.

## Variante et confinement

Le dépôt Qwen/Qwen2-VL-2B-Instruct publie les poids sous licence Apache-2.0. La révision évaluée est `1860c46f12b7449d0f5b426a7474ab715342bc65`. La fiche annonce notamment la compréhension de textes multilingues dans les images. Les résultats ci-dessous mesurent spécifiquement la génération en français. Les empreintes SHA-256 des deux fragments de poids, d’une taille cumulée de 4 418 050 768 octets, sont vérifiées avant chargement et consignées dans chaque sortie. [Fiche du modèle à la révision évaluée](https://huggingface.co/Qwen/Qwen2-VL-2B-Instruct/blob/1860c46f12b7449d0f5b426a7474ab715342bc65/README.md)

Le runner WSL2 confiné monte les copies et les modèles en lecture seule, sans réseau ni accès aux dossiers photo. Le chemin générique AutoProcessor requiert torchvision pour traiter la vidéo dans cette version de Transformers. L’adaptateur utilise donc le processeur d’images fixes Qwen et son tokenizer, applique le gabarit de la révision et vérifie que le nombre de jetons d’image correspond à la grille de patches. Il reçoit des pixels déjà décodés et retourne le texte brut, le nombre de tokens et l’indicateur de troncature. Il reste indépendant du catalogue et des annotations personnelles.

La recette WSL exécute `evaluate.py --qwen` puis `evaluate.py --qwen --concise`. Chaque sortie associe la photo, son empreinte et sa révision, le modèle, sa révision et la recette. La reprise explicite d’une génération en échec ne relance pas les générations valides. Une révision ou une recette différente nécessite une nouvelle génération. Le journal de qualification sert à la revue. Aucun candidat n’est activé dans le worker de production. Le chargement de Torch sous Windows LPAC demeure bloqué par l’erreur Winsock 10013 à l’import de `_overlapped`.
