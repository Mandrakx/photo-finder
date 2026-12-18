# ADR-0029 — Garder les modèles visuels chargés sur le poste Windows

**Statut** — Accepted · 18 décembre 2026 · Remplace [ADR-0003](0003-python-cuda-worker.md).

[Registre](README.md) · [Plan de recherche visuelle](../action-plan/recherche-visuelle.md) · [Originaux en lecture seule](0020-original-files-immutability.md)

## Contexte

La RTX 3090 de 24 Gio partage sa mémoire avec le bureau Windows et les autres applications. La première interaction doit rester possible pendant le chargement des modèles. Dans le [parcours actuel](../../src-tauri/src/worker.rs), `infer_preview` lance une session par aperçu et exige le CPU pour SigLIP. Les adaptateurs [SigLIP 2](../../worker/semantic/stdio_encoder.py) et [RT-DETR](../../worker/objects/stdio_detector.py) acceptent une image à la fois. Le coût d’initialisation rend cette voie ponctuelle inadaptée à un fonds de 60 000 photos.

## Décision

Rust pilote un processus Python local persistant, conserve la responsabilité du catalogue et alimente des files bornées. Charger les sessions à la demande, les réutiliser entre photos et les libérer au repos sous pression mémoire. Démarrer la galerie indépendamment. Partager le décodage orienté et produire les entrées adaptées à chaque traitement, y compris les visages selon [ADR-0028](0028-face-retrieval.md). Le worker reçoit des aperçus ou des flux. Rust seul lit les sources et écrit les résultats dans le profil applicatif.

| Travail | Chemin initial à intégrer sous Windows |
|---|---|
| Images | ONNX Runtime DirectML FP32 pour SigLIP 2 Base patch16-224 et RT-DETR R50-vd 640 × 640. Sérialiser leurs appels sur le GPU. Identifier l’adaptateur et les fournisseurs effectivement utilisés, y compris les opérations CPU. |
| Requêtes | Session texte SigLIP sur CPU, accessible pendant l’analyse des images. Calcul exact et classement en RAM sur CPU selon [ADR-0030](0030-hybrid-photo-search.md). |
| Visages | Conserver le moteur choisi par le parcours Personnes. Partager le budget et l’ordonnanceur si le moteur utilise le GPU. |
| Enrichissement | Utiliser le créneau GPU disponible après les traitements prioritaires. Charger un modèle génératif uniquement pour les demandes prévues par [ADR-0031](0031-visual-tags-captions.md). |

Faire évoluer avec A0 le [protocole](../requirements/12-interfaces/rust-python-contract.md) pour plusieurs aperçus successifs, en conservant la négociation des capacités, la limite de 64 Kio par trame JSON et la corrélation des résultats. Transporter les octets d’aperçu séparément. Préserver le parcours unitaire. Commencer avec un lot de taille 1, compatible avec les graphes actuels. Un regroupement de travaux dans la file ne change pas la forme du tenseur.

Servir les requêtes et la photo ouverte avant le prochain lot de fond. Publier chaque succès dans SQLite avec sa révision de contenu, son type d’analyse, le modèle et le prétraitement. Acquitter après validation de la transaction. Rejouer uniquement les travaux manquants ou périmés, y compris après interruption du processus. Écarter une réponse tardive visant une ancienne révision. Borner séparément les lectures NAS, les images décodées et le cache SSD. [Reprise](0015-background-jobs.md) · [Versions](0016-model-versioning.md)

## Budget et modes

Tester comme plafonds initiaux de mémoire vidéo applicative 2 Gio en consultation, 6 Gio en mode discret, 12 Gio en mode équilibré ou intensif et 18 Gio lors d’un enrichissement exclusif. Laisser au moins 4 Gio libres selon le budget local disponible rapporté par Windows. Les plafonds sont alternatifs. Mesurer l’occupation réelle de DirectML sous WDDM et les autres charges avant admission. Les compteurs de l’allocateur PyTorch couvrent ses seules allocations.

Les profils de cadence s’appliquent aux travaux admis par la [planification commune du poste](0034-background-scheduling.md). Une demande prioritaire respecte les horaires, la disponibilité des ressources et les pauses manuelles. Le mode équilibré par défaut ajuste la cadence à la latence et à la mémoire. Le mode discret espace les travaux. Le mode intensif maximise le débit soutenu. Suivre la puissance, les températures et les ralentissements si les compteurs existent. Régler la cadence dans l’application. En cas de saturation, libérer les ressources inactives et diviser par deux les lots compatibles. À une image, suspendre le traitement concerné avec reprise explicite. Si le fournisseur manque, utiliser un chemin CPU qualifié ou signaler l’indisponibilité. Garder la galerie, les annotations et FTS5 utilisables.

## Options écartées

Un démarrage par photo répète la vérification des poids et la création des sessions. Une dépendance exclusive à CUDA écarterait le chemin DirectML déjà éprouvé sur ce poste. Réexaminer CUDA, FP16, BF16 ou les lots plus grands sur des graphes compatibles si les mesures désignent l’inférence comme facteur limitant. Comparer à FP32 à qualité, charge et résolution identiques.

## Mesures exploratoires du 18 décembre 2026

Poste i7-10700K, RTX 3090 sous WDDM, pilote 621.01. Essai hors application avec les fonctions d’encodage et de détection du dépôt, huit images RGB synthétiques de 1 024 × 768 déjà en RAM, lot unitaire. Pour DirectML, ONNX Runtime 1.24.4, cinq passages de chauffe puis 100 paires. Pour la référence CPU seule, ONNX Runtime 1.23.0, deux threads internes et 30 images chronométrées.

| Opération | Observation |
|---|---:|
| Initialisation CPU SigLIP image et texte, vérification comprise, un démarrage | 7,28 s |
| SigLIP image sur CPU puis sur DirectML, essais séparés | 3,41 puis 58,88 images/s |
| RT-DETR sur DirectML | 24,42 images/s |
| Deux analyses successives à chaud | 17,26 images/s |
| Deux analyses pendant 100 recherches CPU, 123 paires | 12,83 images/s |

Les débits DirectML par modèle proviennent des temps de chaque étape de la boucle commune. Les traitements GPU ont aussi recours au CPU. Ces observations ponctuelles excluent lecture, décodage source, visages, transport Tauri, SQLite et rendu. Elles ne qualifient ni le débit complet, ni les plafonds mémoire, ni la tenue thermique.

## Validation et réexamen

Reproduire dans le worker installé la parité des classements et des régions, le démarrage à froid, la réutilisation de sessions, la priorité interactive et la reprise. Mesurer le débit soutenu, les pics RAM/VRAM, le retour au repos et les résultats sur SSD et NAS avec la galerie ouverte. Comparer les phases au [protocole QA-003](../../qa/README.md). Travaux concernés dans le [plan général](../action-plan/implementation-plan.md) — AI-007 à AI-011, INT-003, INT-015, QA-003, QA-004 et QA-011.
