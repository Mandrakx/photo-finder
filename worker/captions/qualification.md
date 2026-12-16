# OBJ-008 · Qualification de SmolVLM-256M-Instruct

**SmolVLM-256M-Instruct est écarté pour OBJ-008.** Sur les sept copies, les deux consignes produisent chacune sept sorties brutes et zéro phrase française fidèle et utilisable. Aucune sortie de cette qualification ne doit alimenter la fiche ou la recherche. OBJ-008 reste ouverte pour un candidat capable de décrire le contenu en français.

Une évaluation ultérieure compare Qwen2-VL-2B aux mêmes références. [Qualification de Qwen2-VL-2B](qualification-qwen.md)

## Protocole du 16 décembre 2026

Sept copies isolées de la collection de démonstration de scikit-image couvrent six photographies et une silhouette graphique. Pour chaque copie, un lecteur a fixé avant génération un sujet et deux détails visibles. Le module enregistre l’empreinte SHA-256 qui relie ces annotations aux pixels lus. Cette sélection de convenance est trop petite pour estimer la qualité sur une photothèque. [Collection scikit-image](https://scikit-image.org/docs/stable/api/skimage.data.html)

La référence minimale construit « On voit … » à partir de la catégorie humaine seule. Elle restitue donc les sept sujets et omet par construction les quatorze détails. Son coût chronométré couvre le formatage de la phrase. La reconnaissance préalable de la catégorie ajouterait un coût et pourrait se tromper.

Le premier essai utilise une consigne en français. Après examen de ses réponses, un deuxième essai utilise une consigne en anglais demandant explicitement une réponse en français. Chaque passage traite les sept mêmes copies dans le même ordre. Le candidat reçoit les pixels RGB et la consigne correspondante, sans nom de fichier, catégorie ni autre annotation. Le décodage glouton est limité à 48 nouveaux tokens, avec une seule vue de 512 pixels sur le plus grand côté, en FP16. Le jugement humain distingue le texte produit, la langue, le sujet correctement reconnu, les détails omis et les affirmations sans support visuel. Une même description peut comporter un détail juste et une invention.

## Comparaison aux annotations

Un sujet est correct si la sortie permet de retrouver la catégorie annotée, quelle que soit sa langue. Par exemple, « cup » identifie le récipient sans reconnaître le café. Une description utilisable doit identifier le sujet dans une phrase française et éviter les affirmations sans support visuel. Une omission compte un des deux détails attendus qui manque. Les inventions sont comptées par image concernée. Le jugement porte sur les mots effectivement produits, sans traduction ni réécriture.

| Mesure sur les sept images | Phrase des catégories annotées | Consigne en français | Consigne en anglais, réponse demandée en français |
|---|---:|---:|---:|
| Sorties non vides | 7/7 | 7/7 | 7/7 |
| Sujets correctement reconnus | 7/7 | 1/7 | 4/7 |
| Phrases françaises utilisables | 7/7 | 0/7 | 0/7 |
| Détails attendus omis | 14/14 | 14/14 | 12/14 |
| Images avec une affirmation visuelle ou biographique infondée | 0/7 | 2/7 | 3/7 |

| Copie | Consigne française | Consigne anglaise |
|---|---|---|
| Astronaute | Le texte parle de la langue de la question. | Une personne est évoquée. « En française » attribue une caractéristique invérifiable. |
| Photographe | La sortie reprend la consigne. | « Photographer, camera, field. » reconnaît le sujet et le lieu extérieur. Le trépied manque. |
| Chat | La sortie reprend la consigne. | « Le cat est français » reconnaît le chat, invente sa nationalité et répète la phrase. |
| Café | Le « mélange de coquelin » est inventé. | La tasse et la soucoupe sont correctement citées en anglais. Le café et la cuillère manquent. |
| Pièces | Le modèle identifie un « dossier ». | « Coin pile » identifie des pièces et invente un empilement. Elles sont rangées à plat. |
| Cheval | Le seul mot « Horse » identifie le sujet. | Même réponse. La silhouette noire et le fond blanc sont omis. |
| Fusée | La sortie mêle une réflexion sur la vie à la consigne. | « La vieille vieille » laisse le sujet indéterminé. |

Les deux journaux donnent le texte intégral, le statut et les références par photo. [Premier passage](results.json) · [Second passage](results-english-instruction.json)

## Temps et mémoire

Qualification séquentielle par image, sur NVIDIA GeForce RTX 3090, Torch 2.8.0+cu128 et Transformers 4.57.0. Chaque temps unitaire comprend lecture de la copie locale, vérification de son empreinte, conversion RGB, prétraitement, génération et synchronisation CUDA. Le premier élément est inclus dans la moyenne. Le chargement du processeur et du modèle est chronométré séparément après la vérification des poids. L’état du cache système n’a pas été contrôlé entre les passages.

| Mesure | Consigne française | Consigne anglaise |
|---|---:|---:|
| Chargement | 18,13 s | 2,87 s |
| Sept générations | 18,72 s | 4,20 s |
| Moyenne par copie | 2,675 s | 0,600 s |
| Débit | 0,374 photo/s | 1,665 photo/s |
| Formatage seul de la phrase de référence, moyenne | 1,24 µs | 0,53 µs |
| Pic CUDA alloué pendant la génération, poids inclus | 533,5 Mio | 533,4 Mio |
| Pic CUDA réservé | 564,0 Mio | 562,0 Mio |
| Pic de mémoire résidente du processus | 1 862,8 Mio | 1 862,9 Mio |

L’extrapolation linéaire de ces seules générations à 60 000 photos donne **44,6 h** puis **10,0 h**. Le second passage contient des réponses d’un seul mot. Ces mesures sur sept petites copies locales excluent l’inventaire, les autres analyses, le catalogue, les lectures NAS et l’évaluation de bout en bout sur SSD. La cible complète de douze heures reste à qualifier suivant [le protocole de débit](../../qa/README.md).

## Licence et exécution

Le poids de HuggingFaceTB/SmolVLM-256M-Instruct est publié sous Apache-2.0. La fiche du fournisseur indique l’anglais comme langue prise en charge. La révision évaluée est d039ab0d4b9311b617e8ffec1d06c8464364aeb3. Le programme vérifie le SHA-256 du fichier de poids avant chargement et charge les fichiers locaux sans code distant. [Fiche du modèle à la révision évaluée](https://huggingface.co/HuggingFaceTB/SmolVLM-256M-Instruct/blob/d039ab0d4b9311b617e8ffec1d06c8464364aeb3/README.md)

Le processus de qualification WSL utilise un espace de noms bubblewrap hors ligne, des poids et des copies en lecture seule et une sortie JSON sur stdout. Depuis le répertoire isolé contenant les poids et les copies préparées, le runner exécute `python3 -B evaluate.py` puis `python3 -B evaluate.py --english-instruction`. Les chemins des originaux restent inaccessibles. Le chargement de Torch dans le worker Windows LPAC demeure bloqué par Winsock 10013 pendant l’import de `_overlapped`.

## États par photo

Chaque résultat associe un identifiant local, une révision du fichier, l’empreinte de la copie, le modèle, sa révision et la recette de génération. Le statut `generated` signale une sortie brute du candidat. Une exception ou une sortie vide donne `failed`, une description absente et un code expurgé. Une reprise explicite relance le seul échec ciblé. Un changement de contenu, de révision, de modèle ou de recette invalide la génération précédente. Les essais unitaires couvrent ces transitions indépendamment de Torch. L’essai conserve ces données en mémoire et les exporte en JSON pour la revue. L’intégration du catalogue et des corrections relève d’INT-015.
