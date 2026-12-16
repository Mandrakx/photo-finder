# OBJ-008 · Légendes BLIP traduites par Marian

**Sur les sept copies, quatre légendes françaises sont utilisables selon le critère de fidélité de la qualification Qwen.** Les deux étapes prennent ensemble 0,378 s par photo en moyenne sur la RTX 3090. Qwen obtient deux légendes utilisables et prend 1,445 s par photo avec la consigne courte. BLIP attribue un sujet erroné à l’image de l’astronaute et suppose ce que vise le photographe. Marian perd aussi des informations présentes dans le texte anglais. L’activation automatique reste en attente. [Sorties anglaises et françaises par image](results-blip-marian.json) · [Qualification Qwen](qualification-qwen.md)

## Fidélité des descriptions

Les trois recettes ont été évaluées sur les mêmes sept copies et les mêmes quatorze détails attendus, fixés avant l’inférence. Aucun nom de fichier, catégorie ou détail de référence n’entre dans les modèles. BLIP reçoit les pixels RGB et produit une légende anglaise. Marian reçoit cette légende. La revue porte sur la phrase française livrée. Une phrase nominale est recevable. Une affirmation incertaine suffit à écarter une phrase du compte strict.

| Mesure | Référence par catégorie humaine | Qwen, 48 tokens | Qwen, 32 tokens | BLIP + Marian |
|---|---:|---:|---:|---:|
| Sorties françaises non vides | 7/7 | 7/7 | 7/7 | 7/7 |
| Sujets reconnaissables | 7/7 | 7/7 | 7/7 | 6/7 |
| Phrases utilisables, critère strict | 7/7 | 2/7 | 2/7 | 4/7 |
| Détails attendus présents | 0/14 | 5/14 | 3/14 | 2/14 |
| Détails attendus omis | 14/14 | 9/14 | 11/14 | 12/14 |

| Copie | Légende française brute | Revue visuelle |
|---|---|---|
| Astronaute | un jeune homme en costume orange | Sujet manqué. BLIP décrit « a young man in an orange space suit » sur le portrait annoté d’une astronaute. Marian perd la fonction spatiale de la tenue. La couleur seule ne couvre pas le détail « combinaison orange ». Le casque est omis. |
| Photographe | un homme en costume prenant une photo d'un bâtiment | Le geste identifie le sujet. Le cadrage laisse la tenue exacte et la cible du photographe incertaines. Le trépied et la scène extérieure sont omis. Les deux suppositions figurent déjà dans l’anglais. |
| Chat | un chat aux yeux verts | Utilisable. Les yeux verts correspondent au détail jaune-vert crédité dans la revue Qwen. Le gros plan est omis. |
| Café | une tasse de café sur une table en bois | Utilisable. La tasse et le plateau de table veiné sont visibles. La soucoupe et la cuillère sont omises. |
| Pièces | une photo en noir et blanc d'un groupe de pièces | Utilisable. Le groupe de pièces et le rendu monochrome sont visibles. La disposition en rangées et le fond sombre sont omis. |
| Cheval | un cheval sur fond blanc | Utilisable. Le fond blanc est explicite. La silhouette, présente en anglais, disparaît en français. |
| Fusée | une fusée sur un stand | Le sujet est identifiable. L’anglais « on a stand » suggère un support. En français « sur un stand » suggère une exposition que la scène ne permet pas de confirmer. Les structures métalliques et l’éclairage au sol sont omis. |

La formulation « table en bois » est acceptée sur l’aspect visible du plateau. Un lecteur exigeant une confirmation du matériau compterait trois phrases utilisables. Le mot « stand » est écarté pour son ambiguïté. Ce jeu de sept sujets et cette revue qualitative ne permettent pas d’estimer un taux de fiabilité en photothèque.

## Débit et mémoire

| Mesure | Qwen, consigne courte | BLIP + Marian |
|---|---:|---:|
| Chargement, hors vérification des empreintes | 13,98 s | 11,31 s |
| Sept générations, première incluse | 10,11 s | 2,65 s |
| Temps moyen par photo | 1,445 s | 0,378 s |
| Temps médian par photo | 1,190 s | 0,276 s |
| Débit | 0,692 photo/s | 2,646 photos/s |
| Pic CUDA alloué pendant la génération, poids inclus | 4 354,4 Mio | 619,6 Mio |
| Pic CUDA réservé | 4 726 Mio | 654,0 Mio |
| Pic de mémoire résidente du processus | 8 371,0 Mio | 2 145,0 Mio |
| Projection de la seule génération pour 60 000 photos | 24,08 h | 6,30 h |

Les sept chronométrages unitaires de BLIP + Marian incluent la lecture locale, la vérification d’empreinte, la conversion RGB, les deux prétraitements, les deux générations, les décodages et la synchronisation CUDA. La première photo a pris 1,114 s. Les deux modèles résident simultanément sur le GPU. Les sept temps de cette observation servent à la projection linéaire. L’indexation, les autres analyses, le stockage, le réseau et les essais natifs Windows restent à mesurer pour la cible globale des douze heures.

## Révisions, licences et reproduction

- **Salesforce/blip-image-captioning-base.** La fiche à la révision `82a37760796d32b1411fe092ab5d4e227313294b` déclare BSD-3-Clause et l’anglais. [Fiche du modèle](https://huggingface.co/Salesforce/blip-image-captioning-base/blob/82a37760796d32b1411fe092ab5d4e227313294b/README.md)
- **Helsinki-NLP/opus-mt-en-fr.** La fiche à la révision `dd7f6540a7a48a7f4db59e5c0b9c42c8eea67f18` déclare Apache-2.0 et la traduction de l’anglais vers le français. [Fiche du modèle](https://huggingface.co/Helsinki-NLP/opus-mt-en-fr/blob/dd7f6540a7a48a7f4db59e5c0b9c42c8eea67f18/README.md)

La préparation télécharge uniquement les fichiers énumérés dans le manifeste auprès de ces deux révisions. Elle compare les empreintes des poids à celles publiées par Git LFS et les identifiants Git des petits fichiers à ceux des révisions. La qualification vérifie les SHA-256 de tous ces fichiers avant le chargement des modèles. Les deux poids totalisent 1 290 648 534 octets. Les classes BLIP et Marian fournies par Transformers chargent les états PyTorch avec `weights_only=True`. [Manifeste des fichiers](blip-marian-models.json) · [Script de qualification](evaluate_blip_marian.py)

Le passage emploie la RTX 3090 sous WSL2, Torch 2.8.0+cu128, Transformers 4.57.0 et FP16. Le décodage glouton est limité à 24 nouveaux tokens pour BLIP et 40 pour Marian. Aucun plafond n’a été atteint. Le tokenizer Marian utilise SentencePiece avec la configuration du modèle. La dépendance recommandée sacremoses était absente de ce runtime.

Dans le runtime bubblewrap isolé décrit pour Qwen, monter les modèles sous `/work/blip` et `/work/marian`, les sept copies sous `/work/samples` et les fichiers `evaluate.py`, `evaluate_blip_marian.py` et `blip-marian-models.json` sous `/work`, tous en lecture seule. Exécuter `python3 -B evaluate_blip_marian.py` depuis `/work`, sans réseau, avec le GPU exposé et un répertoire temporaire en mémoire. Le parent collecte le JSON. Les répertoires de photographies utilisateur restent hors des montages du processus.

Les mesures donnent un candidat plus rapide pour les essais suivants. Les erreurs visuelles et les pertes à la traduction demandent une nouvelle qualification sur des sujets indépendants avant adoption. Les essais du runtime de production Windows et de la chaîne complète restent ouverts.
