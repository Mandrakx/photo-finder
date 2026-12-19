# ADR-0028 — Retrouver les autres photos après identification d’un visage

**Statut** — Proposed · 18 décembre 2026

Les décisions retenues sont consignées dans [ADR-0032](0032-face-identities.md) pour le catalogue et [ADR-0033](0033-face-matching.md) pour le rapprochement. Cette proposition reste ouverte pour la qualification des modèles, les variantes algorithmiques et les cibles du pilote.

Complément à [ADR-0008](0008-face-recognition.md) pour le premier parcours local. Les modèles et les seuils restent à qualifier. Les [originaux](0020-original-files-immutability.md) restent en lecture seule. Seuls des dérivés issus de copies isolées ou de données synthétiques servent aux essais. Les calculs et les données restent sur le poste.

## Ce qui peut faire échouer le parcours

- Le [corpus QA-001](../../qa/README.md) contient trois images géométriques et des identités fictives. Il teste les flux. La détection et les confusions exigent un jeu distinct de visages annotés.
- Le seuil cosinus publié pour SFace varie de 0,212 à 0,363 selon les jeux de [vérification OpenCV](https://docs.opencv.org/4.x/d0/dd4/tutorial_dnn_face.html). Comparer deux portraits ne suffit pas pour retrouver une personne parmi des milliers de visages, dont certains sont inconnus. Le [protocole 1:N du NIST](https://pages.nist.gov/frvt/html/frvt1N.html) distingue les fausses propositions sur inconnus des identités connues manquées.
- Le [catalogue](../../crates/catalog/migrations/0001_initial.sql) relie déjà une photo et une personne par `photo_people`. Ce couple ne dit ni quel visage a été nommé, ni si une autre zone justifie encore le lien. Une proposition ne doit jamais alimenter le [plein texte](../../crates/catalog/migrations/0010_search_keyword_exclusions.sql) ni l’[export des confirmations](../../crates/catalog/src/statements/export_annotations.sql).
- Le premier affichage après identification demande une recherche ciblée. Attendre la construction de tous les groupes anonymes ou de l’index sémantique des scènes retarderait inutilement cette interaction.

## Architecture proposée

### 1. Détecter, afficher et nommer avant la fin du calcul

Sur les trois scènes annotées de U03-K, abaisser le seuil de score YuNet CPU de 0,90 à 0,75 récupère l’officiante du mariage à 384 px, le visage au premier plan sur la plage à 384 et 512 px et le joueur de tennis à 1 024 px. À cette dernière largeur, la plage compte aussi une fausse détection supplémentaire. Le choix du seuil applicatif reste ouvert et demande une validation sur des événements indépendants, dont des scènes sans visage.

Rust prépare un aperçu orienté d’analyse, indépendant de la miniature de galerie. Le worker Python conserve ses sessions en mémoire. Commencer sur CPU avec OpenCV, YuNet, les cinq repères et l’alignement de SFace. Comparer deux résolutions compatibles avec le modèle choisi sur les mêmes groupes, y compris les photos sans première détection. La [fiche YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet) signale une plage de tailles limitée. Évaluer une seconde passe à plus haute résolution ou par tuiles avec suppression des doublons si les petits visages sont manqués. Aligner depuis le meilleur aperçu disponible.

Retourner d’abord les cadres dans le repère orienté. Distinguer « en attente », « aucun visage », « analyse incomplète » et « erreur ». Autoriser la sélection et la création d’une personne même si l’empreinte manque. Expliquer « identification enregistrée, autre portrait nécessaire » si la qualité est insuffisante. Prévoir le rattrapage des photos déjà importées, les nouveaux imports et la priorité à la photo ouverte. Afficher photos traitées/total, visages détectés, empreintes utilisables, erreurs et reprise.

Respecter le [protocole](../requirements/12-interfaces/rust-python-contract.md) de 64 Kio par trame. Séparer détection et encodage, dimensionner les lots par octets sérialisés et corréler chaque réponse par `item_id`. Tester une foule dépassant le budget. Prévoir un résultat paginé par jeton opaque si une seule détection dépasse la limite, après accord A0 sur le contrat. Aucune troncature silencieuse.

### 2. Séparer les décisions et les calculs

| Donnée | Règle de conservation |
|---|---|
| Visage | Identifiant stable, photo, révision, zone orientée, origine et qualité. Garder l’ancrage des décisions humaines. Après redétection, exiger un appariement spatial unique et réciproque sur la même révision. Si deux cadres se disputent la zone ou si le contenu change, soumettre à revue et conserver la décision initiale. |
| Personne et décisions | Réutiliser `people`. Une identité confirmée active au maximum par visage. Conserver séparément rejets par couple visage-personne, masquages et séparations. Accepter deux homonymes. |
| Photo et personne | Dans la transaction de correction, maintenir `photo_people` pour les identités confirmées, dédupliquées. Conserver les liens historiques sans zone avec leur provenance, sans créer de référence fictive. Retirer un lien uniquement quand sa dernière justification disparaît. |
| Empreintes et propositions | Données recalculables par visage, révision, poids et prétraitement. Chaque proposition indique personne, référence, score, version des seuils et révision des références. Changement de génération selon [ADR-0016](0016-model-versioning.md). |

### 3. Chercher dans les deux sens

- **Nommer un visage.** Enregistrer la décision et le travail à lancer dans la même transaction. Si besoin, encoder le visage puis rechercher dans les autres photos déjà analysées. Traiter les photos restant à encoder en arrière-plan. Afficher les premiers résultats et la couverture de l’analyse.
- **Importer une photo.** Comparer chaque nouveau visage aux portraits confirmés compatibles. Une proposition en attente ne fournit jamais une référence. Après validation explicite, retenir des exemples nets et variés par personne. Comparer une seule référence à plusieurs références diversifiées sur le jeu de calibration, en limitant le poids des rafales.
- **Décider.** Pour chaque candidat, vérifier son score contre les différentes personnes connues. Comparer les deux meilleures **identités distinctes**, appliquer seuil absolu et marge calibrés. Si une seule personne est connue, appliquer le seuil absolu calibré pour ce cas. Laisser les cas incertains sans nom. Si deux zones d’une photo semblent désigner la même personne, soumettre le conflit à revue. Afficher une liste paginée de toutes les propositions admissibles, sans plafond arbitraire de vingt résultats.
- **Corriger.** Une réattribution invalide les propositions dépendantes de l’ancienne référence et relance les personnes affectées. Vérifier la révision de la photo, de l’index, des références concurrentes et des décisions avant publication. Recalculer les résultats périmés. Tester un rejet pendant un calcul puis un redémarrage conformément à [ADR-0015](0015-background-jobs.md).

### 4. Regrouper les inconnus indépendamment

Construire des voisinages réciproques par lots. Exiger une compatibilité avec un représentant du groupe et respecter les exclusions au niveau du groupe entier. Tester A proche de B, B proche de C et A incompatible avec C. Une simple chaîne de ressemblances ne doit pas réunir les trois. Deux visages de la même photo restent séparés automatiquement, même via un autre cliché. Garder les isolés accessibles. Présenter les portraits et le nombre de photos distinctes avant de rattacher les visages sélectionnés à une personne nouvelle ou existante.

Utiliser d’abord la recherche exacte par blocs pour une personne. Pour construire les groupes à grande échelle, évaluer tôt USearch/HNSW selon [ADR-0006](0006-vector-search.md) sur un échantillon de requêtes comparé à l’exact. Éviter la matrice complète de toutes les paires. Recalculer exactement les scores des candidats, mesurer les voisins omis et l’effet sur les groupes. Conserver l’exact si le coût reste acceptable.

## Choisir sur mesures

1. **Corpus.** Réserver des copies autorisées et annotées localement. Séparer calibration et test par personne et événement, garder les rafales et doublons ensemble. Dans chaque partition, distinguer portraits de référence et photos à retrouver issues d’autres séances. Inclure inconnus absents des références, proches ressemblants, écarts d’âge, profils, faible lumière, flou, petits visages, groupes et photos sans visage. Sans corpus adapté, continuer les tests fonctionnels sur données injectées et signaler la qualité non mesurée.
2. **Qualité.** Compter les cadres attendus, trouvés et parasites par taille avec appariement un à un et intersection sur union ≥ 0,5. Mesurer la précision des suggestions, le rappel de bout en bout incluant les visages manqués, les inconnus recevant une proposition et le nombre de corrections pour 100 suggestions. Rapporter les effectifs et intervalles de confiance par personne, les fusions et les séparations abusives. Évaluer aussi le cas où une seule personne est connue.
3. **Critères proposés pour le pilote.** Viser ≥ 98 % de suggestions correctes, ≥ 80 % des occurrences connues retrouvées et ≤ 1 % des inconnus proposés. Ces cibles produit restent à discuter. Geler les seuils sur la calibration avant le test. Un petit échantillon ou l’absence de propositions ne valide pas la qualité. Si le rappel chute, distinguer les défauts de détection des erreurs de rapprochement avant de changer de modèle. Aucune confirmation autonome ni perte de décision humaine admise.
4. **Comparaison ciblée.** Si YuNet manque les groupes malgré le réglage de résolution, essayer SCRFD à encodeur constant. Si SFace confond les proches ou les âges, comparer un encodeur ArcFace à détections constantes avec l’alignement attendu par chaque modèle. Utiliser uniquement des poids disponibles et autorisés localement. Le [catalogue InsightFace](https://github.com/deepinsight/insightface/tree/master/model_zoo) distingue plusieurs couples détecteur-encodeur. Tester une variante à la fois sur les mêmes partitions. Garder le couple le plus simple qui satisfait les objectifs. Aucun second moteur requis pour livrer le premier parcours.
5. **CPU et RTX 3090.** Comparer OpenCV CPU et ONNX Runtime CUDA sur les mêmes poids, entrées et prétraitements, avec contrôle des sorties et du périphérique réellement utilisé. Tester la photo isolée puis les lots compatibles avec la forme du modèle. Mesurer décodage, transferts, inférence, écriture, mémoire RAM/VRAM et débit total. Les [copies CPU/GPU](https://onnxruntime.ai/docs/performance/tune-performance/iobinding.html) peuvent absorber le gain. Préférer le CPU à qualité et délai équivalents. Tester le repli CPU explicite si CUDA est absent ou saturé.
6. **Temps perçu.** Cible pilote proposée de 2 s au 95e centile entre confirmation et premiers résultats ou réponse vide sur index chaud, avec et sans import. Mesurer séparément la fin de la recherche. Pour une fiche déjà indexée, conserver la [cible de 150 ms](../requirements/11-non-functional/performance.md) sur 100 requêtes à chaud. Les 60 000 photos en 12 h concernent l’indexation complète. Appliquer le [protocole global](../../qa/README.md) séparément.

## Mesure exploratoire locale du 18 décembre

Sur le Core i7-10700K du poste, NumPy 2.1.3, `OPENBLAS_NUM_THREADS=1` et `MKL_NUM_THREADS=1`. Une requête par vecteur déjà en mémoire, dix passages de chauffe puis cent chronométrés. Vecteurs aléatoires normalisés de 128 composantes float32. La sélection non triée inclut le vecteur lui-même et vingt voisins.

| Vecteurs | Matrice seule | Médiane | 95e centile |
|---:|---:|---:|---:|
| 60 000 | 29,3 Mio | 2,06 ms | 2,96 ms |
| 180 000 | 87,9 Mio | 6,55 ms | 8,04 ms |
| 500 000 | 244,1 Mio | 20,35 ms | 30,84 ms |

Cet essai justifie de tester l’exact en premier pour une requête individuelle. Il exclut chargement, détection, encodage, filtres, concurrence entre personnes, regroupement et affichage. Il ne mesure ni la précision ni la vitesse de la RTX 3090.

```python
import numpy as np
from time import perf_counter_ns
rng = np.random.default_rng(42)
print(np.__version__)
for n in (60000, 180000, 500000):
    m = rng.standard_normal((n, 128), dtype=np.float32)
    m /= np.linalg.norm(m, axis=1, keepdims=True)
    times = []
    for q in m[:110].copy():
        start = perf_counter_ns()
        scores = m @ q
        top = np.argpartition(scores, -21)[-21:]
        times.append((perf_counter_ns() - start) / 1e6)
        assert scores[top].max() > 0.999
    print(n, m.nbytes/2**20, np.percentile(times[10:], [50, 95]))
```

## Décision de qualification SFace du 19 décembre 2026 (U03-CP)

Pour le premier parcours U04, retenir SFace 2021dec sur CPU comme encodeur expérimental de propositions « À vérifier ». Seule la confirmation humaine établit l’identité. Le réglage CK permet de tester ce parcours. Les mesures écartent son adoption comme réglage de qualité validé pour le pilote.

Sur les copies de calibration CK, trois identités de référence donnent quatre propositions correctes sur cinq occurrences connues et aucune proposition sur quatre vues inconnues. YuNet manque la cinquième occurrence. Avant le test, le seuil cosinus a été figé à 0,6926433019820208 et la marge entre les deux meilleures personnes à 0,509485483506866. En mono-identité, seul le seuil absolu s’applique.

| Test et références | Occurrences connues retrouvées | Propositions sur inconnus | Erreurs d’identité sur connus |
|---|---:|---:|---:|
| CL, six personnes, une référence chacune | 4/12 | 0/7 | 0 |
| CN, mêmes photos que CL, deuxième référence réservée puis retirée des requêtes dans les deux configurations | 4/11 puis 9/11 | 0/7 dans les deux cas | 0 |
| CO, quatre autres personnes à des âges différents, une puis deux références prévues par personne | 1/8 puis 1/8 | 0/8 dans les deux cas | 0 |

Sur CL, les douze connus arrivent premiers. Les huit abstentions viennent de la marge. Sur CO, toutes les requêtes ont été détectées, mais une première référence manque. Même avec la galerie enrichie, cinq connus échouent aux deux limites et deux à la seule marge. Le gain de CN se concentre sur la personne enrichie. Ces séries ne justifient pas de généraliser la cible de 80 % de rappel. Pour le démarrage avec une seule personne, CM retrouve 6/12 connus sur CL, avec zéro proposition sur 102 paires négatives réutilisant les mêmes photos.

Le témoin historique Mark Kelly est écarté au seuil CD de 0,7436547226662471. Avec le seuil CK, son score CPU de 0,720455 et sa marge de 0,531921 produiraient une fausse proposition pour Scott Kelly. Cette paire illustre le risque derrière les petits dénominateurs de CL et CO. Les mesures disponibles ne valident ni la précision cible de 98 % ni le maximum de 1 % de propositions sur inconnus.

Les décisions concordent entre OpenCV CPU et RTX 3090 à poids identiques. Pour trois visages sur une même copie Apollo, la médiane de vingt passages à chaud, du décodage à l’écriture, atteint 46,214 ms sur CPU et 24,574 ms sur CUDA, transferts inclus. Le pic de RAM mesuré séparément atteint respectivement 624,2 et 1 133,4 Mio. Après les passages, le processus CUDA occupe 325,5 Mio de mémoire GPU dédiée. Le pilote choisit le CPU en l’absence de CUDA et, avec la limite de charge de 75 %, à 90 % de charge au démarrage. Sous charge, les trois empreintes de repli reproduisent exactement le témoin CPU. Ces mesures concernent le pilote local, hors catalogue et affichage.

Pour U04.1, conserver la version des empreintes et le réglage CK lors de la comparaison exacte sur CPU. Évaluer toute recalibration sur des personnes et événements de test inédits. La recette applicative et la clôture V1 de FAC-003 restent suivies dans leurs fiches. Les protocoles, commits et noms des rapports de calibration, de test et de coût figurent sous U03 dans le [plan d’action](../action-plan/plan-action-unique.md).

### Filtre de qualité FAC-012 · U06-AB

Avec la détection YuNet à 0,90 des recettes CK et CL, mesurer la taille et la netteté sur le cadre projeté dans un aperçu de 512 px de large. Le petit côté minimal de 32 px et la variance minimale de 20 sur le cadre normalisé à 64 × 64 conservent les trois références CK et les six références CL. Toutes les requêtes détectées passent également. Les décisions SFace au seuil et à la marge CK restent identiques. La calibration retrouve 4/5 requêtes connues et le test indépendant 4/12. Aucune erreur d’identité ni proposition sur les quatre puis sept requêtes inconnues.

Conserver le filtre comme hypothèse expérimentale. Ces deux lots ne contiennent aucun cadre détecté sous les limites candidates. Avant de rendre le filtre éliminatoire, comparer les propositions sur des vues identifiées de qualité dégradée où il écarte effectivement des cadres. Toute zone reste nommable.

### Décision après dégradation contrôlée des vues CK et CL · U06-AC

Dégrader une seule photo à la fois et conserver les références et requêtes des autres photos à leur résolution initiale. À seuils CK figés, sur des vues réduites visant un petit côté annoté de 28 px dans un canevas de 512 px, le filtre exclut trois références et six requêtes détectées en calibration, puis cinq références et dix-neuf requêtes détectées au test indépendant. YuNet perd séparément deux requêtes en calibration et une référence au test. Une requête de calibration était déjà manquée sur la copie intacte. Aucune proposition gagnée ou perdue par le filtre dans ces comparaisons appariées. Avec un flou gaussien de rayon égal au trente-deuxième du petit côté annoté médian de la photo, aucune détection restante ne franchit les limites de rejet.

Conserver la taille, la netteté et la confiance comme indicateurs de qualité. Le rejet automatique à 32 px ou à une variance de 20 écarte des références sans améliorer les décisions sur ces essais. Garder les zones détectées disponibles pour le nommage et le rapprochement dès qu’une empreinte exploitable existe. Les dégradations synthétiques et la petite galerie limitent la portée de la décision.
