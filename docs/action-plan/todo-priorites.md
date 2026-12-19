# TODO parallèle — Visages et personnes

A0 pilote le développement sur Windows. INT-014 est livré. La file active est celle des visages. Le mode Vagues la reprend. Les modes INT-015 et Visible restent consacrés à la recherche enrichie et sont différés. Les statuts et preuves se trouvent dans le [plan](implementation-plan.md), le [registre](agent-coordination.md) et la [passation](passation.md). Seul A0 coche les résultats après revue.

## Consigne active du 17 décembre 2026

L’audit des licences et notices est en pause jusqu’à demande explicite, y compris les travaux de redistribution de SRC-001 et OBJ-001. Cette décision remplace les anciennes suites relatives aux licences. Conserver les justificatifs acquis. Les anciennes rubriques chronométrées et les suites de jalons restent des références techniques. Les actions ci-dessous priment.

## Visages et personnes

Consulter le [plan d’action détaillé](plan-visages.md) pour les recettes de chaque étape et les décisions applicables.

**Priorité Visages.** Revoir FAC-001 à partir des preuves acquises dans la galerie et la visionneuse locales. Le [plan d’implémentation parallèle](implementation-parallele.md) propose de traiter AI-011 et la reprise de l’import local sur des voies distinctes. Les intégrations de recherche enrichie suivent les jalons U07 à U10.

| Ordre | Travail | Résultat observable |
|---|---|---|
| 1 | FAC-001 puis FAC-002. Lancer AI-011 en parallèle, préparer les copies annotées. | Afficher les cadres sur une photo ouverte. Configurer les calculs lourds selon la charge ou les horaires et suivre la progression sur les anciennes photos. |
| 2 | FAC-012 en parallèle de FAC-003. | Nommer deux visages séparément et retrouver la photo par chaque nom après redémarrage. Comparer SFace sur CPU et RTX 3090 avec des inconnus et des proches. |
| 3 | FAC-004 puis FAC-005. | Calculer une empreinte par visage exploitable. Reprendre après interruption et rechercher dans les empreintes compatibles sans attendre SRC-004. |
| 4 | FAC-006-A, première recette de la vue Personnes. | Nommer un visage déclenche la recherche dans les autres photos. Afficher les candidats à vérifier, confirmer ou rejeter. Refaire le test sur un nouvel import. |
| 5 | FAC-006-B puis FAC-007. | Regrouper les inconnus sans bloquer la recherche. Choisir les visages d’un groupe et les lier à une personne existante ou à créer. |
| 6 | FAC-008 à FAC-010, FAC-011, FAC-013, INT-005 complet avec ses prérequis puis QA-007. | Fusionner, scinder et ajouter une zone. Vérifier la réanalyse, les modes d’analyse et les mesures de qualité dans l’application. |

**Recette commune sur copies isolées.** Importer une photo avec deux personnes, deux autres photos de ces personnes, un sosie ambigu et un inconnu. Nommer le premier visage, retrouver l’autre photo, vérifier que les deux témoins restent sans identité, puis nommer le second visage. Injecter séparément une proposition erronée pour tester le rejet pendant le calcul. Après reprise, vérifier les deux fiches, la photo commune unique, le rejet durable et les sources intactes. Réserver la validation de la qualité au [corpus annoté et au protocole pilote](../adr/0028-face-retrieval.md#choisir-sur-mesures). Valider chaque jalon dans un commit atomique avec ses preuves.

**Deuxième priorité après FAC-007 et la recette commune.** Suivre le [plan de recherche visuelle](recherche-visuelle.md). Les travaux Personnes qui exigent INT-004 reprennent après la recherche unifiée.

- [x] **FAC-001-A** Détecter des visages sur un aperçu orienté avec YuNet CPU et retourner cadres, scores et cinq repères par visage dans le protocole du worker.

### Reprise après FAC-001-A

- Fichiers — `worker/core/__main__.py`, `worker/faces/stdio_detector.py`, `worker/faces/test_stdio_detector.py`, registre, plan et ce TODO. Le worker reçoit les octets de l’aperçu, vérifie les poids `yunet/2023mar` par taille et SHA-256 et charge les octets vérifiés en mémoire. Les cadres sont bornés par l’image et les repères conservent leurs coordonnées, y compris au-delà du bord pour l’alignement.
- Tests — Depuis `worker`, `python -X utf8 -B -m pytest tests faces objects semantic -q -p no:cacheprovider` avec CPython 3.12.9 donne 113 succès et 2 ignorés. `python -X utf8 -B target/priorites/fac-001-a/qualify.py` avec OpenCV 4.12.0, backend `DNN_BACKEND_OPENCV` et cible `DNN_TARGET_CPU`, lance `core --stdio --yunet-preview` dans un runtime isolé. Deux cadres à 640 × 320 et 1280 × 640 sur le même montage, cinq repères par cadre, zéro visage sur l’aplat, rejet du JPEG illisible et des poids altérés. Rejeu identique, SHA-256 `5cffa38df2614209fb1cfc47ccb9b20c5e5e84f85df2caea3add37e99b4aca3c`. Noms, tailles, dates de modification, SHA-256, attributs et ACL des quatre copies identiques avant et après. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE.
- Limites — FAC-001 reste TODO. Le montage fonctionnel reprend deux fois le même portrait isolé. La qualité, le seuil provisoire de 0,90, la rotation EXIF jusqu’à l’écran, la persistance et le rattrapage restent à qualifier. Une réponse trop grande renvoie une erreur explicite. L’intégration du runtime YuNet et OpenCV dans l’application reste ouverte. Aucun original n’a été ouvert. La comparaison RTX 3090 de FAC-003 reste à faire sur GPU.
- Suite — Raccorder le runtime et l’aperçu orienté Tauri à la première analyse de la photo ouverte, tracer les cadres sélectionnables et vérifier les états dans la visionneuse. Préparer en parallèle le corpus annoté pour FAC-001 et la planification AI-011. OBJ-005 attend un seuil validé sur un lot indépendant, avant OBJ-006, OBJ-007, OBJ-008 et les parcours INT-015. Audit des licences en pause.

- [x] **FAC-001-B** Afficher et sélectionner les cadres détectés par YuNet CPU sur l’aperçu orienté de la photo ouverte. Distinguer une photo non analysée, un résultat vide et un échec.

### Reprise après FAC-001-B

- Fichiers — `src-tauri/src/worker{.rs,/faces.rs}`, `library/image_analysis.rs`, `gallery.rs`, `main.rs`, `src/face-detection.ts`, `src/components/{LibraryNavigation,PhotoViewer}.tsx`, `src/{main.tsx,index.css}`, recette `src-tauri/tests/qualify-gallery-webview.ps1` et ses supports `gallery-{webview,faces}.ps1`, plan, registre et ce TODO. Tauri transmet l’aperçu en mémoire, vérifie le backend CPU et conserve le résultat, même vide, par contenu et version via CAT-007.
- Tests — `npm run build` et `node --experimental-strip-types --test tests/*.test.mjs` (23 succès), `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --locked --manifest-path src-tauri/Cargo.toml` (46 succès, 14 ignorés), `cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`. Depuis `worker`, `python -X utf8 -B -m pytest tests faces objects semantic -q -p no:cacheprovider` (113 succès, 2 ignorés, Python 3.12). `./src-tauri/tests/qualify-gallery-webview.ps1 -RuntimeRoot target/priorites/fac-001-b/worker-runtime -FaceFixtures target/priorites/fac-001-b/fixtures` : deux passages sur Windows, profil isolé `int01493866ea9b60a461c98c31435b150822b`, OpenCV 4.12.0 CPU. Deux cadres sur un JPEG EXIF 6, sélection clavier, positions et tailles au zoom 150 %, relecture du groupe et du résultat vide au redémarrage, JPEG illisible distingué. Les trois copies conservent noms, tailles, dates, attributs, SHA-256 et ACL. Le statut V1 reste à 82/161.
- Limites — FAC-001 reste TODO. Le montage reprend le même portrait deux fois. Le seuil et la qualité sur corpus indépendant, le plein écran, la recette du rattrapage et le traitement à l’import restent ouverts. La recette utilise un runtime local isolé avec les poids vérifiés de FAC-001-A dans `yunet/model.onnx`, `worker/faces/`, OpenCV, NumPy et Pillow accessibles au Python embarqué, et ExifTool pour l’import. Aucun original n’a été ouvert. La comparaison RTX 3090 de FAC-003 reste à exécuter sur GPU.
- Suite — Reprendre FAC-001 sur des copies annotées indépendantes à deux résolutions. Préparer le rattrapage avec AI-011 et vérifier la reprise avant de cocher FAC-001. Les parcours INT-015 attendent toujours OBJ-007 puis OBJ-008. L’usage local des seuils d’OBJ-005 reste en attente.

- [x] **AI-011-A** Évaluer les plages hebdomadaires des calculs lourds à partir de l’heure locale et déterminer le prochain début de créneau.

### Reprise après AI-011-A

- Fichiers — `src-tauri/src/background_schedule.rs` et export dans `src-tauri/src/lib.rs`, plan, registre et ce TODO. A0 a travaillé en série dans `.worktrees/ai-011-a` depuis `32bb080`, réservation à 02:01 UTC, budget de 8 000 tokens, réserve à 02:50:01 UTC et fin avant 03:05:01 UTC. Le calcul du calendrier ne lit et n’écrit aucun fichier. Les essais Tauri utilisent des données isolées.
- Tests — Depuis le worktree, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target` (52 succès, 14 ignorés) et `cargo clippy --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --all-targets -- -D warnings` réussissent. Six cas natifs sur CPU avec horloge fournie vérifient les réglages invalides, minuit et le changement de semaine, les chevauchements, les minutes et la réévaluation après un saut d’horloge. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE.
- Limites — AI-011 reste ouverte. La mesure de charge, les réglages persistants, l’admission réelle entre lots, la reprise et la recette Windows sur deux traitements restent à livrer. La recette RTX 3090 est réservée à un essai GPU. Les trois parcours INT-015 restent ouverts, OBJ-007 et OBJ-008 attendent leurs prérequis, et les seuils OBJ-005 restent écartés pour l’usage local.
- Suite — Pour AI-011, implémenter la décision de faible utilisation à partir d’échantillons simulés avec seuils de reprise et de suspension, puis la combiner au calendrier. Pour FAC-001, reprendre dès qu’un lot indépendant de copies annotées est disponible. Audit des licences en pause.

- [x] **AI-011-B** Décider de l’admission des lots selon l’inactivité et la charge lissée, seule ou cumulée aux horaires hebdomadaires.

### Reprise après AI-011-B

- Fichiers — `src-tauri/src/background_policy.rs`, export dans `src-tauri/src/lib.rs`, plan, registre et ce TODO. A0 a travaillé en série dans `.worktrees/ai-011-b` depuis `3057d55`. La politique combine l’heure locale avec des mesures datées par une horloge monotone. Elle lisse sur deux échantillons, exige une durée de charge basse avant reprise et applique un seuil distinct de suspension. Le module ne lit et n’écrit aucun fichier. Aucun original n’a été ouvert.
- Tests — Depuis le worktree, avec le dossier `dist` recopié depuis la branche de départ pour la compilation Tauri, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target` (59 succès, 14 ignorés) et `cargo clippy --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --all-targets -- -D warnings` réussissent. Sept tests d’AI-011-B choisissent explicitement le backend CPU et utilisent des mesures simulées. Les décisions liées à une charge GPU simulée vérifient la logique sans lancer de recette matérielle. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE.
- Limites — AI-011 reste TODO. La collecte Windows de l’inactivité et de la charge extérieure, les réglages persistants, leur interface, l’admission réelle entre lots, les pauses et la reprise restent à livrer. La recette RTX 3090 exige une mesure matérielle et reste ouverte. FAC-001 attend des copies annotées indépendantes. Les trois parcours INT-015 restent ouverts, OBJ-007 et OBJ-008 attendent leurs prérequis, et les seuils OBJ-005 restent écartés pour l’usage local.
- Suite — Raccorder la collecte Windows de l’inactivité et de la charge CPU extérieure, puis brancher la politique avant le chargement du modèle et entre lots. Vérifier la priorité des pauses manuelles et la reprise sur deux traitements avec copies isolées. Préparer séparément la mesure RTX 3090. Audit des licences en pause.

- [x] **AI-011-C** Mesurer l’inactivité Windows et la charge CPU entre les lots, puis vérifier leur prise en compte par la politique avec le backend CPU.

### Reprise après AI-011-C

- Fichiers — `src-tauri/{Cargo.toml,src/lib.rs,src/background_usage.rs}`, plan, registre et ce TODO. Le collecteur lit les compteurs Windows pendant un intervalle de repos et transmet une mesure indisponible si le delta est invalide. A0 a travaillé en série dans `.worktrees/ai-011-c` depuis `42ac407`. Aucun accès aux photos ni écriture dans leurs dossiers.
- Tests — Depuis le worktree avec `dist` recopié depuis la branche de départ, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target` (62 succès, 15 ignorés) et `cargo clippy --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --all-targets -- -D warnings` réussissent. La recette `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --lib windows_cpu_rest_in_interactive_session -- --ignored --nocapture` réussit avec `ComputeBackend::Cpu`, une charge de 26 % sur 250 ms et 1 140,969 s d’inactivité. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE.
- Limites — AI-011 reste TODO. Le collecteur mesure la charge totale au repos de Photo Finder et du worker. Sur plusieurs groupes de processeurs, la mesure CPU reste indisponible. Le raccordement au planificateur, les réglages persistants, l’interface et la recette de pause et reprise restent à livrer. La recette RTX 3090 attend une mesure matérielle. FAC-001 attend des copies annotées indépendantes. Les seuils OBJ-005 restent écartés pour l’usage local.
- Suite — Raccorder le collecteur entre lots et la décision avant le chargement du modèle, avec réévaluation après reprise. Vérifier la priorité des pauses manuelles sur CPU, puis préparer la mesure RTX 3090. INT-015-OBJETS attend OBJ-007, INT-015-PHRASE attend OBJ-008. Audit des licences en pause.

- [x] **AI-011-D** Réévaluer les règles avant chaque lot planifié du worker et vérifier sur CPU la priorité de la pause manuelle et la reprise sans double inférence.

### Reprise après AI-011-D

- Fichiers — `src-tauri/src/background_policy.rs`, `src-tauri/src/worker/{scheduler.rs,scheduler/planning.rs,scheduler/planning/tests.rs,recovery.rs,windows.rs,scheduled_batch_test.rs}`, plan, registre et ce TODO. A0 a travaillé en série dans `.worktrees/ai-011-d` depuis `024e5083543a90a65ed6ce67c7b1d6e6e23f9fc4`. Réservation à 02:19 UTC, 12 000 tokens, réserve à 02:50:01 UTC et fin avant 03:05:01 UTC. Point de reprise à 02:25 UTC sous `target/priorites/ai-011-d/`. Aucun dossier source utilisé.
- Tests — Depuis le worktree, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target` (65 succès, 16 ignorés) et `cargo clippy --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --all-targets -- -D warnings`. Depuis le dépôt sur l’hôte Windows, `target/priorites/ai-011-d/qualify.exe --ignored --exact worker::windows::tests::scheduled_cpu_batches --nocapture` réussit avec CPython embarqué, backend synthétique `cpu` et politique `ComputeBackend::Cpu`. Deux demandes synthétiques, deux appels au worker et deux résultats uniques malgré un checkpoint refusé, une pause manuelle, la fermeture du créneau et sa réouverture. Le mode faible utilisation attend le prélèvement Windows entre les lots. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE.
- Limites — AI-011 reste TODO. Le rejeu a nécessité l’hôte Windows pour démarrer le worker. Le checkpoint de la recette est synthétique. Le déclenchement dans l’application, la décision avant le démarrage du worker et le chargement initial des modèles, l’horloge et la reprise automatique du répartiteur, les réglages persistants et le suivi visible restent ouverts. La mesure exige un repos de tous les traitements lourds locaux. Le raccordement couvre le repos du worker de cet ordonnanceur. La recette RTX 3090 attend une mesure matérielle.
- Suite — Raccorder une file persistante au répartiteur avant le chargement du modèle et planifier le prochain réveil sur le motif d’attente. Rejouer sur deux traitements avec copies isolées. INT-015-OBJETS attend OBJ-007, INT-015-PHRASE attend OBJ-008. Audit des licences en pause.

- [x] **AI-011-E** Démarrer le worker après admission du premier lot de fond et déterminer la prochaine réévaluation selon le motif d’attente.

### Reprise après AI-011-E

- Fichiers — `src-tauri/src/worker/{scheduler.rs,scheduler/planning.rs,scheduler/planning/tests.rs,scheduler/tests.rs,scheduled_batch_test.rs,transport.rs,transport/tests.rs,windows.rs}`, plan, registre et ce TODO. A0 a travaillé en série dans `.worktrees/ai-011-e` depuis `37d70a48dfc6a1ea1cafe28d04f74c172a26ce46`, réservation à 02:30 UTC, budget de 12 000 tokens, réserve à 02:50:01 UTC et fin avant 03:05:01 UTC. Le point de reprise est dans `target/priorites/ai-011-e/`.
- Tests — Depuis le worktree, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target` (67 succès, 16 ignorés) et `cargo clippy --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --all-targets -- -D warnings` réussissent. Sur l’hôte Windows, `target/priorites/ai-011-e/qualify.exe --ignored --exact worker::windows::tests::scheduled_cpu_batches --nocapture` réussit avec `ComputeBackend::Cpu` et le backend synthétique `cpu`. Zéro démarrage hors créneau et en pause manuelle, un démarrage et deux résultats uniques malgré un checkpoint refusé. Deux tests vérifient les délais de réévaluation. Aucun fichier photo ni dossier source utilisé. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE.
- Limites — AI-011 reste TODO. Le lancement du worker est différé par l’ordonnanceur et la recette vérifie des demandes synthétiques. Le répartiteur applicatif, sa file SQLite, les événements de réveil et la minuterie restent à raccorder. L’ouverture et l’inférence partagent un budget. Le contrôle périodique du calendrier est plafonné à 60 secondes et l’horloge locale doit être relue à chaque réveil. Les paramètres persistants, l’interface, la recette applicative sur deux traitements avec copies isolées et la qualification RTX 3090 restent ouverts. Le lancement du worker synthétique a requis l’hôte Windows.
- Suite — Raccorder le répartiteur à CAT-008 et à l’ouverture différée, armer le réveil selon le motif et vérifier la reprise après réouverture de la file. FAC-001 attend des copies annotées indépendantes. INT-015-OBJETS attend OBJ-007, INT-015-PHRASE attend OBJ-008. Audit des licences en pause.

- [x] **AI-011-F** Réveiller le répartiteur des lots lourds sur un événement ou à la prochaine échéance d’admission, puis relire l’heure locale.

### Reprise après AI-011-F

- Fichiers — `src-tauri/src/worker/scheduler.rs`, `scheduler/dispatch.rs`, `scheduler/dispatch/tests.rs`, `src-tauri/src/worker/scheduled_batch_test.rs`, plan, registre et ce TODO. A0 a réservé à 02:36 UTC le worktree `.worktrees/ai-011-f` depuis `bdb1c5f3622038f3683b6a90465ba7a40f1a1f30` et `target/priorites/ai-011-f/`, en série, 12 000 tokens, réserve à 02:50:01 UTC et fin avant 03:05:01 UTC.
- Tests — Depuis le worktree, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --quiet` (70 succès, 16 ignorés) et `cargo clippy --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --all-targets -- -D warnings` réussissent. Les tests ciblés couvrent l’échéance, le regroupement des notifications pendant un lot, l’attente sans sondage et l’arrêt prioritaire. Sur l’hôte Windows, `target/priorites/ai-011-f/qualify.exe --ignored --exact worker::windows::tests::scheduled_cpu_batches --nocapture` réussit avec `ComputeBackend::Cpu` et le backend synthétique `cpu`. Au second créneau, l’échéance réveille le répartiteur. Une seule session et deux publications uniques, dont un résultat représenté après refus de publication. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE. Aucun fichier photo ni dossier source utilisé.
- Limites — AI-011 reste TODO. Le répartiteur attend un consommateur applicatif de CAT-008, les événements de la photothèque et l’horloge locale de production. La recette Windows requiert l’accès en lecture au runtime synthétique de ce jalon. Les réglages persistants, leur interface et la recette applicative sur deux traitements avec copies isolées restent ouverts. La recette RTX 3090 exige un GPU et reste ouverte.
- Suite — Raccorder CAT-008 au répartiteur et à l’ouverture différée, transmettre les notifications d’ajout de travail, de changement de réglage et de disponibilité, puis vérifier la reprise après réouverture du catalogue. INT-015-OBJETS attend OBJ-007 et INT-015-PHRASE attend OBJ-008. Les usages locaux incertains restent en attente. Audit des licences en pause.

- [x] **AI-011-G** Raccorder le répartiteur à CAT-008 et reprendre le dernier lot validé à la réouverture du catalogue.

### Reprise après AI-011-G

- Fichiers — `crates/catalog/src/jobs.rs`, `src-tauri/src/library.rs`, `src-tauri/src/library/background_jobs.rs` et ses tests, plan, registre et ce TODO. Le consommateur lit les travaux de son opération, réagit à l’ajout validé et publie le lot avec sa séquence. À l’ouverture du profil, les travaux interrompus reviennent en file avec leur avancement. La pause manuelle et l’attente de source sont préservées.
- Tests — Depuis le worktree, `cargo fmt --manifest-path crates/catalog/Cargo.toml -- --check` et son équivalent Tauri, `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --quiet` (71 succès, 16 ignorés), test verrouillé hors ligne du catalogue (37 succès) et `cargo clippy --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --all-targets -- -D warnings`. La recette SQLite avec `ComputeBackend::Cpu` et traitements simulés vérifie l’échéance, le refus d’un deuxième consommateur et d’une publication périmée, les deux résultats uniques et les états conservés. Le nom, la taille, la date et l’empreinte de la copie synthétique sont préservés, sans fichier ajouté. Sur l’hôte Windows, `target/priorites/ai-011-g/qualify.exe --ignored --exact worker::windows::tests::scheduled_cpu_batches --nocapture` réussit avec le worker synthétique `cpu`, une fois le droit de lecture rétabli sur la copie du runtime. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE.
- Limites — AI-011 reste TODO. Le consommateur couvre une opération à la fois. La recette SQLite simule le calcul et le rejeu Windows du worker est distinct. Les producteurs de la photothèque, le démarrage du consommateur dans Tauri, l’horloge de production, les notifications de réglages et de retour de source et les réglages persistants avec interface restent ouverts. La recette RTX 3090 exige un GPU. Aucun original n’a été ouvert.
- Suite — Raccorder un premier producteur déjà qualifié pour l’usage local et son admission AI-011 à l’ouverture différée du worker, puis rejouer depuis l’application avec des copies isolées. INT-015-OBJETS attend OBJ-007, INT-015-PHRASE attend OBJ-008. L’usage local incertain reste en attente et l’audit des licences en pause.

- [x] **AI-011-H** Inscrire une demande YuNet CPU par révision du fichier principal et conserver son état après réouverture du profil.

### Reprise après AI-011-H

- Fichiers — `src-tauri/src/library/image_analysis.rs`, `src-tauri/src/library/background_jobs/tests.rs`, plan, registre et ce TODO. A0 a réservé `.worktrees/ai-011-h` à 02:51 UTC depuis `6805f37`, budget de 8 000 tokens, échéance à 03:00 UTC. Point de reprise à 02:55 UTC sous `target/priorites/ai-011-h/`. Réservation libérée.
- Tests — Depuis le worktree, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --quiet` (72 succès, 16 ignorés) et `cargo clippy --locked --offline --manifest-path src-tauri/Cargo.toml --target-dir ../../src-tauri/target --all-targets -- -D warnings` réussissent. La recette SQLite avec `ComputeBackend::Cpu` vérifie le refus d’une photo inconnue, la déduplication et la pause après réouverture, puis la sélection du travail pour une nouvelle révision cataloguée. Le nom, la taille, la date de modification, les permissions et l’empreinte de la copie synthétique sont préservés, sans fichier ajouté. `python -X utf8 docs/action-plan/status-v1.py` donne 82/161 DONE.
- Limites — AI-011 reste TODO. Le producteur inscrit une demande sans lancer le modèle. Le démarrage du consommateur dans Tauri, le contrôle de révision à la consommation, l’admission du worker et les réglages persistants avec interface restent ouverts. La recette RTX 3090 exige un GPU. Aucun original n’a été ouvert.
- Suite — Raccorder le consommateur YuNet CPU à l’ouverture différée du worker, vérifier la révision avant le calcul et publier via CAT-007 dans le checkpoint CAT-008. Rejouer depuis la galerie sur des copies isolées. INT-015-OBJETS attend OBJ-007, INT-015-PHRASE attend OBJ-008. Audit des licences en pause.

## Vagues parallèles

En parallèle de FAC-001, réserver AI-011 pour la [planification des calculs lourds](plan-visages.md#planification-des-calculs-lourds). Vérifier ce prérequis avant FAC-004.

Lire le [plan d’action Visages et personnes](plan-visages.md) avant l’attribution des tâches. Il décrit les étapes suivantes jusqu’à INT-005 et QA-007.

Suivre la [file Visages et personnes](#visages-et-personnes) jusqu’à FAC-007 et à la recette commune. Enchaîner avec [la recherche visuelle](recherche-visuelle.md) dans l’ordre VIS-01 à VIS-11. Recalculer les prérequis après chaque jalon. A0 coordonne les contrats et la visionneuse. Une seule qualification GPU à la fois.

**Critères de sortie.** Livrer un résultat visible testé ou une décision de modèle étayée par les mesures du [parcours Personnes](../adr/0028-face-retrieval.md) ou de la [recette visuelle](recherche-visuelle.md#critères-de-recette). Les trois PNG de QA-001 utilisent des identités simulées. Si les copies annotées manquent, consigner le blocage de la qualification et poursuivre les essais fonctionnels indépendants. Garder les tâches incomplètes ouvertes. INT-015 suit la première recherche par phrase. L’audit des licences reste en pause.

## Historique des vagues antérieures

Archives de la [revue du 17 décembre](revue-2026-12-17.md). La section Vagues parallèles ci-dessus pilote le [lanceur Claude](lancer-implementation-claude.ps1).

**Règles anti-dérive**

- Un jalon livre du code produit testé ou une décision consignée. Une mesure ou une note seule ne compte pas comme jalon si les critères de sortie sont déjà évaluables.
- Au plus deux sous-jalons par tâche et par vague. Au troisième, décider : DONE, ou BLOCKED avec la condition de reprise. On peut aussi changer de voie.
- Une évaluation se ferme sur ses critères de sortie, pas sur l’exhaustivité. Les limites mesurées passent dans la fiche et la tâche suivante en tient compte.
- Les licences restent en pause : DIST-007, notices et attributions.
- Un seul agent à la fois sur le GPU, avec le jeton noté dans la réservation.
- Sécurité limitée à la lecture seule des originaux ([ADR-0027](../adr/0027-proportionate-security.md)). N’ajouter ni contrôle d’identité, ni cas adverse, ni confinement. Si LPAC ou un contrôle existant bloque une recette, le simplifier dans le jalon concerné plutôt que le contourner par des essais répétés.
- A0 garde `src-tauri/src/lib.rs`, `main.rs`, les manifestes et verrous Cargo et npm, `contracts/` et les fichiers de suivi. Les agents livrent leur code dans leurs crates ou modules. A0 fait le raccordement Tauri.

**Critères de sortie des évaluations**

| Tâche | Adopter si | Sinon |
|---|---|---|
| OBJ-001 RT-DETR | Inférence par le worker de production sous LPAC sur des aperçus préparés par Rust (G, H, M), refus d’un résultat périmé (I), précision et rappel mesurés sur des vues difficiles (`89b644b`), mémoire et débit relevés. Les limites d’occultation sont consignées et corrigeables par OBJ-007. | BLOCKED avec le critère manquant |
| SRC-001 SigLIP 2 | Au moins 18 sur 20 requêtes françaises avec une vue pertinente au rang 1, contre 10 pour BM25 (`12c0e80`). Classements reproduits par les encodeurs ONNX sous LPAC (`9e3ae5b`). Mémoire mesurée avec la galerie ouverte (`d4031a6`). | BLOCKED avec le critère manquant |
| OBJ-008 descriptions | *Proposition à confirmer par l’utilisateur.* Au moins 70 % de phrases utilisables sur le corpus annoté, aucun objet inventé sur les témoins négatifs, au plus 0,4 s par photo sur RTX 3090. | Après deux vagues sans candidat qualifié, arrêter. A0 demande la décision D1 : phrase gabarit tirée des tags d’OBJ-006, ou retrait d’OBJ-008 des prérequis d’INT-015. |

**Voies.** Prérequis du plan obligatoires. On recalcule après chaque intégration avec `status-v1.py`.

| Voie | Séquence | Chemins principaux | GPU |
|---|---|---|---|
| 1 · Objets et scènes | Décision OBJ-001 → OBJ-002 → OBJ-003, avec OBJ-004 dès la décision. Décision SRC-001 → SRC-002 → OBJ-005, puis SRC-003 et SRC-004. Ensuite OBJ-006 → OBJ-007 → INT-015-OBJETS (A0). | `worker/objects/`, `worker/semantic/`, `crates/catalog` (résultats) | Oui |
| 2 · Descriptions | Un candidat OBJ-008 par vague, deux vagues au plus, puis décision. INT-015-PHRASE (A0) après validation. | `worker/captions/` | Quand la voie 1 le libère |
| 3 · Import | UI-010 (décodeurs et registre) et IDX-013 → IDX-008 → IDX-002 → IDX-012 → IDX-014 → INT-001 → INT-002 et INT-008 | `crates/indexer/`, `crates/source-access/`, `src/` | Non |
| 4 · Catalogue et exploitation | DIST-001 → DIST-002, DIST-003, DIST-004 → DIST-006, IDX-015 → IDX-016, CAT-010 après IDX-015 et SRC-004 | `crates/catalog/`, `crates/catalog-storage/`, `worker/` (embarquement) | Non |
| Réserve | GEO-001 → GEO-005 et GEO-007. FAC-001 → FAC-002 → FAC-011 et FAC-012. QA-002 dès IDX-008. | `crates/geo/`, `worker/faces/`, `qa/` | FAC seulement |

**Vagues prévues**

| Vague | A0 | Agents en parallèle (au plus 4) |
|---|---|---|
| 0 | Décision OBJ-001 et SRC-001 selon les critères. Un commit de décision par tâche, avec la fiche, le statut et les compteurs. | Lancer la vague 1 dans la même session dès les décisions prises. |
| 1 | Raccordement Tauri de DIST-001 et DIST-003 | OBJ-002 + OBJ-004 · OBJ-008 candidat 1 · UI-010 + IDX-013 · DIST-001 + DIST-003 (côté crates) |
| 2 | Raccordement UI-010 et IDX-002. Intégration d’OBJ-003. | OBJ-003 puis SRC-002 · OBJ-008 candidat 2 ou décision · IDX-008 + IDX-002 · DIST-002 + DIST-004 |
| 3 | INT-015-OBJETS dès OBJ-007 | OBJ-005 → OBJ-006 → OBJ-007 · réserve GEO-001 · IDX-012 → IDX-014 · DIST-006 + IDX-015 |
| 4 | INT-001, puis INT-015-PHRASE et INT-015 selon D1 | INT-002 · INT-008 · QA-002 · CAT-010 ou FAC-001 |

Ensuite, poursuivre la V1 dans l’ordre de `status-v1.py`, en gardant quatre voies actives tant qu’il reste des tâches prêtes.

## Reprise après la galerie locale

Les quatre premiers parcours sont validés. La [recette HEIC et cache](implementation-plan.md#idx-007) a affiché les 394 images de contrôle, panorama inclus. Conserver cette recette lors des changements de rendu. L’indexation des métadonnées et les annotations personnelles sont déjà intégrées.

**Après la recette Personnes.** Commencer par une recherche sans tag dans INT-014, puis suivre les étapes du [plan visuel](recherche-visuelle.md) pour enrichir les fiches.

| Travail | Séquence | Condition de passage à l’interface |
|---|---|---|
| Objets | OBJ-001 → OBJ-002 → OBJ-003, avec OBJ-004 dès OBJ-001 | Valider détection, régions, scores et catégories françaises. |
| Scènes | SRC-001 → SRC-002 → OBJ-005 | Vérifier les libellés sur un corpus indépendant et l’invalidation après changement de contenu. |
| Tags | OBJ-003 + OBJ-004 + OBJ-005 → OBJ-006 → OBJ-007 | Dédupliquer et conserver rejets et corrections après réanalyse. |
| Descriptions | OBJ-007 → OBJ-008 | Produire une description de scène par IA locale. Vérifier son indexation et la priorité des corrections. |

Le mode `Visible` reprend dès qu’un parcours est prêt. Tant que les prérequis manquent, il peut s’arrêter avec `A_REPRENDRE`. Les évaluations techniques ne cochent aucune case d’interface.

## File de travail INT-015

1. **Prérequis de la recherche.** SRC-001 et OBJ-001 sont adoptés pour l’usage local. Reprendre [VIS-01 à VIS-04](recherche-visuelle.md) après le premier parcours Personnes. Vérifier la réutilisation des sessions, l’indexation progressive et la recherche sans tag.
2. **Sujets et scènes.** Réutiliser les régions et les vecteurs publiés. Reprendre les [mesures de scènes](../../worker/semantic/evaluation.md) sur des copies indépendantes avec le vocabulaire élargi.
3. **OBJ-002/003/004 et SRC-002/OBJ-005.** Après adoption des modèles concernés, produire régions, scores et libellés français. Vérifier l’invalidation après changement de contenu. Fusionner les libellés dans OBJ-006, conserver les rejets et corrections dans OBJ-007. Livrer INT-015-OBJETS dès que son parcours fonctionne dans Tauri.
4. **OBJ-008 · Descriptions.** Après OBJ-007, qualifier le module IA local, produire une description de scène à partir de l’aperçu et vérifier sa publication. Le gabarit sert de repli. SRC-010 et SRC-011 raccordent ensuite le rapprochement par paraphrase et le classement fusionné. [Critères](../adr/0035-scene-descriptions-in-search.md)
5. **INT-015 · Recherche combinée.** Rejouer « ete sable » avec le filtre exact « plage » et un témoin qui mentionne « plage » seulement dans sa description. Vérifier corrections, rejets et résultats après réanalyse et redémarrage.

La première session vérifie les worktrees et les preuves existantes, puis reprend le premier jalon visuel ouvert dont les prérequis sont satisfaits. Chaque session valide un jalon et laisse son SHA, ses tests et sa suite. En cas de blocage, choisir une opération dont les prérequis sont satisfaits. Si le budget est épuisé ou si aucun jalon réalisable ne subsiste, documenter le point de reprise.

## Parcours visibles

- [x] **INT-014-GRILLE** Importer deux images distinctes et les reconnaître dans la grille, puis dans les résultats filtrés. Relier les identifiants aux miniatures orientées via IDX-006 et UI-004. Tester le défilement, une source indisponible et une image illisible sans mélanger les vignettes.
- [x] **INT-014-VUE** Après GRILLE, ouvrir la sélection au clic et au clavier, voir un aperçu agrandi, naviguer puis revenir au même résultat avec le focus restauré. Vérifier la correspondance entre l’image, le nom, l’appareil et les mots-clés dans UI-005 et UI-006.
- [x] **INT-014-TAGS** Dans la fiche, ajouter « Rivière », retrouver la photo par « riviere » et par filtre exact, puis retirer le tag. Vérifier que le mot-clé IPTC « Été » reste intact et distinct des ajouts personnels (ANN-002, SRC-006).
- [x] **INT-014-TEXTE** Saisir « Promenade sur le sable », retrouver la fiche par « ete sable », modifier la phrase et vérifier que l’ancien terme disparaît. Conserver les champs importés et les ajouts personnels séparés (ANN-001, SRC-006).
- [ ] **INT-015-OBJETS** Dès OBJ-007 validé, afficher les tags automatiques et leur origine, filtrer par objet, corriger ou rejeter une proposition et vérifier les résultats après réanalyse.
- [ ] **INT-015-PHRASE** Dès OBJ-008 validé, afficher la description française de la scène produite par le module IA local, la retrouver en plein texte, la corriger et préserver cette correction. En cas d’échec, afficher l’état et garder les autres champs consultables.
- [ ] **INT-015** Après les deux parcours IA et tous les prérequis du plan, déclencher les analyses à l’import et depuis les fiches existantes. Actualiser les résultats à chaque publication. Vérifier le scénario combiné « ete sable » et filtre exact « plage » avec un témoin négatif, sans doublon. Rejouer après redémarrage et clôturer la fiche du plan sur preuves.

**Réalisation.** A0 réserve le premier parcours réalisable et son raccordement. Répartir si utile le flux de données côté Rust, les contrôles React et la recette WebView2 sur des fichiers distincts. Pour les images, utiliser une lecture autorisée par identifiant et des aperçus bornés en mémoire. Aucun chemin source dans la vue. Pour les annotations, écrire uniquement au catalogue et vérifier l’index immédiatement et après redémarrage. La description standard suit les tags actifs. Une simulation seule ne qualifie aucun modèle.

**Validation.** Étendre la [recette galerie](../../src-tauri/tests/qualify-gallery-webview.ps1) ou reproduire le geste dans Tauri sur copies isolées. Consigner le geste, le résultat observé, les tests et la comparaison des sources. En cas de blocage, laisser la case ouverte, préciser le prérequis manquant et passer au prochain parcours indépendant. Si aucun n’est prêt, arrêter avec le point de reprise. Réserver les travaux techniques autonomes des modèles au mode explicite `-Objectif INT-015`.

### Reprise après INT-014-TEXTE

- Fichiers — Réservation à 08:22 UTC sur `139a455`. Worktrees `visible-text-engine` (catalogue, Library et tests), `visible-text-ui` (fiche et visionneuse React) et `visible-text-qa` (recette galerie), 16 000 tokens chacun jusqu’à 08:55 UTC. A0 a intégré l’IPC Tauri, le client, le test de cache, la sonde d’intégrité et ce suivi sur main, avec 25 000 tokens jusqu’à 09:15 UTC. Trois agents terminés et réservations libérées à 08:31 UTC.
- Tests — Point de reprise à 08:29 UTC. `npm run build`, 26 tests Node, `cargo test --locked` (33 tests catalogue et 35 Tauri), rustfmt et Clippy strict réussis. `python -X utf8 -B -m qa.qualify_import_access --tree db2ac0017d66a0438913f8b64cbd8da42acfa188 <déploiement-idx005>` a observé zéro demande de mutation pendant l’import, l’affichage et les éditions. À 08:31 UTC, `./src-tauri/tests/qualify-gallery-webview.ps1 -RuntimeRoot <worker-runtime qualifié>` a réussi sur le profil neuf `int014ccf20bdc5de34fd89b9cf003a1ba59ea`. Saisir « Promenade sur le sable » a rendu balise.jpg seule pour « ete sable », parmi deux fiches pour « ete ». Enregistrer « Balade près du phare » a vidé la recherche active. Après redémarrage et retrait du tag personnel « Rivière », « ete phare » et la phrase corrigée retrouvaient balise.jpg, « sable » donnait zéro résultat et le mot-clé importé « Été » restait présent. Les instantanés des 61 copies synthétiques concordaient pour les noms, empreintes, dates de modification, attributs et ACL.
- Limites — Qualification locale sous Windows. Le premier essai avait perdu le focus clavier de la visionneuse au redémarrage. Le rejeu complet a passé ce contrôle. Cinq tests Cargo spécialisés sont ignorés dans la suite standard.
- Suite — INT-015-OBJETS dès validation d’OBJ-007. À la prochaine reprise, vérifier ce prérequis, puis OBJ-008 pour le parcours indépendant INT-015-PHRASE.

### Reprise après INT-014-TAGS

- Fichiers — Réservés à 08:12 UTC sur `fa224bb`, les trois worktrees `visible-tags-engine` (catalogue, Library et tests), `visible-tags-ui` (fiche, visionneuse et métadonnées) et `visible-tags-qa` (recette galerie) avaient chacun 16 000 tokens jusqu’à 08:50 UTC. A0 a intégré l’IPC Tauri, le client, le cache de fiches et son test, la sonde d’intégrité et cette reprise sur main (25 000 tokens, réserve globale à 10:15:57 UTC). Interventions terminées et réservations libérées à 08:20 UTC.
- Tests — `./src-tauri/tests/qualify-gallery-webview.ps1 -RuntimeRoot <worker-runtime qualifié>` a réussi sur le profil neuf `int014519b17860b6a416cba45ef92e5d23dd9`, puis après redémarrage. Ajouter « Rivière » à balise.jpg a donné une seule photo pour « riviere » et le filtre exact « Rivière », zéro pour le préfixe exact « Riviè ». Retirer le tag sous filtre actif a vidé les résultats immédiatement. Le filtre exact IPTC « Été » retrouvait encore balise.jpg et le texte « ete » retrouvait aussi la photo témoin. Noms, empreintes, dates, attributs et ACL des copies identiques. `python -X utf8 -B -m qa.qualify_import_access --tree 72f235ac543d157c924b9573d14b83a399dc6385 <déploiement-idx005>` a observé zéro demande de mutation pendant import, affichage, ajout et retrait. `npm run build`, 26 tests Node, `cargo test --locked` (33 tests catalogue, 34 Tauri), rustfmt et Clippy strict réussis.
- Limites — Essais sur données synthétiques locales Windows. Cinq tests Cargo spécialisés ignorés dans la suite standard. Une révision obsolète ou une destination dont l’identité ne peut être vérifiée bloque l’écriture.
- Suite — INT-014-TEXTE. Saisir « Promenade sur le sable » dans la fiche avec « Été », rechercher « ete sable », modifier la phrase et vérifier que l’ancien terme disparaît.

### Reprise après INT-014-VUE

- Fichiers — A0 depuis `109730f`, réservation à 07:55 UTC. Moteur (14 000 tokens), interface et recette (16 000 chacun) dans `visible-view-engine`, `visible-view-ui` et `visible-view-qa`, échéance 08:16 UTC. Indexeur et tests de décodage, Library et tests, IPC galerie, visionneuse React, chargeur d’images partagé et test, CSS, sonde Windows, scripts galerie et deux JPEG synthétiques. A0 a intégré les trois lots sur main et libéré les réservations après la recette à 08:09 UTC.
- Tests — À 08:02 UTC, `npm run build`, 26 tests Node, 17 tests de l’indexeur, 33 tests Tauri actifs, rustfmt et Clippy strict réussis. `python -X utf8 -B -m qa.qualify_import_access --tree cfbc36402ef8792e5a99fc26ee209bbce4fa4889 <déploiement-idx005>` a vérifié miniature et aperçu, zéro demande de mutation et état source identique. À 08:09 UTC, `./src-tauri/tests/qualify-gallery-webview.ps1 -RuntimeRoot <worker-runtime qualifié>` a réussi sur le profil neuf `int0147d9e3ed3a70d4762bf295469987e0980`, puis après redémarrage. Rechercher « vision », ouvrir par le bouton puis par O, naviguer dans les deux sens et fermer par Échap ou Fermer a rendu le focus à la tuile affichée. La mire fine du paysage et les couleurs du portrait EXIF 6 concordaient avec le nom et les champs extraits de chaque fiche (Azur 17 / Prairie, Prisme 42 / Vitrail). Les 61 tuiles et les contrôles de source indisponible passent. Noms, empreintes, dates de modification, attributs et ACL des copies identiques.
- Limites — Grand côté de l’aperçu borné à 1 600 px en mémoire. La recette attend les deux noms après le chargement asynchrone et identifie le bouton réellement focalisé dans la grille Windows. Les cinq tests Cargo réservés à des déploiements spécialisés sont ignorés par la suite standard.
- Suite — INT-014-TAGS. Dans la fiche synthétique contenant « Été », ajouter « Rivière », vérifier « riviere » et le filtre exact, puis retirer le tag et contrôler le mot-clé importé.

## Lancement et reprise

Avec le [lanceur long](lancement-long.md), les dates UTC données par la mission priment sur les horaires indicatifs des phases ci-dessous. Le mode Visible suit uniquement les parcours ci-dessus. Le mode explicite V1 permet de poursuivre les autres travaux accessibles après les priorités. Le mode INT-015 se limite à la recherche enrichie et ses dépendances. Dans tous les cas, A0 supervise au plus trois agents, clôt les interventions avant de passer la main et garde la responsabilité exclusive du commit local.

Pour chaque contexte neuf, choisir un jalon testable dont l’identifiant reprend celui du plan, éventuellement suivi d’un suffixe unique. Cocher la ligne existante du parcours après validation, sans la dupliquer. Pour un autre objectif, ajouter si nécessaire une ligne de la forme `- [x] **OBJ-001-A** description` dans « Jalons de reprise ». Ajouter sous `### Reprise après OBJ-001-A` les quatre lignes `- Fichiers — …`, `- Tests — …`, `- Limites — …`, `- Suite — …` en remplaçant l’exemple par le vrai jalon et les preuves. Inclure la case et les notes dans le commit du jalon. Indiquer son SHA complet dans le rapport final. Un sous-jalon validé peut laisser ouverte la tâche parente.

La commande historique `lancer-priorites.ps1` reste disponible pour une session unique bornée à 45 minutes de travail et 5 minutes de marge. Les deux modes conservent les originaux en lecture seule et les publications locales.

## Commits atomiques et reprise

- Découper chaque tâche en jalons vérifiables avant de déléguer. Dès qu’un jalon passe ses contrôles, créer un commit local portant l’identifiant de la tâche et l’effet obtenu. Inclure ensemble le changement et ses tests. Isoler les changements indépendants, même pour une même tâche.
- Dans le worktree concerné, vérifier `git status --short`, sélectionner explicitement les chemins ou les portions du jalon, puis relire `git diff --cached` et exécuter `git diff --cached --check`. Préserver les modifications et l’index des autres contributeurs. Éviter les ajouts globaux.
- Après le commit, relever `git show -1 --stat --oneline` et indiquer dans le rapport le SHA, la branche, les tests et la suite. A0 vérifie le contenu et l’intégration sur la branche cible, enregistre le SHA intégré s’il diffère et coche uniquement après revue. Si le commit échoue, garder le travail en attente et documenter le motif.
- Toutes les dix minutes, consigner aussi les travaux incomplets et les fichiers à reprendre. Après une coupure, comparer ces notes à Git et aux réservations avant toute réattribution. Ne jamais intégrer automatiquement un worktree interrompu.

## Préparation par A0 · minutes 0 à 5

- [x] Lire [AGENTS.md](../../AGENTS.md), les [règles de coordination](agent-coordination.md), les [dépendances](dependencies.md) et les exigences et ADR des tâches retenues. Vérifier `git status --short --branch`, `git worktree list --porcelain` et `python -X utf8 docs/action-plan/status-v1.py`. Comparer les réservations actives, les commits et les preuves avant de relancer une tâche.
- [x] Préserver les modifications existantes. A0 consulte le plan du répertoire principal, y compris les mises à jour locales absentes des worktrees. Transmettre à chaque agent ses critères à jour. Réutiliser la branche de sa tâche si elle existe. À défaut, créer `task/<id>` dans `.worktrees/<id>` depuis le commit intégré, en minuscules. Aucun worktree dans une photothèque.
- [x] A0 lance explicitement jusqu’à trois sous-agents simultanés, un par tâche et par worktree, avec le même modèle et le même effort. Si la délégation est indisponible, traiter les tâches prêtes dans l’ordre du premier parcours. Inscrire avant lancement les chemins, la base Git, le budget et la fin UTC. M vaut 6 minutes et 6 000 tokens, L 10 minutes et 10 000 tokens, revue 4 minutes et 5 000 tokens. Contrôler les échéances au moins chaque minute. Aucun agent ne sous-délègue.
- [x] A0 garde la main sur les manifestes, verrous, migrations, contrats, points d’entrée et le suivi. Décider les signatures et enregistrer les modules nécessaires avant les travaux concurrents. Si deux tâches exigent le même fichier, réserver les modifications successivement. Préparer les dépendances disponibles localement et les jeux synthétiques. Réserver le GPU à une seule évaluation à la fois.

## Première répartition · minutes 5 à 25

| Agent et tâche | Fichiers à réserver dans son worktree | Résultat pour la revue |
|---|---|---|
| A2 · IDX-005 · M | `crates/indexer/src/metadata.rs`, `crates/indexer/tests/metadata.rs` | Métadonnées normalisées et provenance |
| Deuxième agent A2 · IDX-006 · M | `crates/indexer/src/decode.rs`, `crates/indexer/tests/decode.rs` | Aperçus orientés et erreurs par fichier |
| A3 · AI-004 · L | `src-tauri/src/worker/`, tests de transport Rust et `worker/core/stdio.py` | Requêtes et réponses corrélées sous LPAC |

Les chemins proposés pour les nouveaux modules sont à confirmer contre le code. Le confinement de SEC-006 a été validé dans `cd170e9`. Réutiliser le lanceur. Chaque outil externe reçoit uniquement un flux autorisé ou une copie applicative isolée. Vérifier la disponibilité et le confinement d’ExifTool avant son usage. Si le binaire manque, tester la normalisation sur des sorties synthétiques et consigner la recette encore à faire.

- [x] **IDX-005** — Lire EXIF, IPTC et XMP. Conserver date, décalage disponible, date de secours signalée, appareil, objectif, exposition, orientation, GPS et mots-clés. Vérifier absence de GPS, accents, valeurs illisibles et doublons de mots-clés. Un champ invalide laisse les autres consultables.
- [x] **IDX-006** — Décoder JPEG, PNG, WebP et TIFF depuis une lecture autorisée. Borner les allocations, appliquer l’orientation une fois et vérifier dimensions et pixels sur des images asymétriques. Traiter un fichier tronqué entre deux images valides.
- [x] **AI-004** — Confirmer la négociation V1, corréler les identifiants simultanés, borner les trames à 64 Kio et gérer annulation, rupture, délai et réponse périmée. Rejouer les tests de protocole et la qualification Windows. Vérifier qu’aucun chemin original ne transite.

## Première recherche · minutes 25 à 55

Recalculer la file après chaque intégration. Commencer une tâche prête aussitôt qu’un créneau et ses fichiers se libèrent. Les périodes proposées peuvent se chevaucher.

- [x] **A2 · IDX-011** après IDX-005, IDX-010 et CAT-008. Réserver l’indexeur incrémental et ses tests. Publier par lots, distinguer création, modification et déplacement. Préserver les annotations et la distinction entre copies. Au second passage identique, mesurer zéro nouveau décodage ou calcul IA. Interrompre un lot et reprendre au dernier lot validé.
- [x] **A3 · AI-008** après AI-004, AI-006 et AI-007. Réserver les lots dans `worker/core/`. Tester lot vide, lot partiel, élément en échec et ordre des résultats. Vérifier le lien entre fiche, révision, modèle et sortie.
- [x] **A0 · INT-014** dès validation d’IDX-011 et IDX-006, avec SRC-006, ANN-002, UI-008 et UI-006. Réserver les raccordements Tauri, le catalogue et la galerie. Sélectionner une source locale vérifiée, alimenter les fiches par lots, interroger FTS5 et filtrer par mot-clé exact. Garder la galerie utilisable pendant l’import.
- [x] **Recette INT-014** — Importer une image synthétique avec un appareil connu et le mot-clé IPTC « Été ». Retrouver la fiche par nom, appareil et saisie « ete ». Ouvrir la fiche, redémarrer puis répéter. Vérifier la saisie vide, la ponctuation, la pagination et l’absence de doublons. Raccorder le benchmark précoce dès que les résultats sont consultables, selon [QA-003](implementation-plan.md#qa-003).

## Enrichissement en parallèle · dès AI-008, objectif minutes 35 à 80

Trois files indépendantes partagent les places libérées. Leurs tâches restent soumises aux prérequis du plan. A0 réserve un seul auteur pour chaque registre de modèles et chaque zone partagée.

- [ ] **A6 · objets** — OBJ-001 avec QA-001, évaluer RT-DETR sur corpus annoté et mesurer précision, mémoire et débit. Après adoption, OBJ-002 détecte plusieurs objets, puis OBJ-003 conserve régions et scores avec CAT-007. OBJ-004 traduit les catégories dès OBJ-001 si les fichiers sont libres. Réserver `worker/objects/` et `crates/objects/`.
- [ ] **A4 puis A6 · scènes** — SRC-001 avec QA-001, évaluer SigLIP 2. SRC-002 avec CAT-007 encode par révision. OBJ-005 classe les scènes. Séparer les fichiers de classification de ceux du détecteur. Réserver `worker/semantic/` et les tests associés.
- [ ] **A6 · descriptions** — OBJ-008 avec CAT-007 et QA-001. Évaluer une phrase française par photo selon [ADR-0025](../adr/0025-local-captions.md). Mesurer omissions, inventions, coût et mémoire. Conserver provenance et version. Une panne laisse les autres champs consultables. Réserver un module de description dédié.
- [x] **A3 · disponibilité** — Dès qu’une place se libère, AI-009 sert la recherche entre deux lots. AI-010 avec CAT-008 réduit le lot après saturation GPU et suspend après échecs bornés. Tester la reprise sans double publication. Ces deux tâches peuvent avancer pendant l’attente de poids ou du GPU.
- [ ] **A6 · OBJ-006 puis OBJ-007** après OBJ-003, OBJ-004 et OBJ-005. Fusionner les libellés français admissibles par photo, dédupliquer sans perdre les régions et conserver les rejets et corrections au changement de modèle.
- **Référence pour la case INT-015 ci-dessus** après INT-014, OBJ-007, OBJ-008, AI-009, AI-010 et SEC-007. Publier les textes et tags actifs dans la même transaction que la fiche. Écarter les anciennes révisions. Vérifier la recherche « ete sable » avec le filtre exact « plage » et un témoin qui mentionne seulement « plage » dans sa description. Corriger la phrase et rejeter le tag, réanalyser puis vérifier les résultats et les annotations personnelles.

## Contrôles et passation · après chaque lot et pendant les 10 dernières minutes

- [x] Lancer les contrôles du périmètre modifié depuis son worktree. Pour Rust, utiliser `cargo fmt --manifest-path crates/indexer/Cargo.toml --check`, `cargo test --locked --manifest-path crates/indexer/Cargo.toml` et `cargo clippy --locked --manifest-path crates/indexer/Cargo.toml --all-targets -- -D warnings`. Adapter le manifeste au catalogue ou à Tauri. Pour le worker, suivre [la recette Windows et les tests Python](../../worker/README.md). Pour la galerie, exécuter `npm run build` et les tests TypeScript associés de la CI.
- [x] Employer des données synthétiques ou copies isolées. Comparer noms, empreintes, dates de modification et droits, contrôler les tentatives d’écriture sur les sources. Bloquer toute destination incertaine. Consigner chaque commande, résultat, limite et commit. Une preuve partielle reste en revue ou bloquée.
- [x] A0 examine les différences, intègre localement les commits validés un par un et vérifie les régressions. Actualiser le plan, les preuves, le registre, les compteurs et les cases de ce document. Rejouer `python -X utf8 docs/action-plan/status-v1.py` et `git diff --check`. Conserver les changements tiers.
- [x] Après deux essais infructueux sur un obstacle, consigner le motif et la condition de reprise, libérer la réservation et choisir une autre tâche prête. En cas de refus d’autorisation, respecter la décision et poursuivre le travail permis. Ne jamais valider un lot sur expiration.
- [x] À l’heure de clôture, terminer les revues en cours et réserver le temps restant à la passation. Consigner dans [passation.md](passation.md) les branches, worktrees, preuves, tâches partielles et prochaines commandes. Rendre un bilan court avec le parcours réellement utilisable et les blocages restants.

## Jalons de reprise

- [x] **INT-014-SUIVI** Relire les dossiers indexés et afficher la progression et les tailles dans Dossiers.

### Reprise après INT-014-SUIVI

- Fichiers — Réconciliation de l’indexeur, lecture de la taille SQLite, commandes Tauri de l’arbre et panneau React de suivi.
- Tests — Tests Rust du périmètre et de la progression, comparaison des chemins Windows accentués, tests TypeScript et recette WebView2 de l’arbre sur copies synthétiques.
- Limites — Le débit est une moyenne depuis le démarrage. La taille des originaux est la somme des tailles connues du catalogue. La taille de l’index couvre SQLite, son WAL et son journal. Les miniatures relèvent du cache séparé. Le suivi du dernier passage reste disponible pendant la session de l’application.
- Suite — Raccorder le suivi à la gestion durable des tâches lorsque INT-003 est repris.

- [x] **INT-014-DOSSIERS** Consulter l’arbre des sources locales et indexer la sélection avec des cases à trois états.

### Reprise après INT-014-DOSSIERS

- Fichiers — Inventaire sélectif, IPC Tauri des dossiers, navigation React et recette WebView2.
- Tests — Compilation web, tests des cases à trois états, import sélectif Rust et recette Windows sur copies synthétiques. Une branche exclue reste vide, la racine et la photo incluse restent consultables après redémarrage. Les empreintes et attributs de la source synthétique concordent.
- Limites — Arbre des racines locales. Les fiches et les compteurs viennent du catalogue et les choix de cases appartiennent à la session. Le suivi complet des tâches en arrière-plan relève d’INT-003.
- Suite — Poursuivre les réglages persistants et le suivi des imports INT-001 et INT-003.

- [x] **OBJ-001-B** Mesurer les erreurs et les ressources de RT-DETR sur cinq scènes indépendantes et trois variantes occultées sous Windows LPAC sur CPU.

### Reprise après OBJ-001-B

- Fichiers — A0 en série depuis `9fb68c3`, dans le worktree `obj-001-b`. Sous `worker/objects/`, sonde indépendante, évaluateur natif partagé, résultats CPU par vue, test de recalcul et recette. Réservation du registre et de ce suivi, budget de 12 000 tokens jusqu’à 14:00 UTC, libérée après vérification.
- Tests — Deux passages de `qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture`. Le témoin reproduit 32/32 régions sur 20 vues. Le corpus indépendant donne 14 appariements, trois faux positifs et zéro omission sur huit vues, dont deux témoins négatifs vides. Débit de 1,30 image/s, pic résident de 415 715 328 octets. Quatre tests réussis avec `python -X utf8 -B -m unittest discover -s worker/objects -v`. Noms, empreintes, dates de modification, attributs et ACL des copies identiques.
- Limites — OBJ-001 reste en REVIEW. Les trois scènes positives représentent une seule catégorie annotée, les trois variantes réutilisent ces instances. Mesure CPU sur un hôte. Le worker standard interrogé par `hello` annonce zéro modèle. Sources photo préservées.
- Suite — Rejouer ces huit vues avec DirectML, comparer les boîtes et les coûts au CPU, puis qualifier le raccordement RT-DETR au worker de production avant adoption.

- [x] **OBJ-001-C** Comparer RT-DETR sous Windows LPAC DirectML au témoin CPU sur les huit vues indépendantes.

### Reprise après OBJ-001-C

- Fichiers — A0 en série depuis `5afe046`, worktree `obj-001-c`. Résultats DirectML, recette et test de comparaison sous `worker/objects/`, registre et suivi A0. Réservation de 8 000 tokens jusqu’à 14:15 UTC libérée.
- Tests — `qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture` réussi. Les 25 régions correspondent au CPU, dont 14 vrais positifs, 3 faux positifs et 8 régions hors périmètre. Zéro omission. DirectML atteint 18,04 images/s contre 1,30 sur CPU. Pic résident de 486 215 680 octets contre 415 715 328. Les cinq tests de `python -X utf8 -B -m unittest discover -s worker/objects -v` réussissent. Intégrité des cinq copies vérifiée, aucun original ouvert.
- Limites — OBJ-001 reste en REVIEW. Une seule catégorie positive annotée, trois variantes masquées corrélées et une mesure par vue. La sonde LPAC utilise DirectML avec CPU disponible. Le worker de production ne déclare encore aucun modèle.
- Suite — Qualifier RT-DETR via la négociation et l’inférence par lot du worker de production sur des dérivés isolés, avec contrôle du graphe et du fournisseur, avant de décider de l’adoption locale.

- [x] **OBJ-001-D** Reproduire les 25 régions indépendantes de RT-DETR par un lot du transport Rust/Python sous Windows LPAC.

### Reprise après OBJ-001-D

- Fichiers — A0 en série sur `d9b41f3`, worktree `obj-001-d`, réservation de 13:50 à 14:25 UTC (12 000 tokens) libérée après contrôle. Test dans `src-tauri/src/worker/windows.rs`, sonde, chargeur, archive JSON, comparaison et recette sous `worker/objects/`, registre et ce suivi.
- Tests — `qualify.exe --ignored --exact worker::windows::tests::confined_detector_batch --nocapture` réussi. Négociation DirectML, 25 régions identiques sur huit vues, deux témoins négatifs vides et une référence inconnue refusée individuellement. Les six tests de `python -X utf8 -B -m unittest discover -s worker/objects -v` et les 30 tests de `python -X utf8 -B -m pytest -q -p no:cacheprovider tests` depuis worker réussissent. Noms, SHA-256, dates, attributs et ACL des cinq copies identiques avant et après. Aucun original ouvert.
- Limites — OBJ-001 reste en REVIEW. Adaptateur et références propres au corpus, un appel ONNX par vue, une seule catégorie positive annotée. Le worker installé démarre toujours sans modèle enregistré.
- Suite — Qualifier le chargement explicite du backend par l’entrée standard du worker et la résolution d’un jeton de dérivé préparé par Rust. Rejouer le lot et le refus d’un jeton inconnu sous LPAC avant de décider de l’adoption locale.

- [x] **OBJ-001-E** Mesurer les erreurs de localisation du bus sur onze vues sous Windows LPAC, avec occultation, réduction et témoins négatifs.

### Reprise après OBJ-001-E

- Fichiers — A0 en série depuis `699ead7`. Registre et suivi A0. Sous `worker/objects`, recette, `evaluation.py`, `evaluation_bus.py`, `test_evaluation.py` et archive `resultats-rt-detr-bus.json`. Réservation libérée.
- Tests — `qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture` sur CPU puis DirectML. Chacun obtient 3 vrais positifs, 2 faux positifs et 1 omission. `confined_detector_batch` reproduit les 25 régions d’OBJ-001-D et le refus du jeton inconnu. Sept tests objets et 30 tests du worker passent. Noms, SHA-256, dates de modification, attributs et ACL des cinq copies identiques avant et après.
- Limites — Une seule instance distincte de bus, observée sur quatre vues. Le masque central scinde la prédiction en deux. Les trois vues ajoutées passent par la sonde directe. OBJ-001 reste en revue.
- Suite — Qualifier le chargement explicite du backend à l’entrée standard du worker. Faire résoudre un jeton de dérivé préparé par Rust et vérifier sous LPAC le refus individuel d’un jeton inconnu avant adoption locale.

- [x] **OBJ-001-F** Mesurer sous LPAC la détection de la moto sur une paire stéréo, une occultation et un témoin négatif.

### Reprise après OBJ-001-F

- Fichiers — A0 en série depuis `df7064c`, réservation libérée. Registre, ce suivi et, sous `worker/objects`, recette, `evaluation_native.py`, `evaluation_motorcycle.py`, `measure-motorcycle.ps1`, `test_evaluation.py` et archive `resultats-rt-detr-moto.json`.
- Tests — `measure-motorcycle.ps1 -QualificationRoot <copie>` lance `confined_model_evaluation` sous LPAC. CPU et DirectML donnent chacun 2 vrais positifs, 2 faux positifs et 1 omission. Débits de 1,25 et 11,55 images/s après chauffe, pics résidents de 395 976 704 et 475 766 784 octets. Intégrité des trois copies vérifiée. `python -X utf8 -B -m unittest discover -s worker/objects -v` passe les huit tests.
- Limites — Une moto distincte. L’occultation produit deux boîtes partielles. Le premier dépouillement utilisait un libellé absent du graphe. Les passes archivées utilisent la classe 3 `motorbike` avec les annotations et seuils initiaux. OBJ-001 reste en revue.
- Suite — Qualifier le chargement explicite du backend à l’entrée standard du worker. Faire résoudre sous LPAC un jeton de dérivé préparé par Rust et vérifier le refus individuel d’un jeton inconnu avant toute adoption locale.

- [x] **OBJ-001-I** Refuser les régions RT-DETR d’un aperçu obsolète et relire uniquement l’analyse du contenu courant après réouverture du catalogue.

### Reprise après OBJ-001-I

- Fichiers — A0 en série depuis `76453b9`. Registre, ce suivi, `src-tauri/src/library_tests.rs`, `src-tauri/src/worker/windows.rs`, `src-tauri/src/worker/detector_revision_test.rs`, script `worker/objects/qualify-prepared.ps1` et recette RT-DETR. Réservation libérée.
- Tests — `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib --no-run` compile la sonde. Sur l’hôte, `worker/objects/qualify-prepared.ps1 -StalePublication -QualificationRoot <copie>` vérifie les deux fixtures et leur intégrité. Sous LPAC DirectML, cinq régions refusées à la révision 1, zéro région à la révision 2 et une seule analyse en base après réouverture. `python -X utf8 -B -m unittest discover -s worker/objects -v` passe 10 tests. Avec PYTHONPATH=worker, `python -X utf8 -B -m pytest -q -p no:cacheprovider worker/tests` en passe 34.
- Limites — La transition entre deux contenus de la même fiche est simulée dans le catalogue après préparation des aperçus. Les copies restent en lecture seule. La création du profil LPAC requiert ici l’exécution sur l’hôte. L’adoption locale, le lancement automatique et le parcours Tauri restent ouverts.
- Suite — Annoter un nouveau véhicule sur une scène indépendante du bus et de la moto, fixer sa boîte et celle de sa variante occultée avant inférence, puis mesurer faux positifs et omissions face au témoin négatif existant.

- [x] **OBJ-001-M** Comparer les trois vues de la formation après préparation des aperçus Rust et inférence DirectML sous Windows LPAC aux régions et scores de L.

### Reprise après OBJ-001-M

- Fichiers — A0 en série depuis `ee2ccef`. Test dans `src-tauri/src/worker/windows.rs`, registre, ce suivi et, sous `worker/objects`, script `qualify-prepared.ps1`, recette, archive des deux lots et test de comparaison. GPU, copie isolée et worktree libérés.
- Tests — Sur l’hôte, `worker/objects/qualify-prepared.ps1 -FormationBatch -QualificationRoot target/priorites/obj-001-m-ee2ccef` retrouve les cinq régions de L, IoU minimale 0,993914, écart maximal de score 0,008624 (arrondi supérieur). Trois vrais positifs, deux faux positifs, une omission et aucune détection sur le ciel. Intégrité des trois copies vérifiée. `python -X utf8 -B -m unittest discover -s worker/objects -v` passe 14 tests. Cargo passe 32 tests de bibliothèque et 4 du binaire.
- Limites — Lancement LPAC indisponible dans le bac à sable. Le worker accepte deux jetons au maximum par lancement. Qualification exécutée sur l’hôte en deux lots avec le même runtime. Aucun original utilisé. OBJ-001 reste en revue.
- Suite — Vérifier dans Tauri le déclenchement d’une analyse sur une copie importée, jusqu’au retour des régions pour sa révision. Garder l’adoption du modèle ouverte.

- [x] **OBJ-001-L** Mesurer RT-DETR sous Windows LPAC sur deux avions en formation, une occultation partielle et un témoin sans avion, avec les fournisseurs CPU et DirectML.

### Reprise après OBJ-001-L

- Fichiers — A0 en série depuis `029faf9`. Registre, ce suivi et, dans `worker/objects`, `evaluation_formation.py`, `measure-motorcycle.ps1`, `qualification-rt-detr.md`, `resultats-rt-detr-formation.json` et `test_evaluation.py`. Réservations du worktree, de la copie et du GPU libérées.
- Tests — Deux passages de `measure-motorcycle.ps1 -QualificationRoot <copie> -SampleDirectory formation-samples` sur l’hôte. Pour chaque fournisseur, 3 vrais positifs, 2 faux positifs et 1 omission sur trois vues. Ciel seul sans détection. CPU 1,20 image/s et 396 324 864 octets résidents au pic, DirectML 11,02 images/s et 473 772 032 octets. Intégrité de la copie vérifiée aux deux passages. `python -X utf8 -B -m unittest discover -s worker/objects -v` passe 13 tests.
- Limites — Une formation indépendante de J, avec deux avions distincts. L’avion partiellement occulté est fragmenté sur les deux fournisseurs. Qualification locale du détecteur sous LPAC sur copie isolée. Aucun original utilisé. OBJ-001 reste en revue et INT-015 reste ouvert.
- Suite — Rejouer ces trois vues via les aperçus du moteur Rust et le point d’entrée standard du worker. Comparer les régions et les scores avec l’archive DirectML, puis vérifier le déclenchement dans Tauri avant adoption.

- [x] **OBJ-001-K** Comparer aux sorties DirectML de J les régions de l’avion intact et occulté, après préparation des aperçus orientés par Rust et passage par le worker sous Windows LPAC.

### Reprise après OBJ-001-K

- Fichiers — A0 en série depuis `aebd9d2`. Registre, ce suivi, `src-tauri/src/worker/windows.rs` et, sous `worker/objects`, `qualify-prepared.ps1`, `qualification-rt-detr.md`, `resultats-rt-detr-avion-apercus-dml.json` et `test_evaluation.py`. Réservation et GPU libérés.
- Tests — Deux passages de `qualify-prepared.ps1 -AirplaneBatch -QualificationRoot <copie>` sur l’hôte. Cinq régions sur cinq appariées à J, IoU minimale 0,95793 et écart maximal de score 0,03163 (bornes arrondies). Intégrité des deux copies vérifiée. `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib` passe 32 tests, 8 spécialisés ignorés par défaut. `cargo fmt --manifest-path src-tauri/Cargo.toml --check` réussit. `python -X utf8 -B -m unittest discover -s worker/objects -v` passe 12 tests et, avec PYTHONPATH=worker, `python -X utf8 -B -m pytest -q -p no:cacheprovider worker/tests` en passe 34.
- Limites — Un même avion sur deux vues. Le masque produit deux fragments et l’avion entier est omis. Le profil LPAC a nécessité l’exécution sur l’hôte. Le worker charge le modèle via son option de qualification. OBJ-001 reste en revue. Aucun original utilisé.
- Suite — Tester une nouvelle scène indépendante avec plusieurs avions annotés, dont un petit ou partiellement occulté, et un témoin sans avion. Fixer les boîtes avant inférence et comparer CPU et DirectML avant la décision d’usage local.

- [x] **OBJ-001-J** Mesurer RT-DETR sur un avion indépendant, sa variante occultée et un témoin négatif sous Windows LPAC.

### Reprise après OBJ-001-J

- Fichiers — A0 en série depuis `6c0356c`. Registre, ce suivi et, sous `worker/objects`, `evaluation_airplane.py`, `measure-motorcycle.ps1`, `resultats-rt-detr-avion.json`, `test_evaluation.py` et `qualification-rt-detr.md`. Réservation et GPU libérés.
- Tests — `measure-motorcycle.ps1 -QualificationRoot <copie> -SampleDirectory airplane-samples` sur l’hôte, CPU puis DirectML. Par fournisseur, un vrai positif sur l’avion intact, deux faux positifs et une omission sous le masque, témoin vide. Débits de 1,25 et 9,17 images/s, pics et sorties par vue archivés. État des deux copies identique avant et après. `python -X utf8 -B -m unittest discover -s worker/objects -v` passe 11 tests. Avec PYTHONPATH=worker, `python -X utf8 -B -m pytest -q -p no:cacheprovider worker/tests` en passe 34.
- Limites — Un seul avion, deux vues positives corrélées. Les compteurs mémoire portent sur le processus Windows. La création du profil LPAC a nécessité l’exécution sur l’hôte. OBJ-001 reste en revue et le chargement automatique dans Tauri reste ouvert. Aucun original utilisé.
- Suite — Rejouer l’avion intact et l’avion masqué avec les aperçus orientés préparés par Rust et le point d’entrée habituel du worker, puis comparer classe, score et boîte aux sorties DirectML de J avant toute décision d’adoption locale.

- [x] **OBJ-001-H** Rattacher les régions d’un bus orienté par EXIF et le résultat vide d’un témoin à leurs révisions dans un même lot Rust/worker sous LPAC DirectML.

### Reprise après OBJ-001-H

- Fichiers — A0 en série depuis `cfbfe2f`, réservation libérée. Registre, ce suivi, `src-tauri/src/worker/windows.rs`, `worker/core/__main__.py`, `worker/tests/test_main.py` et, sous `worker/objects`, adaptateur stdio, script qualify-prepared, recette, archive du lot orienté et test des mesures.
- Tests — Compilation Cargo de la bibliothèque de test avec `--locked --lib --no-run`. Sur l’hôte, `qualify-prepared.ps1 -OrientedBatch -QualificationRoot <copie>` valide les révisions transmises par Rust et l’intégrité des deux fixtures. Cinq régions appariées à G (IoU minimale 0,995697), zéro sur le témoin gris. `python -X utf8 -B -m unittest discover -s worker/objects -v` passe 10 tests. Avec PYTHONPATH=worker, `python -X utf8 -B -m pytest -q -p no:cacheprovider worker/tests` en passe 34.
- Limites — Un même bus et un témoin synthétique, lancement explicite sur un seul hôte. Le profil LPAC nécessite l’exécution sur l’hôte. L’adoption locale, la persistance et le parcours Tauri restent ouverts. Aucun original utilisé.
- Suite — Tester le refus de publication d’un résultat RT-DETR devenu obsolète entre la préparation du dérivé et le retour du worker, avec deux contenus successifs d’une même fiche synthétique. Conserver les limites d’occultation documentées en E et F.

- [x] **OBJ-001-G** Qualifier sous LPAC le chargement explicite de RT-DETR par le worker standard, sur un aperçu préparé par Rust avec refus individuel d’un jeton inconnu.

### Reprise après OBJ-001-G

- Fichiers — A0 en série depuis `46febde`, réservation libérée. Registre, ce suivi, `src-tauri/src/worker/windows.rs`, `worker/core/__main__.py`, `worker/tests/test_main.py` et, sous `worker/objects`, adaptateur `stdio_detector.py`, script `qualify-prepared.ps1`, archive `resultats-rt-detr-apercu-dml.json`, recette et test des mesures.
- Tests — `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib --no-run`, puis `qualify-prepared.ps1 -QualificationRoot <copie>` sur l’hôte Windows. DirectML retrouve les cinq régions de référence (IoU minimale 0,99839), refuse le jeton inconnu et préserve l’intégrité de la copie. `python -X utf8 -B -m unittest discover -s worker/objects -v` passe 9 tests et `python -X utf8 -B -m pytest -q -p no:cacheprovider worker/tests` en passe 32.
- Limites — Une scène, un aperçu par processus, sélection explicite dans une copie provisionnée. La création du profil LPAC a échoué dans le bac à sable du lanceur puis réussi sur l’hôte. Le parcours Tauri et l’adoption locale restent ouverts.
- Suite — Rejouer le même lot sur un aperçu orienté et un témoin négatif dans une seule session, puis vérifier l’association des régions à chaque révision avant de statuer sur OBJ-001. Conserver les limites d’occultation mesurées en E et F.

### Reprise après INT-014-GRILLE

- Fichiers — À 07:40 UTC, le catalogue, le décodeur IDX-006, Library et l’IPC Tauri étaient raccordés à la grille React. Les changements couvrent aussi la CSP, le CSS, le test des chargements asynchrones en CI, la sonde d’accès, le JPEG EXIF 6 et les deux scripts de recette. [Réservations](agent-coordination.md#réservation-int-014-grille-du-17-décembre-2026)
- Tests — `npm run build`, 26 tests Node, `cargo fmt --check`, Clippy strict et tests Cargo sur catalog, indexer et src-tauri réussis. `qualify-exiftool.ps1 -Gallery` a importé 36 copies et rouvert le catalogue. La sonde de `python -B -m qa.qualify_import_access <déploiement-idx005>` sur le moteur candidat a observé une miniature JPEG et zéro demande de mutation. À 07:52 UTC, `./src-tauri/tests/qualify-gallery-webview.ps1 -RuntimeRoot <worker-runtime qualifié>` a réussi sur le profil neuf `int014d24e95c9cfcc4335989e9992648bb55e`. Importer, défiler et rechercher « grille » a montré le paysage et les quatre plages de couleur du portrait au bon endroit, avec un substitut pour le JPEG tronqué. Les 61 tuiles ont été contrôlées avant et après redémarrage. Les trois fiches filtrées ont signalé la source indisponible sous verrou, puis retrouvé leur état après déverrouillage. Noms, empreintes, dates, attributs et ACL des copies identiques.
- Limites — À 07:49 UTC, la capture native avait permis de corriger un débordement du portrait et d’écarter le port de diagnostic indisponible. Le script retrouve le conteneur à chaque défilement et avance par petits pas pour mesurer chaque tuile entière. Les miniatures sont bornées à 320 px en mémoire pour JPEG, PNG, WebP et TIFF sur racine locale vérifiée. Le cache persistant relève d’IDX-009.
- Suite — INT-014-VUE. Ouvrir la sélection au clic et au clavier, afficher l’aperçu agrandi, naviguer puis vérifier le retour au même résultat avec restauration du focus.

- [x] **OBJ-001-A** Vérifier la provenance publiée et les mentions de redistribution de l’export RT-DETR qualifié sur Windows.

### Reprise après OBJ-001-A

- Fichiers — A0 en série sur main depuis c8b659c, réservation du 17 décembre 2026 de 01:04 à 01:24 UTC (20 minutes), libérée après revue. Seuls ce suivi et `worker/objects/qualification-rt-detr.md` sont concernés.
- Tests — Lecture des deux historiques, des deux inventaires, des deux fiches et des quatre pointeurs LFS par HTTPS. Taille et SHA-256 concordent entre les deux révisions de chaque fichier. `python -B -m unittest discover -s worker/objects -v` réussit les trois tests sur les données de qualification. Aucun accès aux originaux.
- Limites — OBJ-001 reste en REVIEW. Le dépôt de l’export désigne la famille de poids sans préciser la révision convertie ni les mentions applicables. Le corpus indépendant reste à qualifier. SRC-001 attend le backend de production sur corpus complet et OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian).
- Suite — Pour OBJ-001, produire un export traçable depuis les poids PekingU épinglés, consigner les versions du convertisseur et les mentions applicables, puis rejouer la parité sous LPAC avant la mesure indépendante. INT-015 attend ses prérequis.

- [x] **DIST-004-A** Assembler le runtime CPython Windows x64 hors ligne et négocier le protocole V1 avec le Python embarqué.

### Reprise après DIST-004-A

- Fichiers — A0 en série sur main depuis `1b3facd`, réservation 01:07–01:27 UTC le 17 décembre 2026, 10 minutes de développement puis revue. `worker/distribution/prepare-runtime.ps1`, `worker/README.md` et ce suivi. Réservation libérée après vérification.
- Tests — `pwsh -NoProfile -File worker/distribution/prepare-runtime.ps1 -Archive <zip officiel>` réussit sur Windows x64 avec CPython 3.12.10 épinglé, le registre d’erreurs embarqué et une réponse hello V1 corrélée sur PATH vide. Avec `-Archive AGENTS.md`, rejet pour empreinte incorrecte. Sorties sous target, aucun accès aux sources photo.
- Limites — DIST-004 reste ouverte. La négociation porte sur un dossier de préparation, hors installateur et hors LPAC. INT-014 est livré. OBJ-001 attend un export traçable et un corpus indépendant, SRC-001 la qualification du backend distribué sur tout le corpus et OBJ-008 une meilleure fidélité des légendes.
- Suite — Placer le runtime préparé à côté du binaire de qualification, lui attribuer les droits RX du profil restreint et rejouer le transport sous LPAC avant le raccordement au paquet Windows. INT-015 attend toujours ses prérequis.

- [x] **DIST-004-B** Qualifier le transport Rust sous LPAC avec la distribution embarquée de CPython 3.12.10 sur Windows x64.

### Reprise après DIST-004-B

- Fichiers — A0 en série sur `main` depuis `c53fb51`, réservation 01:10–01:40 UTC (30 minutes), libérée à 01:12 UTC le 17 décembre 2026. `src-tauri/tests/qualify-worker.ps1`, `worker/README.md` et ce suivi.
- Tests — `pwsh -NoProfile -File src-tauri/tests/qualify-worker.ps1 -Archive target/dist004-input-16ef31af66d9426ba7fb8748afef9e63/python.zip` réussit sur l’hôte Windows après un échec au lancement LPAC dans le bac à sable (0x80070002). Un test Rust réussi, transport V1 de production et inférence synthétique. La sonde observe le refus de lecture, d’écriture et d’énumération. Noms, empreinte, date et ACL de la fixture restent identiques. Aucun original utilisé.
- Limites — DIST-004 reste ouverte pour la distribution installée. INT-014 est livré. OBJ-001 attend la traçabilité de l’export et un corpus indépendant, SRC-001 la mesure du backend distribué sur tout le corpus et OBJ-008 une légende française fidèle. INT-015 attend ces prérequis indirects et directs.
- Suite — Raccorder le runtime préparé au paquet Windows avec les droits RX requis, puis vérifier le lancement du worker depuis l’application installée sur un poste sans Python de développement.

- [x] **SRC-001-A** Reproduire depuis la branche principale les trois classements SigLIP 2 du témoin CPU Windows sous LPAC.

### Reprise après SRC-001-A

- Fichiers — A0 en série sur `main` depuis `532008a`. Réservation 01:14–01:28 UTC le 17 décembre 2026, 10 minutes de développement et 4 de revue, libérée après vérification. `src-tauri/src/worker/windows.rs` intègre le test du worktree de qualification. `worker/semantic/evaluation.md` donne la recette depuis le dépôt. Ce suivi consigne les résultats.
- Tests — `cargo fmt --manifest-path src-tauri/Cargo.toml --check` et `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib --no-run` réussis. Sonde et manifeste du runtime isolé comparés aux versions du dépôt. Avec le binaire recompilé, `--ignored --exact worker::windows::tests::confined_model_evaluation --nocapture` réussit sur l’hôte en 6,77 s après refus du lancement LPAC dans le bac à sable (0x80070002). Astronaute, chat et café arrivent chacun en tête sur les trois copies publiques. Écart absolu maximal de 0,000000349 avec les scores CUDA publiés. Aucun original utilisé.
- Limites — SRC-001 reste en REVIEW. Le témoin NumPy FP32 couvre trois vues sur trente et trois formulations sur vingt. OBJ-001 attend un export traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian restitue 2 détails sur 14. INT-014 est livré et INT-015 attend toujours ses prérequis.
- Suite — Pour SRC-001, exécuter les deux encodeurs du backend destiné à la distribution sous LPAC sur les trente vues et les vingt requêtes du manifeste, puis comparer classements, latence et mémoire avant la décision d’adoption.

- [x] **SRC-001-B** Vérifier les vingt classements SigLIP 2 du témoin CPU sous Windows LPAC sur les trente vues du corpus.

### Reprise après SRC-001-B

- Fichiers — A0 en série sur `main` depuis `04429bc`. Réservation du 17 décembre 2026, 01:17–01:47 UTC (30 minutes), libérée à 01:21 UTC. Dans `worker/semantic/`, `evaluation_corpus.py` partage le corpus avec `evaluate.py`, `windows_cpu_probe.py` fournit les deux encodeurs, `windows_full_corpus.py` compare les classements et `evaluation.md` donne la recette. Ce suivi consigne la validation.
- Tests — `./qualify.exe --ignored --exact worker::windows::tests::confined_model_evaluation --nocapture` sur l’hôte Windows, 1 réussi en 21,23 s. Les vingt top 10 concordent dans l’ordre, écart maximal inférieur à 0,000000712 sur 200 scores. Médianes de 449,03 ms/vue et 140,23 ms/requête. Comparaison Python avec le corpus de `04429bc` réussie pour les trente vues pixel par pixel et les formulations. `python.exe -I -B -u windows_cpu_probe.py` retrouve les trois témoins initiaux. Essais sur sept copies publiques et trois scènes dessinées, aucun original utilisé.
- Limites — Le lancement LPAC dans le bac à sable a échoué (0x80070002). La copie du runtime minimal manquait de modules Python et Pillow pour le corpus complet, ajoutés avant la mesure réussie sur l’hôte. SRC-001 reste en REVIEW pour le backend de distribution et sa mémoire. OBJ-001 attend une conversion traçable et un corpus indépendant. OBJ-008 reste bloqué sur la fidélité des légendes. INT-014 est livré.
- Suite — Pour SRC-001, préparer les deux encodeurs du candidat de distribution et rejouer le corpus sous LPAC en relevant les classements, la latence et le pic mémoire. INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-C** Mesurer les pics mémoire du témoin CPU SigLIP 2 sous LPAC pendant le classement des trente vues et des vingt requêtes.

### Reprise après SRC-001-C

- Fichiers — A0 en série sur `main` depuis `6d885ae`, réservation 01:23–01:43 UTC le 17 décembre 2026 (16 minutes de mesure et 4 de revue), libérée après vérification. `worker/semantic/measure-windows-memory.ps1`, `worker/semantic/evaluation.md` et ce suivi.
- Tests — `pwsh -NoProfile -File worker/semantic/measure-windows-memory.ps1 -QualificationRoot target/src001b-7b9c569ade9e4570a46c85d779a65aec` réussit sur l’hôte après l’échec du lancement LPAC dans le bac à sable (0x80070002). Les vingt top 10 concordent. Sur 321 observations, le pic résident observé atteint 845 185 024 octets et le pic de mémoire paginée observé 488 759 296 octets. Sept copies publiques et trois scènes dessinées, aucun original utilisé.
- Limites — SRC-001 reste en REVIEW pour le backend de distribution. Ces mesures concernent le processus du témoin NumPy sur CPU. OBJ-001 attend une conversion traçable et un corpus indépendant. OBJ-008 reste bloqué sur la fidélité des légendes. INT-014 est livré.
- Suite — Pour SRC-001, préparer les deux encodeurs du backend de distribution, puis comparer sous LPAC les vingt classements, la latence et la mémoire avec ce témoin. INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-D** Convertir les deux encodeurs SigLIP 2 épinglés en ONNX et vérifier leurs vecteurs sur des entrées synthétiques.

### Reprise après SRC-001-D

- Fichiers — A0 en série sur `main` depuis `61096db`. Réservation du 17 décembre 2026 de 01:27 à 02:07 UTC (30 minutes de développement et 10 de revue), libérée à 01:31 UTC. `worker/semantic/export_onnx.py`, `worker/semantic/evaluation.md` et ce suivi. Les deux graphes et leur manifeste sont disponibles localement sous `target/src001d-onnx-1f3cg6ri/`.
- Tests — `python -B worker/semantic/export_onnx.py <config> <poids>` dans un environnement isolé a vérifié les deux SHA-256 d’entrée, les deux graphes et deux vecteurs normalisés de dimension 768 avec ONNX Runtime CPU. Écarts absolus maximaux avec PyTorch de 2,80 × 10⁻⁷ (image) et 5,97 × 10⁻⁸ (texte), arrondis par excès. La même commande avec `worker/semantic/results.json` comme configuration échoue avant écriture. Aucun original utilisé.
- Limites — SRC-001 reste en REVIEW. Les deux tests portent sur des tenseurs synthétiques à taille fixe, hors LPAC. Le Python système échouait à importer torchvision, la conversion a réussi en environnement virtuel dédié. OBJ-001 attend une conversion traçable et un corpus indépendant. OBJ-008 reste bloqué sur la fidélité des légendes. INT-014 est livré et INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.
- Suite — Préparer une copie de qualification LPAC avec ONNX Runtime, ces deux graphes vérifiés par empreinte et le tokenizer épinglé. Rejouer les trente vues et vingt requêtes de SRC-001-B puis comparer classements, latence et mémoire avec SRC-001-C.

- [x] **SRC-001-E** Vérifier les deux encodeurs ONNX sur le corpus complet sous Windows LPAC et comparer leur latence et leur mémoire au témoin NumPy.

### Reprise après SRC-001-E

- Fichiers — A0 en série sur main depuis 8ca1474. Réservation du 17 décembre 2026 de 01:32 à 02:12 UTC (30 minutes de développement et 10 de revue), libérée à 01:34 UTC. Dans worker/semantic/, windows_onnx_corpus.py exécute les deux graphes, measure-windows-memory.ps1 mesure le processus et evaluation.md consigne la comparaison. Ce suivi complète le jalon.
- Tests — `pwsh -NoProfile -File worker/semantic/measure-windows-memory.ps1 -QualificationRoot target/src001e-zxeuypcw -Onnx` réussi sur l’hôte après erreur LPAC 0x80070002 dans le bac à sable. ONNX Runtime 1.23.0 CPU reproduit les vingt top 10 sur trente vues, écart maximal inférieur à 0,000000797. Médianes de 169,95 ms/vue et 58,85 ms/requête. Sur 227 observations, pics résident et paginé de 2 354 327 552 et 2 911 072 256 octets. Sept copies publiques et trois scènes dessinées, aucun original utilisé.
- Limites — SRC-001 reste en REVIEW pour l’adoption et l’intégration. Les mesures portent sur un hôte CPU et dix scènes déclinées en trente vues. OBJ-001 attend une conversion traçable et un corpus indépendant. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian). INT-014 est livré.
- Suite — Pour SRC-001, comparer le pic mémoire observé au budget du worker sur la configuration V1 cible et consigner la décision d’adoption pour ces graphes et ce tokenizer dans ADR-0007 et le registre des modèles. INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-F** Mesurer sous Windows LPAC l’effet des optimisations ONNX sur les pics mémoire CPU et vérifier les vingt classements dans les deux modes.

### Reprise après SRC-001-F

- Fichiers — A0 en série sur main depuis 86d785e. Réservation du 17 décembre 2026 de 01:36 à 02:06 UTC, 25 minutes de mesure et 5 de revue, libérée à 01:39 UTC. Ce suivi et, dans worker/semantic/, windows_onnx_corpus.py, windows_onnx_unoptimized.py, measure-windows-memory.ps1 et evaluation.md. Racine de qualification distincte sous target/src001f-86d785e.
- Tests — Sur l’hôte, `pwsh -NoProfile -File worker/semantic/measure-windows-memory.ps1 -QualificationRoot target/src001f-86d785e -Onnx`, puis même commande avec `-DisableGraphOptimizations` et la sonde correspondante. Deux passages réussis, trente vues, vingt top 10 identiques à la référence par passage. Pics résidents de 2 353 893 376 et 2 353 750 016 octets. L’option sans -Onnx est rejetée. Sept copies publiques et trois scènes dessinées, aucun original utilisé.
- Limites — Le lancement LPAC dans le bac à sable échoue avec 0x80070002. Un passage par mode sur un seul hôte. Aucun gain substantiel de RAM observé. AI-007 fixe une politique de VRAM et la comparaison au budget de RAM du worker CPU reste ouverte. SRC-001 reste en REVIEW. OBJ-001 attend un export traçable et un corpus indépendant, OBJ-008 reste bloqué sur la fidélité des légendes. INT-014 est livré.
- Suite — Établir le budget de RAM disponible pour le worker sur le poste cible avec la galerie active, puis comparer séparément engagement et résidence du processus aux ressources disponibles avant de statuer dans ADR-0007 et le registre. INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-G** Comparer les pics de résidence et d’engagement du worker ONNX aux marges Windows mesurées avec la photothèque ouverte.

### Reprise après SRC-001-G

- Fichiers — A0 en série sur main depuis 876d4ac. Réservation du 17 décembre 2026 de 01:41 à 02:11 UTC (25 minutes de qualification et 5 de revue), libérée après vérification. Ce suivi, `worker/semantic/evaluation.md`, `src-tauri/tests/qualify-gallery-webview.ps1` et `src-tauri/tests/support/gallery-webview.ps1`.
- Tests — Sur l’hôte, `pwsh -NoProfile -File src-tauri/tests/qualify-gallery-webview.ps1 -RuntimeRoot <runtime-ExifTool> -SemanticQualificationRoot target/src001f-86d785e` réussit. Deux passages WebView2, 61 fichiers de recette intacts et vingt top 10 concordants sur trente vues sous LPAC. Pics de 2 353 844 224 octets résidents et 2 910 027 776 octets engagés, soit 4,68 % et 5,91 % des marges initiales respectives. Aucun original utilisé.
- Limites — Un passage ONNX sur un hôte, galerie déjà chargée. La marge système varie avec la charge. SRC-001 reste en REVIEW pour l’adoption et l’intégration. OBJ-001 attend un export traçable et un corpus indépendant. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian).
- Suite — Pour SRC-001, vérifier la compatibilité des dépendances ONNX et tokenizer avec CPython 3.12.10 embarqué par DIST-004, puis statuer sur la distribution dans ADR-0007 et le registre. INT-014 est livré. INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-H** Reproduire les vingt classements SigLIP 2 sous Windows LPAC avec CPython 3.12.10 embarqué par DIST-004.

### Reprise après SRC-001-H

- Fichiers — A0 en série sur main depuis d4031a6. Réservation du 17 décembre 2026 de 01:44 à 02:14 UTC (25 minutes de qualification et 5 de revue), libérée après validation. Ce suivi, worker/semantic/evaluation.md et worker/semantic/requirements-windows-cpu-qualification.txt. Copie isolée sous target/dist004-051f3ab8a68b4046bea2c80c303796a8.
- Tests — prepare-runtime.ps1 a vérifié le ZIP et la négociation V1. Sur l’hôte, `pwsh -NoProfile -File worker/semantic/measure-windows-memory.ps1 -QualificationRoot target/dist004-051f3ab8a68b4046bea2c80c303796a8 -Onnx` a reproduit les vingt top 10 sur trente vues, écart maximal inférieur à 0,000000797. Vérification hors ligne des cinq wheels par pip avec --dry-run --require-hashes réussie. Sept copies publiques et trois scènes dessinées, aucun original utilisé.
- Limites — Lancement LPAC refusé dans le bac à sable (0x80070002), réussi sur l’hôte. Mesure CPU sur un seul poste. SRC-001 reste en REVIEW pour l’adoption, OBJ-001 attend un export traçable et un corpus indépendant, OBJ-008 reste bloqué sur la fidélité des légendes.
- Suite — Examiner les licences et notices à distribuer avec les graphes, le tokenizer et les cinq wheels épinglées, puis consigner la décision dans ADR-0007 et le registre des modèles. INT-014 est livré. INT-015 attend encore OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-I** Vérifier les notices installées des cinq wheels et identifier les pièces à joindre aux encodeurs ONNX et au tokenizer.

### Reprise après SRC-001-I

- Fichiers — A0 en série sur main depuis 9e3ae5b. Réservation du 17 décembre de 01:49 à 02:19 UTC, 25 minutes de qualification et 5 de revue, libérée après vérification. Ce suivi, `worker/semantic/audit_windows_notices.py` et `worker/semantic/evaluation.md`.
- Tests — `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` vérifie huit empreintes et dix notices installées identiques aux wheels. Une substitution simulée en mémoire de ThirdPartyNotices.txt est refusée. Révision du modèle et licence amont du tag tokenizers vérifiées par HTTPS. Aucun original ouvert.
- Limites — La wheel tokenizers omet le texte Apache-2.0. Les mentions des dépendances natives et le lot final restent à qualifier. SRC-001 demeure en REVIEW. OBJ-001 attend un export traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian restitue deux détails sur quatorze.
- Suite — Rassembler la licence amont épinglée de tokenizers et les mentions des composants effectivement liés dans son extension Windows. Finaliser le lot des modèles et wheels avant décision dans ADR-0007 et le registre. INT-014 est livré. INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-J** Rassembler et vérifier la licence épinglée de tokenizers et les notices de la chaîne onig pour la wheel Windows qualifiée.

### Reprise après SRC-001-J

- Fichiers — A0 en série sur main depuis 5cfe8c5. Réservation du 17 décembre 2026 de 01:53 à 02:13 UTC (15 minutes de qualification, 5 de revue), libérée après validation. Ce suivi, worker/semantic/audit_windows_notices.py, worker/semantic/evaluation.md et worker/semantic/notices/tokenizers-0.22.1/ (quatre textes amont et attributs Git).
- Tests — `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` réussit hors ligne sur la copie isolée. Dix notices installées, extension identique à la wheel, 42 noms avec version observés, quatre notices supplémentaires vérifiées. Une empreinte de licence altérée en mémoire est refusée. Aucun original ouvert.
- Limites — La liste des chemins compilés est partielle. SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend une conversion traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré et INT-015 attend encore OBJ-007, OBJ-008 et SEC-007.
- Suite — Reconstituer depuis les sources épinglées le graphe des dépendances de production des bindings Windows avec leurs fonctionnalités de compilation, le confronter aux 42 indices et réunir les mentions manquantes avant la décision dans ADR-0007 et le registre.

- [x] **SRC-001-K** Reconstituer le graphe Cargo Windows des bindings tokenizers et confronter les fonctionnalités et versions aux chemins observés dans la wheel.

### Reprise après SRC-001-K

- Fichiers — A0 en série sur main depuis 3719eda. Réservation du 17 décembre 2026 de 01:56 à 02:26 UTC (25 minutes de qualification et 5 de revue), libérée après vérification. Ce suivi, worker/semantic/evaluation.md et worker/semantic/notices/tokenizers-0.22.1/windows-cargo-tree.txt. Sources de qualification isolées sous target/src001k-3719eda.
- Tests — Archive PyPI vérifiée par SHA-256. `cargo fetch --locked` puis `cargo tree --locked --offline` avec la cible x86_64-pc-windows-msvc et les options du rapport donnent 101 couples nom/version. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` réussit. Sur 42 indices, 40 concordent avec Cargo et deux portent le préfixe /rust/deps dans la wheel épinglée. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. Le graphe décrit les dépendances résolues et seule une partie laisse des chemins dans le binaire. OBJ-001 attend une conversion traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14.
- Suite — Examiner d’abord l’archive verrouillée esaxx-rs 0.1.10 et réunir les licences des sources C++ compilées par sa fonctionnalité cpp. Poursuivre les notices des autres dépendances et des composants /rust/deps avant la décision dans ADR-0007 et le registre. INT-014 est livré. INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-L** Réunir et vérifier les notices de la crate esaxx-rs 0.1.10 et de ses deux en-têtes C++ pour tokenizers Windows.

### Reprise après SRC-001-L

- Fichiers — A0 en série sur main depuis d3d5715. Réservation du 17 décembre 2026 de 01:59 à 02:19 UTC (15 minutes de qualification et 5 de revue), libérée après validation. Ce suivi, worker/semantic/{audit_windows_notices.py,evaluation.md} et, sous notices/tokenizers-0.22.1 du même répertoire, .gitattributes et les deux fichiers esaxx-rs-0.1.10-*-NOTICE.
- Tests — SHA-256 de l’archive Cargo comparé au verrou, licence Apache identique au texte conservé et deux commentaires MIT complets extraits. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` réussit sur la copie isolée (dix fichiers de licence installés et six notices supplémentaires vérifiées). Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend une conversion traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré et INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.
- Suite — Inventorier les licences des autres crates du graphe Windows à partir des archives verrouillées, en commençant par spm_precompiled 0.1.4 observée dans la wheel. Examiner ensuite les composants /rust/deps avant la décision dans ADR-0007 et le registre.

- [x] **SRC-001-M** Vérifier la licence de spm_precompiled 0.1.4 et joindre sa provenance aux notices de tokenizers Windows.

### Reprise après SRC-001-M

- Fichiers — A0 en série sur main depuis 088229b. Réservation du 17 décembre 2026 de 02:02 à 02:22 UTC (15 minutes de qualification et 5 de revue), libérée après vérification. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/spm_precompiled-0.1.4-NOTICE.
- Tests — Comparaison Python du verrou épinglé, du SHA-256 de l’archive Cargo et des octets de LICENSE réussie. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve spm_precompiled dans la copie isolée et vérifie dix fichiers de licence installés et sept pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend une conversion traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré et INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.
- Suite — Vérifier dans le verrou les archives de base64 0.13.1 et unicode-segmentation 1.12.0, dépendances de spm_precompiled visibles dans l’extension. Poursuivre les notices du graphe Windows et des composants /rust/deps avant la décision dans ADR-0007 et le registre.

- [x] **SRC-001-N** Vérifier les licences de base64 0.13.1 et unicode-segmentation 1.12.0 dans la qualification Windows de tokenizers.

### Reprise après SRC-001-N

- Fichiers — A0 en série sur main depuis 7665505. Réservation de 02:05 à 02:25 UTC le 17 décembre 2026 (15 minutes de qualification, 5 de revue), libérée après vérification. Ce suivi, worker/semantic/audit_windows_notices.py, worker/semantic/evaluation.md et les trois notices MIT et COPYRIGHT sous worker/semantic/notices/tokenizers-0.22.1.
- Tests — Comparaison Python du verrou, des deux empreintes d’archives et des trois fichiers extraits, réussie. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve les deux versions dans la copie isolée et vérifie dix fichiers de licence installés et dix pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend une conversion traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent des prérequis ouverts d’INT-015.
- Suite — Vérifier l’archive de unicode-normalization-alignments 0.1.12, repérée dans l’extension Windows, puis poursuivre les notices du graphe Cargo et des composants /rust/deps avant la décision dans ADR-0007 et le registre.

- [x] **SRC-001-O** Vérifier les textes de licence de unicode-normalization-alignments 0.1.12 et leur présence dans le lot de qualification.

### Reprise après SRC-001-O

- Fichiers — A0 en série sur main depuis b93eda4. Réservation du 17 décembre 2026 de 02:08 à 02:28 UTC (15 minutes de qualification et 5 de revue), libérée après vérification. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/unicode-normalization-alignments-0.1.12-NOTICE.
- Tests — Python a vérifié le SHA-256 du verrou, celui de l’archive Cargo et l’identité des octets de LICENSE-MIT et COPYRIGHT avec les notices déjà jointes. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve la version dans l’extension et vérifie dix fichiers installés et onze pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend une conversion traçable et un corpus indépendant. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14). INT-014 est livré et INT-015 attend notamment OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive de smallvec 1.15.1 au verrou des bindings et vérifier ses mentions. Cette dépendance de unicode-normalization-alignments figure dans le graphe Windows et les chemins compilés. Poursuivre ensuite les notices du graphe et des composants /rust/deps avant la décision d’adoption.

- [x] **SRC-001-P** Vérifier et joindre la notice MIT de smallvec 1.15.1 au lot de qualification de tokenizers Windows.

### Reprise après SRC-001-P

- Fichiers — A0 en série sur main depuis 1ce99a1. Réservation du 17 décembre 2026 de 02:13 à 02:33 UTC (15 minutes de qualification et 5 de revue), libérée après vérification. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/smallvec-1.15.1-LICENSE-MIT-NOTICE.
- Tests — Python a vérifié le SHA-256 du Cargo.lock de SRC-001-K, comparé l’archive au verrou et les 1 072 octets de la notice à LICENSE-MIT. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve smallvec 1.15.1 dans l’extension et vérifie dix fichiers installés et douze pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend une conversion traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré et INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive de aho-corasick 1.1.3 au verrou des bindings et examiner ses mentions. Cette version est présente dans le graphe et dans l’extension. Poursuivre la revue des dépendances et des composants /rust/deps avant la décision d’adoption.

- [x] **SRC-001-Q** Vérifier et joindre la notice MIT d’aho-corasick 1.1.3 au lot de qualification de tokenizers Windows.

### Reprise après SRC-001-Q

- Fichiers — A0 en série sur main depuis 98908a3. Réservation du 17 décembre 2026 de 02:18 à 02:38 UTC (15 minutes de qualification et 5 de revue), libérée après vérification. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/aho-corasick-1.1.3-LICENSE-MIT-NOTICE.
- Tests — Python a contrôlé le SHA-256 du Cargo.lock de SRC-001-K et celui de l’archive, puis comparé la notice octet par octet à LICENSE-MIT. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve aho-corasick 1.1.3 dans tokenizers.pyd et vérifie dix notices installées et treize pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend une conversion traçable et un corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive de memchr 2.7.5 au verrou des bindings et examiner ses mentions. Cette dépendance d’aho-corasick apparaît aussi dans l’extension qualifiée.

- [x] **SRC-001-R** Vérifier la licence MIT de memchr 2.7.5 et rattacher cette dépendance à la notice commune du lot tokenizers Windows.

### Reprise après SRC-001-R

- Fichiers — A0 en série sur main depuis 9d2f7cb. Réservation du 17 décembre 2026 de 02:22 à 02:42 UTC (15 minutes de qualification et 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/memchr-2.7.5-NOTICE.
- Tests — Python a contrôlé le SHA-256 du Cargo.lock de SRC-001-K, comparé l’archive au verrou et vérifié l’identité des 1 081 octets de LICENSE-MIT avec la notice d’aho-corasick. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve memchr 2.7.5 dans l’extension et vérifie dix notices installées et quatorze pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend la clarification des droits de l’export ou une conversion traçable, puis une mesure sur corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive de regex-automata 0.4.10 au verrou des bindings et examiner ses mentions. Le graphe Cargo et le chemin compilé dans tokenizers.pyd attestent cette version.

- [x] **SRC-001-S** Vérifier et joindre la notice MIT de regex-automata 0.4.10 au lot de qualification de tokenizers Windows.

### Reprise après SRC-001-S

- Fichiers — A0 en série sur main depuis f4cde61. Réservation du 17 décembre 2026 de 02:25 à 02:45 UTC (15 minutes de qualification, 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/regex-automata-0.4.10-LICENSE-MIT-NOTICE.
- Tests — Python a vérifié le SHA-256 du Cargo.lock de SRC-001-K et celui de l’archive Cargo, puis comparé les 1 071 octets de la notice à LICENSE-MIT. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve regex-automata 0.4.10 dans l’extension et vérifie dix notices installées et quinze pièces supplémentaires sur copie isolée. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure sur corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive de regex-syntax 0.8.6 au verrou des bindings et examiner ses mentions. regex-automata dépend de cette crate et son chemin de version apparaît dans tokenizers.pyd.

- [x] **SRC-001-T** Vérifier les licences de regex-syntax 0.8.6 et joindre la notice de ses tables Unicode au lot de qualification Windows.

### Reprise après SRC-001-T

- Fichiers — A0 en série sur main depuis 6369d39. Réservation du 17 décembre 2026 de 02:27 à 02:47 UTC (15 minutes de qualification et 5 de revue), libérée après vérification. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/regex-syntax-0.8.6-LICENSE-UNICODE-NOTICE.
- Tests — Python a vérifié les SHA-256 du verrou de SRC-001-K et de l’archive Cargo, puis comparé les 1 071 octets de LICENSE-MIT à la notice commune. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve regex-syntax 0.8.6 dans l’extension et vérifie dix notices installées et seize pièces supplémentaires, dont les 2 847 octets de LICENSE-UNICODE. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable et une mesure sur corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive de regex 1.11.2 au verrou des bindings et vérifier ses mentions. Cette version figure dans le graphe Windows et les chemins de tokenizers.pyd.

- [x] **SRC-001-U** Rattacher regex 1.11.2 à la notice MIT commune et vérifier sa présence dans le binaire Windows qualifié.

### Reprise après SRC-001-U

- Fichiers — A0 en série sur main depuis d0f0b4d. Réservation du 17 décembre 2026 de 02:30 à 02:50 UTC (15 minutes de qualification, 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/regex-1.11.2-NOTICE.
- Tests — Python a vérifié le SHA-256 du Cargo.lock de SRC-001-K, comparé celui de l’archive à son entrée verrouillée et les 1 071 octets de LICENSE-MIT à la notice commune. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve regex 1.11.2 dans tokenizers.pyd et vérifie dix notices installées et dix-sept pièces supplémentaires sur copie isolée. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian). INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive d’itertools 0.14.0 au verrou des bindings et vérifier ses mentions. Le graphe Windows et les chemins compilés de tokenizers.pyd attestent cette version.

- [x] **SRC-001-V** Vérifier et joindre la notice MIT d’itertools 0.14.0 pour l’extension Windows qualifiée.

### Reprise après SRC-001-V

- Fichiers — A0 en série sur main depuis 6d98036. Réservation du 17 décembre 2026 de 02:32 à 02:52 UTC (15 minutes de qualification, 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/itertools-0.14.0-LICENSE-MIT-NOTICE.
- Tests — Python a vérifié le SHA-256 du Cargo.lock de SRC-001-K, comparé l’archive à son entrée verrouillée et vérifié les 1 043 octets de la notice contre LICENSE-MIT. `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve itertools 0.14.0 dans tokenizers.pyd et valide 10 notices installées et 18 pièces supplémentaires sur copie isolée. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure sur corpus indépendant. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian). INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive d’either 1.15.0 au verrou des bindings et vérifier ses mentions. Le graphe Windows relie itertools à either. La recherche de chemins dans tokenizers.pyd identifie itertools et ne fournit pas de preuve directe pour either.
- [x] **SRC-001-W** Rattacher either 1.15.0 à la notice MIT commune du lot tokenizers Windows.

### Reprise après SRC-001-W

- Fichiers — A0 en série sur main depuis 05faae3. Réservation du 17 décembre 2026 de 02:35 à 02:55 UTC (15 minutes de qualification et 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/either-1.15.0-NOTICE.
- Tests — Python a contrôlé le SHA-256 du Cargo.lock de SRC-001-K, comparé l’archive à son entrée verrouillée et vérifié les 1 043 octets de LICENSE-MIT contre la notice d’itertools. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` valide 10 notices installées et 19 pièces supplémentaires. Aucun original ouvert.
- Limites — Le graphe Windows atteste la dépendance à either. Sa présence dans le binaire reste indéterminée. SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian).
- Suite — Comparer l’archive de rayon 1.11.0 au verrou des bindings et examiner ses mentions. Le graphe Windows et un chemin de tokenizers.pyd attestent cette version. INT-014 est livré ; INT-015 attend OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-X** Vérifier et joindre la notice MIT de rayon 1.11.0 pour l’extension tokenizers Windows.

### Reprise après SRC-001-X

- Fichiers — A0 en série sur main depuis 643f7ba. Réservation du 17 décembre 2026 de 02:38 à 02:58 UTC, budget de 20 minutes, libérée après vérification. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/rayon-1.11.0-LICENSE-MIT-NOTICE.
- Tests — Python a contrôlé le SHA-256 du Cargo.lock de SRC-001-K, comparé l’archive à son entrée verrouillée et vérifié la copie des 1 071 octets de LICENSE-MIT. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve rayon 1.11.0 dans tokenizers.pyd et valide 10 notices installées et 20 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure sur corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive de rayon-core 1.13.0 au verrou des bindings et examiner ses mentions. Le graphe Windows relie rayon à rayon-core et le chemin de cette version apparaît dans tokenizers.pyd.

- [x] **SRC-001-Y** Vérifier la licence de rayon-core 1.13.0 et rattacher l’extension Windows qualifiée à la notice MIT commune.

### Reprise après SRC-001-Y

- Fichiers — A0 en série sur main depuis 5b85604. Réservation du 17 décembre 2026 de 02:40 à 03:00 UTC, budget de 20 minutes, libérée après vérification. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/rayon-core-1.13.0-NOTICE.
- Tests — Python a contrôlé le SHA-256 du Cargo.lock de SRC-001-K et de l’archive verrouillée, puis comparé les 1 071 octets de LICENSE-MIT à la notice de rayon. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve rayon-core 1.13.0 dans tokenizers.pyd et vérifie 10 notices installées et 21 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure sur corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive de crossbeam-deque 0.8.6 à son entrée du verrou et examiner ses mentions. Le verrou la rattache à rayon-core et le chemin compilé atteste sa version dans tokenizers.pyd.

- [x] **SRC-001-Z** Vérifier et joindre la notice MIT de crossbeam-deque 0.8.6 pour l’extension Windows qualifiée.

### Reprise après SRC-001-Z

- Fichiers — A0 en série sur main depuis c3aa908. Réservation du 17 décembre 2026 de 02:43 à 03:03 UTC (15 minutes de qualification, 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/crossbeam-deque-0.8.6-LICENSE-MIT-NOTICE.
- Tests — Python a vérifié les SHA-256 du Cargo.lock de SRC-001-K, de l’archive verrouillée et des 1 099 octets de LICENSE-MIT. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve crossbeam-deque 0.8.6 dans tokenizers.pyd et valide 10 notices installées et 22 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive de crossbeam-epoch 0.9.18 au verrou des bindings et examiner ses mentions. Le graphe Windows la rattache à crossbeam-deque et l’audit retrouve sa version dans tokenizers.pyd.

- [x] **SRC-001-AA** Rattacher crossbeam-epoch 0.9.18 à la notice MIT commune et vérifier sa présence dans l’extension Windows qualifiée.

### Reprise après SRC-001-AA

- Fichiers — A0 en série sur main depuis bc27566. Chemins réservés le 17 décembre 2026 de 02:45 à 03:05 UTC (15 minutes de qualification, 5 de revue), libérés après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/crossbeam-epoch-0.9.18-NOTICE.
- Tests — Python a contrôlé les SHA-256 du Cargo.lock de SRC-001-K et de l’archive verrouillée, puis comparé les 1 099 octets de LICENSE-MIT à la notice de crossbeam-deque. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve crossbeam-epoch 0.9.18 dans tokenizers.pyd et valide 10 notices installées et 23 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure sur corpus indépendant. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré et INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive de crossbeam-utils à son entrée du verrou et examiner ses mentions. Le verrou la rattache à crossbeam-epoch. L’audit ne relève aucun chemin de crossbeam-utils dans tokenizers.pyd.

- [x] **SRC-001-AB** Vérifier la provenance de crossbeam-utils 0.8.21 et rattacher sa licence MIT au texte commun du lot Windows.

### Reprise après SRC-001-AB

- Fichiers — A0 en série sur main depuis 66d93dc. Réservation du 17 décembre 2026 de 02:47 à 03:07 UTC, dont cinq minutes de revue, libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/crossbeam-utils-0.8.21-NOTICE.
- Tests — Python a vérifié le SHA-256 du Cargo.lock de SRC-001-K, celui de l’archive verrouillée et l’identité des 1 099 octets de LICENSE-MIT avec la notice de crossbeam-deque. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` valide 10 notices installées et 24 pièces supplémentaires. Aucun original ouvert.
- Limites — Le graphe Windows atteste la dépendance à crossbeam-utils. Sa présence dans le binaire reste indéterminée. SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian).
- Suite — Comparer l’archive de compact_str 0.9.0 à son entrée du verrou des bindings et examiner ses mentions. L’audit retrouve cette version dans tokenizers.pyd. INT-014 est livré et INT-015 attend OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-AC** Joindre la notice MIT de compact_str 0.9.0 et vérifier sa provenance et sa version dans l’extension Windows qualifiée.

### Reprise après SRC-001-AC

- Fichiers — A0 en série sur main depuis 836014f. Réservation du 17 décembre 2026 de 02:50 à 03:10 UTC (15 minutes de qualification et 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/compact_str-0.9.0-LICENSE-NOTICE.
- Tests — Python a contrôlé les empreintes du Cargo.lock de SRC-001-K, de l’archive verrouillée et des 1 073 octets de LICENSE. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve compact_str 0.9.0 et valide 10 notices installées et 25 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution, y compris les adaptations de Rust repérées dans compact_str. OBJ-001 attend une clarification des droits de l’export ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian). INT-014 est livré et INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Vérifier les mentions de Rust à la révision b8214dc6 citée par src/repr/num.rs dans compact_str, puis établir la provenance des tables de src/unicode_data.rs.

- [x] **SRC-001-AD** Vérifier et joindre l’attribution de Rust pour le formatage numérique adapté dans compact_str 0.9.0.

### Reprise après SRC-001-AD

- Fichiers — A0 en série sur main depuis f78a816. Réservation du 17 décembre 2026 de 02:52 à 03:12 UTC (15 minutes de qualification et 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, audit_windows_notices.py, evaluation.md et notices/tokenizers-0.22.1/compact_str-0.9.0-rust-num-NOTICE.
- Tests — Python a vérifié l’empreinte de l’archive compact_str, la révision citée, l’en-tête du fichier Rust et l’identité binaire du LICENSE-MIT avec la notice de rayon. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` valide les 26 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian). INT-014 est livré et INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Identifier la provenance et la version des tables de src/unicode_data.rs dans l’archive compact_str 0.9.0, puis vérifier les mentions applicables.

- [x] **SRC-001-AE** Identifier les tables Unicode de compact_str 0.9.0 et joindre les mentions Rust et Unicode au lot Windows.

### Reprise après SRC-001-AE

- Fichiers — A0 en série sur main depuis 5d666ff. Réservation du 17 décembre 2026 de 02:55 à 03:15 UTC (15 minutes de qualification, 5 de revue), libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/compact_str-0.9.0-rust-unicode-NOTICE.
- Tests — Comparaison Python des quatre tableaux avec le commit d’introduction de compact_str et la source Rust déclarant Unicode 15.0.0. Les 1 247 entiers concordent. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` valide 10 notices installées et 27 pièces supplémentaires. Aucun original ouvert.
- Limites — Le lien nightly cité par compact_str ne fixe pas de révision. SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian).
- Suite — Vérifier l’archive dary_heap 0.3.8 contre le verrou de SRC-001-K et inventorier ses licences. Cette version apparaît dans tokenizers.pyd. INT-014 est livré et INT-015 attend OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-AF** Inventorier les licences de dary_heap 0.3.8 et joindre son texte MIT au lot Windows qualifié.

### Reprise après SRC-001-AF

- Fichiers — A0 en série sur main depuis 1d5ae53. Réservation du 17 décembre 2026 de 02:58 à 03:18 UTC, dont cinq minutes de revue, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/dary_heap-0.3.8-LICENSE-MIT-NOTICE.
- Tests — Python a contrôlé le SHA-256 du Cargo.lock de SRC-001-K et celui de l’archive, puis extrait les 1 023 octets de LICENSE-MIT. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve dary_heap 0.3.8 dans tokenizers.pyd et valide 10 notices installées et 28 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré et INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Vérifier les attributions et la licence de BinaryHeap dans les sources de Rust 1.89.0, version que le README de dary_heap désigne comme base de son implémentation.

- [x] **SRC-001-AG** Vérifier l’attribution de BinaryHeap et joindre la licence MIT de Rust 1.89.0 pour l’adaptation dans dary_heap 0.3.8.

### Reprise après SRC-001-AG

- Fichiers — A0 en série sur main depuis 4aeb108. Réservation du 17 décembre 2026 de 03:00 à 03:20 UTC, budget de 20 minutes dont cinq de revue, libérée après vérification. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/dary_heap-0.3.8-rust-binary-heap-NOTICE.
- Tests — Python a retrouvé le SHA-256 de l’archive de SRC-001-AF, vérifié la référence du README à Rust 1.89.0 et comparé la notice au LICENSE-MIT de cette révision. Sur copie isolée, `python -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve dary_heap 0.3.8 dans tokenizers.pyd et valide 10 notices installées et 29 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive de serde 1.0.225 à son entrée du verrou des bindings et examiner ses attributions. L’audit retrouve cette version dans tokenizers.pyd.

- [x] **SRC-001-AH** Vérifier l’archive de serde 1.0.225 et rattacher sa licence MIT au lot Windows qualifié.

### Reprise après SRC-001-AH

- Fichiers — A0 en série sur main depuis 6ecfd7f. Réservation du 17 décembre 2026 de 03:03 à 03:23 UTC, budget de 20 minutes dont cinq de revue, libérée après vérification. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/serde-1.0.225-NOTICE.
- Tests — Python a contrôlé les empreintes SHA-256 du Cargo.lock de SRC-001-K et de l’archive de serde, puis comparé les 1 023 octets de LICENSE-MIT à la notice de dary_heap. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve serde 1.0.225 dans tokenizers.pyd et valide 10 notices installées et 30 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive de serde_core 1.0.225 à son entrée du verrou des bindings et examiner ses attributions. Le graphe Windows relie serde à serde_core et le chemin de cette version apparaît dans tokenizers.pyd.

- [x] **SRC-001-AI** Vérifier l’archive de serde_core 1.0.225 et rattacher sa licence MIT au lot Windows qualifié.

### Reprise après SRC-001-AI

- Fichiers — A0 en série sur main depuis 2701b05. Réservation du 17 décembre 2026 de 03:05 à 03:25 UTC, dont cinq minutes de revue, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/serde_core-1.0.225-NOTICE.
- Tests — Python a contrôlé le SHA-256 du Cargo.lock de SRC-001-K, comparé l’archive Cargo au verrou et vérifié les 1 023 octets du LICENSE-MIT contre le texte joint. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve serde_core 1.0.225 dans tokenizers.pyd et valide 10 notices installées et 31 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré et INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive de serde_json 1.0.145 à son entrée du verrou des bindings et examiner ses attributions. L’audit retrouve le chemin de cette version dans tokenizers.pyd.

- [x] **SRC-001-AJ** Vérifier la licence MIT de serde_json 1.0.145 et joindre l’attribution de son module lexical au lot Windows qualifié.

### Reprise après SRC-001-AJ

- Fichiers — A0 en série sur main depuis febf187. Réservation du 17 décembre 2026 de 03:08 à 03:28 UTC, dont cinq minutes de revue, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/serde_json-1.0.145-NOTICE.
- Tests — Python a vérifié les SHA-256 du Cargo.lock et de l’archive, l’identité binaire du texte MIT et l’attribution dans src/lexical/mod.rs. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve serde_json 1.0.145 dans tokenizers.pyd et valide 10 notices installées et 32 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian). INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive de once_cell 1.21.3 à son entrée du verrou des bindings et examiner ses attributions. Le chemin de cette version apparaît dans tokenizers.pyd.

- [x] **SRC-001-AK** Vérifier la licence MIT du paquet once_cell 1.21.3 et identifier la provenance déclarée de son module de synchronisation.

### Reprise après SRC-001-AK

- Fichiers — A0 en série sur main depuis 1e6ec87. Réservation du 17 décembre 2026 de 03:10 à 03:30 UTC, budget de 20 minutes dont cinq de revue, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/once_cell-1.21.3-NOTICE.
- Tests — Python a contrôlé les empreintes du verrou SRC-001-K et de l’archive Cargo, comparé les 1 023 octets de LICENSE-MIT au texte joint et vérifié la référence à std::sync::Once dans src/imp_std.rs. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve once_cell 1.21.3 dans tokenizers.pyd et valide 10 notices installées et 33 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export clarifiés ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian). INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Remonter l’historique de src/imp_std.rs jusqu’à l’import de std::sync::Once, identifier la source Rust correspondante et vérifier les mentions à joindre pour cette adaptation.

- [x] **SRC-001-AL** Identifier l’import de std::sync::Once dans once_cell et rattacher l’attribution de Rust au texte MIT du lot Windows.

### Reprise après SRC-001-AL

- Fichiers — A0 en série sur main depuis ed92cc5. Réservation du 17 décembre 2026 de 03:13 à 03:33 UTC, budget de 20 minutes dont cinq de revue, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/once_cell-1.21.3-NOTICE.
- Tests — `git log --follow` puis `git show` identifient l’import 39c5a44. Python vérifie son ascendance dans v1.21.3, les 174 octets communs de Waiter et l’identité du LICENSE-MIT. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve once_cell et valide 10 notices installées et 33 pièces supplémentaires. Aucun original ouvert.
- Limites — La révision Rust exacte copiée reste inconnue. SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian). INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Confronter l’inventaire des notices au graphe Cargo Windows de SRC-001-K pour identifier les dépendances restantes, y compris celles sans chemin visible dans tokenizers.pyd.

- [x] **SRC-001-AM** Rapprocher les 101 paquets du graphe Cargo Windows des notices vérifiées et identifier les dépendances restant à examiner.

### Reprise après SRC-001-AM

- Fichiers — A0 en série sur main depuis cb15583. Réservation du 17 décembre 2026 de 03:16 à 03:36 UTC, budget de 20 minutes dont cinq de revue, libérée après contrôle. Ce suivi, worker/semantic/audit_windows_notices.py et worker/semantic/evaluation.md.
- Tests — Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` vérifie les empreintes et produit l’inventaire. Un contrôle PowerShell indépendant avec `Compare-Object` confirme la partition des 101 couples et le rattachement des 33 pièces. Pour 73 couples sans pièce, 17 ont un chemin visible et 56 restent sans chemin repéré. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. Deux composants de la chaîne Rust apparaissent hors graphe. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué sur la fidélité des légendes (2 détails sur 14 pour BLIP + Marian).
- Suite — Vérifier l’archive anstream 0.6.20 contre le verrou des bindings, examiner ses licences et rattacher les pièces applicables. INT-014 est livré. INT-015 attend OBJ-007, OBJ-008 et SEC-007.

- [x] **SRC-001-AN** Vérifier l’archive d’anstream 0.6.20 et rattacher sa licence MIT au lot Windows qualifié.

### Reprise après SRC-001-AN

- Fichiers — A0 en série sur main depuis 68c24c5. Réservation de 03:19 à 03:39 UTC le 17 décembre 2026, budget de 20 minutes dont cinq de revue, libérée après contrôle. Ce suivi, worker/semantic/evaluation.md, worker/semantic/audit_windows_notices.py et worker/semantic/notices/tokenizers-0.22.1/anstream-0.6.20-LICENSE-MIT-NOTICE.
- Tests — Python a contrôlé les SHA-256 du Cargo.lock et de l’archive, puis comparé les 1 062 octets de la notice au LICENSE-MIT amont. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve anstream dans tokenizers.pyd et valide 10 notices installées et 34 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Vérifier l’archive d’anstyle 1.0.11 contre le verrou des bindings et examiner ses licences. Cette version est l’un des 16 paquets encore sans pièce dont le chemin apparaît dans tokenizers.pyd.

- [x] **SRC-001-AO** Vérifier l’archive d’anstyle 1.0.11 et rattacher sa licence MIT au lot Windows qualifié.

### Reprise après SRC-001-AO

- Fichiers — A0 en série sur main depuis 96005a1. Réservation du 17 décembre 2026 de 03:22 à 03:42 UTC, budget de 20 minutes dont cinq de revue, libérée après contrôle. Ce suivi, worker/semantic/evaluation.md, worker/semantic/audit_windows_notices.py et worker/semantic/notices/tokenizers-0.22.1/anstyle-1.0.11-LICENSE-MIT-NOTICE.
- Tests — Python a vérifié le SHA-256 du Cargo.lock de SRC-001-K, comparé l’archive au checksum d’anstyle et confirmé l’identité des 1 062 octets de LICENSE-MIT. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve le chemin de version dans tokenizers.pyd et valide 10 notices installées et 35 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Vérifier l’archive d’anstyle-parse 0.2.7 contre le verrou des bindings et examiner ses licences. Son chemin apparaît dans tokenizers.pyd et le paquet figure parmi les 15 encore sans pièce dont le chemin est visible.

- [x] **SRC-001-AP** Vérifier la licence MIT d’anstyle-parse 0.2.7, la rattacher au lot Windows et identifier le fork déclaré de vte.

### Reprise après SRC-001-AP

- Fichiers — A0 en série sur main depuis d7c1cc2. Réservation du 17 décembre 2026 de 03:24 à 03:44 UTC, budget de 20 minutes dont cinq de revue, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/anstyle-parse-0.2.7-LICENSE-MIT-NOTICE.
- Tests — Python a contrôlé les empreintes du verrou SRC-001-K et de l’archive Cargo, puis comparé les 1 062 octets de la notice au LICENSE-MIT amont. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve anstyle-parse dans tokenizers.pyd et valide 10 notices installées et 36 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. Le README identifie vte comme origine du fork. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Retrouver la révision de vte à l’origine du fork d’anstyle-parse, comparer les sources reprises et vérifier les mentions à joindre au lot Windows.

- [x] **SRC-001-AQ** Identifier vte 0.11.0 comme base du fork et joindre l’attribution de Joe Wilm et des contributeurs au lot Windows.

### Reprise après SRC-001-AQ

- Fichiers — A0 en série sur main depuis d55a48d. Réservation du 17 décembre 2026 de 03:27 à 03:47 UTC, budget de 20 minutes dont cinq de revue, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/anstyle-parse-0.2.7-vte-LICENSE-MIT-NOTICE.
- Tests — Python a contrôlé le SHA-256 de l’archive Cargo et comparé quatre sources au tag. `git merge-base --is-ancestor` confirme l’ascendance de la fusion. La comparaison de params.rs retrouve 136 lignes consécutives de vte. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` valide 10 notices installées et 37 pièces supplémentaires, dont les deux notices d’anstyle-parse. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive Cargo de console 0.15.11 au verrou des bindings et examiner ses mentions. Le paquet figure parmi les 14 dépendances sans pièce dont le chemin apparaît dans tokenizers.pyd.

- [x] **SRC-001-AR** Vérifier l’archive de console 0.15.11 et rattacher sa licence MIT au lot Windows qualifié.

### Reprise après SRC-001-AR

- Fichiers — A0 en série sur main depuis 6029c12. Réservation du 17 décembre 2026 de 03:30 à 03:45 UTC, budget de 15 minutes, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/console-0.15.11-LICENSE-NOTICE.
- Tests — Python a contrôlé le SHA-256 du Cargo.lock de SRC-001-K et celui de l’archive, puis comparé les 1 112 octets du LICENSE à la notice. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve console dans tokenizers.pyd et rattache sa notice au paquet attendu. Aucun original ouvert.
- Limites — SRC-001 reste en REVIEW pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive Cargo d’env_filter 0.1.3 au verrou des bindings et examiner ses mentions. Son chemin apparaît dans tokenizers.pyd parmi les 13 paquets encore sans pièce dont le chemin est visible.

- [x] **SRC-001-AS** Vérifier l’archive d’env_filter 0.1.3 et rattacher sa licence MIT au lot Windows.

### Reprise après SRC-001-AS

- Fichiers — A0 en série sur main depuis 4ecf243. Réservation du 17 décembre 2026 de 03:32 à 03:47 UTC, budget de 15 minutes, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/env_filter-0.1.3-LICENSE-MIT-NOTICE.
- Tests — Python a contrôlé les empreintes SHA-256 du verrou et de l’archive Cargo, puis comparé la notice octet pour octet au LICENSE-MIT. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve le chemin dans tokenizers.pyd et rattache la notice à env_filter 0.1.3. Aucun original ouvert.
- Limites — SRC-001 reste en revue pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive d’env_logger 0.11.8 à l’entrée du verrou des bindings, puis examiner ses mentions. Son chemin est visible dans tokenizers.pyd.

- [x] **SRC-001-AT** Vérifier l’archive d’env_logger 0.11.8 et rattacher sa licence MIT au lot Windows qualifié.

### Reprise après SRC-001-AT

- Fichiers — A0 en série sur main depuis fce328b. Réservation du 17 décembre 2026 de 03:35 à 03:47 UTC, budget de 12 minutes, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/env_logger-0.11.8-LICENSE-MIT-NOTICE.
- Tests — Python a contrôlé les SHA-256 du verrou et de l’archive et comparé la notice octet pour octet au LICENSE-MIT amont. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve env_logger dans tokenizers.pyd et vérifie 40 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en revue pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Comparer l’archive Cargo de futures-channel 0.3.31 au verrou des bindings et examiner ses mentions. Son chemin est visible dans tokenizers.pyd parmi les 11 paquets encore sans pièce dont le chemin est repéré.

- [x] **SRC-001-AU** Rattacher la licence MIT de futures-channel 0.3.31 et les conditions de redistribution de sa file MPSC au lot Windows qualifié.

### Reprise après SRC-001-AU

- Fichiers — A0 en série sur main depuis c33ebdc. Réservation du 17 décembre 2026 de 03:37 à 03:47 UTC (10 minutes), libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et les deux notices futures-channel-0.3.31 dans notices/tokenizers-0.22.1.
- Tests — Python a vérifié les SHA-256 du Cargo.lock et de l’archive Cargo puis comparé les deux copies aux octets amont. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve le paquet dans tokenizers.pyd, lui rattache les deux notices et valide 42 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en revue pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive Cargo d’indicatif 0.17.11 au verrou des bindings et examiner ses mentions. C’est le premier des dix paquets encore sans pièce dont le chemin est visible dans l’extension.

- [x] **SRC-001-AV** Rattacher la notice MIT d’indicatif 0.17.11 à l’extension tokenizers du lot Windows qualifié.

### Reprise après SRC-001-AV

- Fichiers — A0 en série sur main depuis f7b1f9c. Réservation du 17 décembre 2026 de 03:40 à 03:48 UTC, budget de huit minutes, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/indicatif-0.17.11-LICENSE-NOTICE.
- Tests — Python a contrôlé les SHA-256 du Cargo.lock et de l’archive Cargo, puis comparé la notice octet pour octet au LICENSE. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve indicatif dans tokenizers.pyd, lui rattache sa notice et vérifie 10 notices installées et 43 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en revue pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive Cargo de jiff 0.2.15 au verrou des bindings et examiner ses mentions. Son chemin est visible dans l’extension et sa notice reste à documenter.

- [x] **SRC-001-AW** Rattacher la notice MIT de jiff 0.2.15 à l’extension tokenizers du lot Windows qualifié.

### Reprise après SRC-001-AW

- Fichiers — A0 en série sur main depuis bcc3145ac53707e2c28dbe3881e3a2de585334b9. Réservation du 17 décembre 2026 de 03:42 à 03:48 UTC, budget de six minutes, libérée après contrôle. Ce suivi et, sous worker/semantic, evaluation.md, audit_windows_notices.py et notices/tokenizers-0.22.1/jiff-0.2.15-LICENSE-MIT-NOTICE.
- Tests — Python a vérifié le SHA-256 du Cargo.lock de SRC-001-K, celui de l’archive et l’identité de la notice avec LICENSE-MIT. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve le chemin de jiff dans tokenizers.pyd et sa notice dans l’inventaire. L’audit vérifie 10 notices installées et 44 pièces supplémentaires. Aucun original ouvert.
- Limites — SRC-001 reste en revue pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Comparer l’archive Cargo de ndarray 0.16.1 au verrou des bindings, puis examiner ses licences et mentions tierces. Son chemin est le premier des huit encore visibles sans pièce rattachée.

- [x] **SRC-001-AX** Rattacher la licence MIT de ndarray 0.16.1 et la notice SciPy de son exemple documentaire au lot Windows qualifié.

### Reprise après SRC-001-AX

- Fichiers — A0 en série sur main depuis 0d03f09. Réservation du 17 décembre 2026 de 03:45 à 03:48:30 UTC, budget de 3 min 30 s, libérée après validation. Ce suivi, worker/semantic/evaluation.md, worker/semantic/audit_windows_notices.py et les deux notices ndarray-0.16.1 dans worker/semantic/notices/tokenizers-0.22.1.
- Tests — Python a vérifié les SHA-256 du Cargo.lock et de l’archive, l’identité de LICENSE-MIT et le texte du bloc SciPy. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve ndarray dans tokenizers.pyd et lui rattache les deux notices. L’audit valide 46 pièces supplémentaires et rattache au moins une pièce à 38 des 101 paquets. Aucun original ouvert.
- Limites — SRC-001 reste en revue pour la redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. Pour OBJ-008, BLIP + Marian conserve 2 détails sur 14. INT-014 est livré. OBJ-007, OBJ-008 et SEC-007 restent ouverts pour INT-015.
- Suite — Vérifier l’archive Cargo de numpy 0.25.0 contre le verrou des bindings et examiner ses mentions. C’est le premier des sept paquets encore sans pièce dont le chemin est visible dans tokenizers.pyd.

- [x] **SRC-001-AY** Rattacher la licence BSD-2-Clause de la crate numpy 0.25.0 à l’inventaire du lot Windows qualifié.

### Reprise après SRC-001-AY

- Fichiers — A0 en série sur main depuis 55d0606. Réservation du 17 décembre 2026 à 03:47:50 UTC, 40 secondes pour l’archive puis clôture sur la réserve de 15 minutes (échéance 04:03:30 UTC). Chemins libérés après contrôle : ce suivi, worker/semantic/evaluation.md, worker/semantic/audit_windows_notices.py et worker/semantic/notices/tokenizers-0.22.1/numpy-0.25.0-LICENSE-NOTICE.
- Tests — Python a contrôlé les empreintes du verrou de SRC-001-K et de l’archive, puis comparé la notice octet par octet au LICENSE. Sur copie isolée, `python -X utf8 -B worker/semantic/audit_windows_notices.py target/dist004-051f3ab8a68b4046bea2c80c303796a8` retrouve numpy dans tokenizers.pyd et rattache sa notice. Résultat : 47 pièces supplémentaires, 39 paquets sur 101 avec pièce. Aucun original ouvert.
- Limites — SRC-001 reste en revue pour redistribution. OBJ-001 attend des droits d’export établis ou une conversion traçable, puis une mesure indépendante. OBJ-008 reste bloqué avec 2 détails conservés sur 14 pour BLIP + Marian. INT-014 est livré ; INT-015 attend OBJ-007, OBJ-008 et SEC-007.
- Suite — Audit de pyo3 0.25.1 suspendu le 17 décembre sur décision de l’utilisateur. Reprendre par l’examen technique de SRC-001-H pour décider de l’usage local des encodeurs ONNX. En parallèle, mesurer la détection sur des scènes indépendantes et comparer les légendes au seuil de fidélité d’OBJ-008.

- [x] **OBJ-001** Décision d’adoption de RT-DETR pour l’usage local, critères de sortie acquis.

### Reprise après OBJ-001

- Fichiers — `docs/action-plan/implementation-plan.md` (fiche, statut DONE, compteurs), `passation.md`.
- Tests — `python -X utf8 docs/action-plan/status-v1.py` donne 78/160 DONE. Critères acquis par `cfbfe2f`, `6c0356c`, `a7c5766`, `89b644b`, `da344ef`.
- Limites — Fragmentations sous occultation consignées, corrigeables par OBJ-007. Une seule catégorie de véhicule indépendante. Redistribution en pause.
- Suite — OBJ-002 puis OBJ-003, avec OBJ-004 en parallèle.

- [x] **SRC-001** Décision d’adoption de SigLIP 2 pour l’usage local, critères de sortie acquis.

### Reprise après SRC-001

- Fichiers — `docs/action-plan/implementation-plan.md` (fiche, statut DONE, compteurs), `passation.md`.
- Tests — `python -X utf8 docs/action-plan/status-v1.py` donne 78/160 DONE. Critères acquis par `12c0e80` (20/20 contre 10 BM25), `9e3ae5b` (ONNX sous LPAC), `d4031a6` (mémoire).
- Limites — Corpus de trente vues corrélées. Redistribution en pause.
- Suite — SRC-002 puis OBJ-005, SRC-003 et SRC-004.

- [x] **OBJ-002-A** Post-traitement du détecteur renvoyant zéro à N détections par vue.

### Reprise après OBJ-002-A

- Fichiers — `worker/objects/detections.py`, `worker/objects/test_detections.py` (`3b4630b60239415d083bba8b360178189ea5ecb2`).
- Tests — `python -X utf8 -B -m unittest discover -s worker/objects` : 20 tests OK, dont 6 nouveaux sur tenseurs synthétiques (zéro, un, plusieurs classes, quatre occurrences, tenseur non fini).
- Limites — OBJ-002 reste TODO : `evaluation_native.infer` garde sa copie de la logique et le worker de production n’appelle pas encore `detections()`. Pas de NMS.
- Suite — Brancher `detections()` dans le worker de production, valider sous LPAC, puis OBJ-003 et OBJ-004.

- [x] **IDX-013-A** Point de reprise persistant du dernier lot validé pour l’indexeur.

### Reprise après IDX-013-A

- Fichiers — `crates/indexer/src/resume.rs`, `src/lib.rs`, `tests/resume.rs` (`7e578751c0dcc8313a122b6138db36c72c8c16e1`).
- Tests — `cargo test --locked --manifest-path crates/indexer/Cargo.toml` OK (4 nouveaux tests : reprise sans rejeu, absence, corruption, autre tâche). Fmt et Clippy strict OK dans le worktree.
- Limites — IDX-013 reste TODO : pas de raccordement aux événements ni au job d’import, pas de fsync, un seul compteur de lots par tâche.
- Suite — Raccorder le point de reprise à la boucle d’import (IDX-008 puis IDX-002).

- [x] **SRC-002-A** Encodeur d’aperçu : vecteur L2-normalisé avec identifiant de modèle, révision et clé d’invalidation.

### Reprise après SRC-002-A

- Fichiers — `worker/semantic/encode_images.py`, `worker/semantic/test_encode_images.py` (`85cb2598a0a37ba55e6abb4334b88129120daa30`).
- Tests — `python -m pytest semantic/test_encode_images.py -q` depuis `worker/` : 5 réussis, 1 ignoré (ONNX réel). Session factice : norme 1, image inchangée → même vecteur et même clé, contenu ou révision modifiés → clé différente, embedding nul refusé.
- Limites — SRC-002 reste TODO : encodeur ONNX CPU réel non rejoué (test ignoré sans `SIGLIP2_VISION_ONNX`), prétraitement copié de `windows_onnx_corpus.py`, pas de publication CAT-007 ni de raccordement au worker.
- Suite — Rejouer l’égalité exacte sur l’ONNX CPU qualifié, publier le vecteur par révision via CAT-007, puis OBJ-005.

- [x] **OBJ-002-B** Le chemin d’inférence natif du détecteur délègue son post-traitement à `detections()` (0..N détections).

### Reprise après OBJ-002-B

- Fichiers — `worker/objects/evaluation_native.py`, `detections.py`, `test_evaluation_native.py` (`ebe91007752515a4a617aa80aaff8e2f6a85b32c`).
- Tests — `python -X utf8 -B -m unittest discover -s worker/objects` : 24 tests OK, dont zéro, une et plusieurs détections via `open_detector().infer` avec session ONNX simulée.
- Limites — OBJ-002 reste TODO : pas de rejeu LPAC ni DirectML ni comparaison aux JSON archivés ; `detections.py` doit être livré à côté de `evaluation_native.py` dans le runtime LPAC (recette non mise à jour) ; tri stable des scores égaux.
- Suite — Rejouer la recette LPAC avec `detections.py` présent pour clore OBJ-002, puis OBJ-003 (CAT-007) et OBJ-006 avec OBJ-004.

- [x] **IDX-013-B** Boucle par lots avec arrêt coopératif et reprise après le dernier lot validé.

### Reprise après IDX-013-B

- Fichiers — `crates/indexer/src/resume.rs`, `src/lib.rs`, `tests/batches.rs` (`5d1afb5b67cf5750eadd3efb10bd513a2455dfdb`).
- Tests — `cargo test --locked --manifest-path crates/indexer/Cargo.toml` OK ; fmt et Clippy strict OK dans le worktree. Dix entrées synthétiques, lots de 3, arrêt après 2 lots, reprise sans rejeu, ensemble final `0..10` sans doublon.
- Limites — IDX-013 reste TODO : `process_in_batches` n’est branchée sur aucun import réel ni sur les événements REQ-API-003 ; pas de simulation d’arrêt brutal au milieu d’un lot (le lot est rejoué) ; batch_size 0 ramené à 1.
- Suite — Brancher `process_in_batches` à l’import (IDX-008 puis IDX-002) et exposer pause/reprise par les événements.

- [x] **OBJ-004-A** Table de libellés français indexée par identifiant de classe stable.

### Reprise après OBJ-004-A

- Fichiers — `worker/objects/labels_fr.py`, `worker/objects/test_labels_fr.py` (`077aed6e31dc2f80a26757d9b05b7886d996d514`).
- Tests — `python -X utf8 -B -m unittest discover -s worker/objects` : 24 tests OK (4 nouveaux : complétude des 80 classes, identifiants connus, contrôle des défauts injectés, libellé modifié sans changer l’identifiant). Les 12 couples identifiant/classe présents dans les `resultats-rt-detr*.json` concordent avec la table.
- Limites — OBJ-004 reste TODO : seuls 12 identifiants sont confirmés par des résultats archivés, le `id2label` du modèle n’est pas disponible localement ; libellés au singulier (ex. « ballon »), non relus par un francophone ; pas de raccordement à OBJ-006.
- Suite — Confirmer l’ordre des 80 classes contre le `config.json` du modèle adopté, puis fusionner les libellés dans OBJ-006 avec OBJ-003 et OBJ-005.

- [x] **SRC-002-B** Égalité exacte du vecteur d’image rejouée sur l’encodeur ONNX CPU réel.

### Reprise après SRC-002-B

- Fichiers — `worker/semantic/test_encode_images.py` (`3a377842e3621df6b9f6aa8a39fc907f3094cbdd`).
- Tests — `python -X utf8 -m pytest semantic/test_encode_images.py -q` depuis `worker/` : 5 réussis et 1 ignoré sans `SIGLIP2_VISION_ONNX` ; 6 réussis avec le graphe `pixel_values.onnx` CPU : même image → vecteur strictement égal, norme 1, même clé ; un pixel modifié → autre clé et autre vecteur.
- Limites — SRC-002 reste TODO : une machine, un processus, fournisseur CPU ; empreinte du graphe utilisé (dossier de qualification DIST-004) non comparée à celle de SRC-001-D ; images synthétiques ; pas de publication CAT-007.
- Suite — Publier le vecteur par révision via CAT-007, puis OBJ-005 et SRC-004.

- [x] **GEO-001-A** Normalisation des coordonnées GPS en degrés décimaux signés, sans position fictive.

### Reprise après GEO-001-A

- Fichiers — `crates/geo/src/gps.rs`, `crates/geo/src/lib.rs`, `crates/geo/tests/gps.rs` (`1c4df86d8949d9e66d17087e7633310aa5cc66f0`).
- Tests — `cargo test --locked --manifest-path crates/geo/Cargo.toml` : 5 tests existants et 5 tests `gps` réussis ; fmt et Clippy strict OK. Couvre hémisphères S/O, bornes ±90/±180, absence, (0,0), axe unique, référence manquante ou invalide, valeurs non finies.
- Limites — GEO-001 reste TODO : `normalize_gps` n’est branchée ni sur l’indexeur (`metadata.rs` garde sa propre conversion, moins stricte sur la référence) ni sur le catalogue ; un (0,0) réellement mesuré est traité comme une absence.
- Suite — Brancher `normalize_gps` à l’import des métadonnées, puis GEO-002 et suivants.

- [x] **IDX-008-A** Aperçu JPEG intégré des RAW (TIFF, RAF) choisi en lecture seule, modèle non pris en charge signalé.

### Reprise après IDX-008-A

- Fichiers — `crates/indexer/src/decode/raw.rs`, `crates/indexer/src/decode.rs`, `crates/indexer/tests/raw.rs` (`bcea375c2a488b125186d59adfde5968bfc17d34`).
- Tests — `cargo test --locked --manifest-path crates/indexer/Cargo.toml` OK (5 tests `raw` sur TIFF synthétiques : plus grand aperçu entre IFD0 et SubIFD, aperçu unique, sans aperçu, CR3 et boucle d’IFD en `Unsupported`, fichier tronqué, source inchangée) ; fmt et Clippy strict OK. Rejoué par A0 dans le worktree.
- Limites — IDX-008 reste TODO : pas de décodage LibRaw (aucune dépendance native), CR3 et MakerNote non lus, orientation de l’IFD0 non appliquée, aucun vrai RAW testé, aperçu choisi par octets.
- Suite — Décodage de repli LibRaw, raccordement à la galerie (INT-001) et recette QA-002 sur copies de RAW isolées.

- [x] **DIST-004-C** Vérification du runtime Python embarqué copié, lancé sans Python système visible.

### Reprise après DIST-004-C

- Fichiers — `worker/distribution/verify-runtime.ps1` (`94f36e39be5f7e4a1e3fff7b47350c1bd84f889f`).
- Tests — `pwsh -NoProfile -File worker/distribution/verify-runtime.ps1 -Runtime <worker-runtime préparé>` : code 0, négociation `hello` V1 réussie avec environnement vidé (CPython 3.12.10, `sys.prefix` dans la copie) ; sur un dossier sans `python.exe` : échec attendu. Rejoué par A0.
- Limites — DIST-004 reste TODO : script autonome, non câblé dans la CI ni dans `prepare-runtime.ps1` ; le worker testé est celui de la préparation du runtime ; pas de paquet installé ni de poste vierge.
- Suite — Câbler la vérification après `prepare-runtime.ps1`, puis DIST-005 (installateur) quand les prérequis sont DONE.

- [x] **OBJ-002-C** Détecteur RT-DETR réel rejoué avec `detections()` : 0 à 5 détections par vue, concordance avec les résultats archivés.

### Reprise après OBJ-002-C

- Fichiers — `worker/objects/resultats-rt-detr-detections-cpu.json`, fiche OBJ-002 du plan, compteurs (79/160).
- Tests — Copie isolée du runtime OBJ-001-M avec `evaluation_native.py` et `detections.py`, CPUExecutionProvider, 20 vues : 20 concordantes sur les 32 régions archivées, aucune en trop ou manquante, IoU minimale 0,99964 ; deux vues et deux témoins négatifs sans détection, jusqu’à 5 détections sur une vue. Tests unitaires `worker/objects` rejoués ci-dessous.
- Limites — Rejeu hors LPAC (CPU) ; le fournisseur DirectML et le confinement n’ont pas été rejoués ; `detections.py` doit être livré à côté d’`evaluation_native.py` dans le runtime.
- Suite — OBJ-003 : enregistrer zones et scores par CAT-007, puis OBJ-006 avec OBJ-004 et OBJ-005.

- [x] **OBJ-003-A** Zones normalisées avec score, libellé français et provenance prêtes à publier.

### Reprise après OBJ-003-A

- Fichiers — `worker/objects/regions.py`, `worker/objects/test_regions.py` (`d606d3c95da2e541ee1010e4a40dfbf178f24264`).
- Tests — `python -X utf8 -B -m unittest discover -s worker/objects` : 35 tests OK dont 7 nouveaux (zéro détection, plusieurs, zone rognée ou écartée, paysage et portrait, aller-retour < 1e-6, superposition sur un aperçu de taille différente). Rejoué par A0.
- Limites — OBJ-003 reste TODO : rien n’est écrit dans le catalogue (sérialisation en `payload_json` d’une `Analysis` de kind `objects` et `PublishAnalysis` à faire) ; `photo_region_notes` n’a ni score ni provenance ; `analysis_id` fourni par l’appelant ; dimensions de l’aperçu orienté à fournir.
- Suite — Publier les zones via CAT-007 depuis le worker, puis OBJ-006 avec OBJ-004 et OBJ-005.

- [x] **SRC-003-A** Encodeur de phrases françaises : vecteur L2-normalisé, clé d’invalidation et contrôle de compatibilité avec le vecteur image.

### Reprise après SRC-003-A

- Fichiers — `worker/semantic/encode_texts.py`, `worker/semantic/test_encode_texts.py` (`964222832394bb701469d3b575b8b58766174b62`).
- Tests — `python -X utf8 -m pytest semantic/test_encode_texts.py semantic/test_encode_images.py -q` depuis `worker/` : 11 réussis, 2 ignorés ; avec `SIGLIP2_TEXT_ONNX` sur le graphe CPU : 7 réussis (forme 768, norme 1, reproductibilité). Rejoué par A0.
- Limites — SRC-003 reste TODO : pas d’égalité avec les vecteurs PyTorch de référence, pas de normalisation Unicode de la clé, aucun branchement au stockage ni au worker.
- Suite — Comparer aux vecteurs de référence du corpus SRC-001, puis brancher au worker (SRC-004).

- [x] **IDX-015-A** Empreinte perceptuelle dHash 64 bits, distance de Hamming, échec de décodage distinct de l’absence.

### Reprise après IDX-015-A

- Fichiers — `crates/indexer/src/phash.rs`, `crates/indexer/src/lib.rs`, `crates/indexer/tests/phash.rs` (`261d4be78a4548cac5ba0385fec3e131ee63e155`).
- Tests — `cargo test --locked --manifest-path crates/indexer/Cargo.toml` OK (4 tests `phash` : identique 0, moitié + JPEG 70 ≤ 10, sans rapport > 10, `DecodeFailed` ≠ `Absent`) ; fmt et Clippy strict OK. Rejoué par A0.
- Limites — IDX-015 reste TODO : pas de stockage dans la base dérivée, seuil 10 non mesuré sur photos réelles, pas branché sur `decode_original`.
- Suite — Stocker l’empreinte dans la base dérivée (CAT-009) et mesurer le seuil sur copies isolées.

- [x] **OBJ-003-B** Publication et relecture catalogue des zones d’objets avec score et provenance prouvées.

### Reprise après OBJ-003-B

- Fichiers — `crates/catalog/tests/object_regions.rs` (`b626a2ccc95d9ad8418fe0ed3f666ee0a9c2afc9`).
- Tests — `cargo test --locked --manifest-path crates/catalog/Cargo.toml` : 33 unitaires et 3 d’intégration OK ; fmt OK. Publication de 2 zones, relecture identique, idempotence, résultat tardif refusé après `ReviseFile`, `RegionNote` conservée. Rejoué par A0.
- Limites — OBJ-003 reste TODO : `payload_json` opaque (aucune validation 0..1 ni provenance par zone côté catalogue) ; pas de table de zones d’objets ni de fusion avec `RegionNote` ; JSON copié à la main, `regions.py` non rejoué avec le catalogue ; pas de publication depuis le worker de production.
- Suite — Brancher la publication depuis le worker (A0, Tauri), puis OBJ-006 avec OBJ-004 et OBJ-005.

- [x] **SRC-002-C** Publication et relecture catalogue du vecteur d’image par révision de contenu prouvées.

### Reprise après SRC-002-C

- Fichiers — `crates/catalog/tests/image_vectors.rs` (`a381d0ff9a43a6128187334368d24f7977b138de`).
- Tests — `cargo test --locked --manifest-path crates/catalog/Cargo.toml` : 33 unitaires et 1 d’intégration OK ; fmt OK. Vecteur 768 flottants relu à l’identique, republication idempotente, contenu changé → nouvelle entrée sans toucher l’ancienne, résultat tardif refusé. Rejoué par A0.
- Limites — SRC-002 reste TODO : `payload_json` opaque (dimension, norme, clé non contrôlées par Rust) ; la clé d’invalidation est dans le payload ; vecteur synthétique, `encode_images.py` non relié au catalogue ; pas de publication depuis le worker de production.
- Suite — Brancher la publication depuis le worker (A0, Tauri), puis OBJ-005 et SRC-004.

- [x] **DIST-004-D** Vérification du runtime embarqué câblée à la fin de la préparation du runtime.

### Reprise après DIST-004-D

- Fichiers — `worker/distribution/prepare-runtime.ps1` (`4f221f3bdbb3a4ae04c4692890e797865a48691c`).
- Tests — Analyse syntaxique PowerShell de `prepare-runtime.ps1` : 0 erreur ; `verify-runtime.ps1 -Runtime <dossier vide>` : échec attendu, code 1, qui interrompt la préparation (`$ErrorActionPreference = 'Stop'`).
- Limites — DIST-004 reste TODO : le chemin de succès de bout en bout n’a pas été exécuté (archive CPython 3.12.10 embarquée absente, aucun runtime préparé) ; aucun test automatisé ; pas de CI ni de poste vierge.
- Suite — Rejouer `prepare-runtime.ps1` avec l’archive CPython sur l’hôte, puis DIST-005 (installateur) quand les prérequis sont DONE.

- [x] **OBJ-003-C** Zones d’objets validées et sérialisées en `payload_json` prêt à publier.

### Reprise après OBJ-003-C

- Fichiers — `worker/objects/payload.py`, `worker/objects/test_payload.py` (`1d3b96d`).
- Tests — `python -X utf8 -B -m unittest discover -s worker/objects` : 42 tests OK dont 7 nouveaux (aller-retour depuis `regions()`, liste vide, bornes, provenance, libellé, `class_id`, revalidation, concordance exacte avec la constante ZONES du test catalogue). Rejoué par A0.
- Limites — OBJ-003 reste TODO : concordance avec le catalogue vérifiée sur une chaîne recopiée, pas par un `PublishAnalysis` réel ; pas de publication depuis le worker de production ; tolérance de 1e-9 choisie pour les arrondis.
- Suite — Brancher la publication depuis le worker (A0, Tauri), puis OBJ-006 avec OBJ-004 et OBJ-005.

- [x] **SRC-002-D** Vecteur d’image validé et sérialisé en `payload_json` prêt à publier, relu avec contrôle de clé.

### Reprise après SRC-002-D

- Fichiers — `worker/semantic/vector_payload.py`, `worker/semantic/test_vector_payload.py` (`0628ce2d205f02adfbefed293ae7cf9da1a066de`).
- Tests — `python -X utf8 -m pytest semantic -q` depuis `worker/` : 21 réussis, 2 ignorés (sans ONNX). Aller-retour float32 exact, dimension, NaN, norme, champs manquants, clé périmée. Rejoué par A0.
- Limites — SRC-002 reste TODO : concordance avec Rust vérifiée sur la forme seulement (pas de `cargo test` croisé) ; vecteurs synthétiques ; pas de publication depuis le worker de production.
- Suite — Brancher la publication depuis le worker (A0, Tauri), puis OBJ-005 et SRC-004.

- [x] **GEO-001-B** Normalisation GPS stricte branchée à l’import des métadonnées de l’indexeur.

### Reprise après GEO-001-B

- Fichiers — `crates/indexer/src/metadata.rs`, `crates/indexer/Cargo.toml`, `crates/indexer/Cargo.lock`, `crates/indexer/tests/gps_import.rs`, `crates/indexer/tests/metadata.rs`, `crates/indexer/tests/reconcile.rs` (`5c6b38e`).
- Tests — `cargo test --locked --manifest-path crates/indexer/Cargo.toml` : tous les binaires OK (3 nouveaux tests `gps_import` : hémisphères, référence invalide ou hors bornes → absence, (0,0) et absence) ; fmt et Clippy strict OK. Rejoué par A0 (tests et fmt).
- Limites — GEO-001 reste TODO : (0,0) et valeur négative avec référence S/O deviennent des absences, deux attentes existantes (`metadata.rs`, `reconcile.rs`) ont changé en conséquence ; XMP-exif et Composite acceptent une valeur signée sans référence ; DMS non utilisé ; aucune photo réelle ; catalogue non branché.
- Suite — Stocker la position normalisée dans le catalogue, puis GEO-002 et suivants.

- [x] **OBJ-003-D** Publier les régions normalisées du détecteur local avec leurs scores, leurs libellés français et leur provenance, puis vérifier le refus d’une réponse périmée.

### Reprise après OBJ-003-D

- Fichiers — A0 a réservé à 19:29 UTC sur `6878eec` le worktree `.worktrees/obj-003-d`, `src-tauri/src/worker.rs`, `src-tauri/src/worker/{windows,objects,detector_revision_test}.rs`, `worker/core/__main__.py`, `worker/objects/{evaluation_native,regions,stdio_detector}.py`, la recette et le suivi. Exécution en série avec RTX 3090 pour les recettes natives, budget indicatif de 20 000 tokens jusqu’à 20:30 UTC, réserve globale à 21:13:20 UTC et fin de session avant 21:28:20 UTC. Réservation libérée après vérification.
- Tests — Point de reprise à 19:38 UTC. `python -X utf8 -B -m unittest discover -s worker/objects` donne 42 succès et `python -X utf8 -B -m pytest tests -q -p no:cacheprovider` depuis `worker` en donne 34. `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --lib` donne 32 succès et 10 ignorés avec le verrou de recette actualisé. Sur l’hôte Windows, `worker/objects/qualify-prepared.ps1 -PublishedRegions -QualificationRoot <copie>` vérifie les 80 classes, publie deux zones « avion », refuse leur republication pour la révision 1 et relit le résultat vide de la révision 2 après réouverture. `-FormationBatch` reproduit les sorties brutes sur la formation, l’occultation et le ciel. Les manifestes des copies (noms, tailles, SHA-256, dates de modification, attributs et ACL) concordent.
- Limites — OBJ-003 reste ouvert pour la superposition dans la fiche. La recette démarre le worker pour deux dérivés isolés et passe par CAT-007. Le raccordement au déclenchement dans Tauri reste ouvert. Le test LPAC exige l’exécution sur l’hôte. Le verrou Tauri de la base omet la dépendance GEO-001-B. Il a été régénéré hors ligne dans le seul worktree pour les tests, hors du commit OBJ-003-D. Les usages locaux incertains restent en attente.
- Suite — Relier le lanceur d’objets au profil applicatif pour produire et nettoyer les aperçus et publier depuis Tauri, puis qualifier la superposition. Poursuivre SRC-002 et OBJ-005 pour débloquer OBJ-006, OBJ-007 et INT-015-OBJETS.

- [x] **OBJ-004** Valider les 80 libellés français du détecteur sur les identifiants stables de la configuration locale qualifiée.

### Reprise après OBJ-004

- Fichiers — `docs/action-plan/implementation-plan.md`, `docs/action-plan/todo-priorites.md`. A0 a réservé ces deux chemins à 19:42 UTC sur `c70aee3`, en série, pour une qualification sans GPU, avec un budget indicatif de 6 000 tokens et une échéance à 19:55 UTC. Réservation libérée après vérification.
- Tests — `python -X utf8 -B -m unittest discover -s worker/objects -v` donne 42 succès. `python -X utf8 -B target/priorites/obj-004-c70aee3-verifier.py target/priorites/obj-003-d-6878eec-native` confirme le SHA-256 attendu de `config.json` et l’égalité exacte de `id2label` avec les 80 classes de `labels_fr.py`. `PreparedDetector.infer_batch` restitue les 80 couples sur des détections synthétiques. Remplacer « chat » par « minou » préserve l’identifiant 15 et tous les autres champs. Le rapport OBJ-003-D relu contient deux régions `4 · avion` pour la même révision RT-DETR. `python -X utf8 docs/action-plan/status-v1.py` donne 80/160 DONE.
- Limites — Qualification de la table et du format des résultats. L’inférence native reste couverte par la preuve OBJ-003-D. Aucun fichier photo ouvert ni modifié pendant cette validation. Le déclenchement dans Tauri, la superposition et la fusion des tags restent ouverts.
- Suite — Raccorder le lanceur RT-DETR au profil applicatif et publier depuis Tauri pour OBJ-003, puis vérifier la superposition. SRC-002 peut avancer indépendamment avant OBJ-005. OBJ-006 reprend après OBJ-003 et OBJ-005.

- [x] **OBJ-003-E** Déclencher RT-DETR depuis Tauri, transmettre l’aperçu orienté par flux et publier les régions dans le catalogue.

### Reprise après OBJ-003-E

- Fichiers — A0 a réservé à 19:45 UTC sur 6bfea5bc3b215f9fe8419348d9394e9534e71cce le worktree .worktrees/obj-003-e, la lecture de révision dans crates/catalog, Library, la commande Tauri analyze_photo_objects, le transport et la recette RT-DETR, ainsi que le suivi. Exécution en série avec DirectML pour la recette native, budget indicatif de 24 000 tokens jusqu’à 20:40 UTC. Le verrou Tauri est resynchronisé avec la dépendance GEO-001-B déjà présente. Réservation libérée après vérification.
- Tests — cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --lib --bins : 36 succès, 13 recettes isolées ignorées. python -X utf8 -B -m unittest discover -s worker/objects : 42 succès. Depuis worker, python -X utf8 -B -m pytest tests -q -p no:cacheprovider : 34 succès. Sous Windows, worker/objects/qualify-prepared.ps1 -StreamedRegions -QualificationRoot <copie DirectML> publie deux régions avion pour formation.jpg et un résultat vide pour empty-sky.jpg, sans doublon au rejeu et avec relecture à la réouverture. WebView2 appelle la commande Tauri et reçoit 2, 0 et INVALID_REQUEST pour un identifiant invalide. Les deux recettes comparent les manifestes des copies avant et après. Aucun original réel ouvert, aucun aperçu écrit.
- Limites — La commande traite une photo à la fois avec le runtime DirectML qualifié. La superposition, le déclenchement dans la fiche et à l’import et la fusion des tags restent ouverts. La preuve du refus d’une réponse périmée reste celle d’OBJ-003-D, avec le même contrôle CAT-007. Les usages locaux incertains restent en attente.
- Suite — Reprendre OBJ-003 par l’affichage des zones superposées et la distinction entre résultat vide et modèle indisponible. SRC-002 peut avancer indépendamment avant OBJ-005. OBJ-006 attend OBJ-003 et OBJ-005.

- [x] **SRC-001-AZ** Qualifier les encodeurs SigLIP 2 FP32 sur CPU dans le worker Python embarqué.

### Reprise après SRC-001-AZ

- Fichiers — `worker/core/__main__.py`, `worker/core/preview.py`, `worker/objects/stdio_detector.py`, `worker/semantic/encode_texts.py`, `worker/semantic/vector_payload.py`, `worker/semantic/stdio_encoder.py`, `worker/semantic/qualify_worker.py`, `worker/semantic/evaluation.md` et ce suivi. A0 a réservé ces chemins et la copie de recette `target/priorites/src-001-az-ff7418d` à 19:59 UTC sur `ff7418db705ac2c48011af7794a133cfdc7fc5b3`, dans le worktree `.worktrees/src-001-az`. Travail en série sur CPU, budget indicatif de 20 000 tokens jusqu’à 20:40 UTC. Réservation libérée après vérification.
- Tests — Depuis `worker`, `python -X utf8 -B -m pytest tests semantic -q -p no:cacheprovider` compte 55 succès et 2 ignorés, et `python -X utf8 -B -m unittest discover -s objects` donne 42 succès. Le témoin CPU `evaluation.py` de SRC-001-H et la [recette du worker embarqué](../../worker/semantic/evaluation.md#src-001-az--encodeurs-onnx-dans-le-worker) restituent les 20 top 10 sur 30 vues, avec un écart maximal aux 200 cosinus de référence de 7,9601 × 10⁻⁷ et 7,8623 × 10⁻⁷ respectivement. Les deux modes vérifient les empreintes des artefacts employés. Le rejeu du JPEG et l’égalité du vecteur texte entre les modes réussissent. Les noms, tailles, dates de modification et SHA-256 des sept copies concordent avant et après. Sur l’hôte Windows, `worker/objects/qualify-prepared.ps1 -StreamedRegions -QualificationRoot <copie>` relit deux régions pour la formation et zéro pour le ciel, avec manifestes identiques. `python -X utf8 docs/action-plan/status-v1.py` donne 80/160 DONE.
- Limites — SigLIP 2 a été rejoué hors LPAC avec CPython embarqué 3.12.10 et ONNX Runtime 1.23.0. Le passage de référence sous LPAC reste celui de SRC-001-H. La recette par flux porte sur un JPEG et le corpus de référence reste composé de variantes de dix scènes. Le raccordement Tauri, le traitement de plusieurs aperçus par processus et la publication par révision de contenu restent ouverts. Aucun original n’a été ouvert. OBJ-008 attend un candidat qualifié.
- Suite — Raccorder le worker SigLIP 2 à Tauri pour SRC-002. Transmettre l’aperçu orienté, vérifier le vecteur et son modèle, puis publier via CAT-007 pour la révision analysée. Rejouer une image identique et un changement de contenu avant OBJ-005. La superposition OBJ-003 peut avancer indépendamment depuis OBJ-003-E.

- [x] **SRC-002** Encoder une photo avec SigLIP 2 depuis Tauri, publier le vecteur par révision de contenu et conserver un résultat unique au rejeu.

### Reprise après SRC-002

- Fichiers — A0 a réservé à 20:12 UTC le worktree `.worktrees/src-002-publication` sur `943efe30a4a43706a49f2213820ddb3b43c2151e`, les modules `src-tauri/src/{gallery.rs,main.rs,library.rs,library_tests.rs,library/,worker.rs,worker/}`, `worker/semantic/qualify-publication.ps1`, le plan et ce suivi. Budget indicatif de 23 000 tokens, réserve à 21:13:20 UTC et fin avant 21:28:20 UTC. CPU pour SigLIP 2, créneau DirectML exclusif pour la non-régression RT-DETR. Réservation libérée à la clôture.
- Tests — `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` compte 41 succès et 14 recettes isolées ignorées. Format et Clippy strict sur toutes les cibles Tauri réussis. `cargo test --manifest-path crates/catalog/Cargo.toml --locked --offline --test image_vectors` compte un succès. Depuis `worker`, `python -X utf8 -B -m pytest tests semantic -q -p no:cacheprovider` compte 55 succès et 2 ignorés, et `python -X utf8 -B -m unittest discover -s objects` donne 42 succès. Sur l’hôte Windows, `worker/semantic/qualify-publication.ps1 -QualificationRoot <copie>` utilise le binaire de tests Rust de la bibliothèque nommé `qualify.exe`, le runtime de SRC-001-AZ avec lecture LPAC et les copies `astronaut.png` et `rocket.jpg` de SRC-001-H dans `source`. La recette publie deux vecteurs distincts normalisés de 768 valeurs avec `CPUExecutionProvider` et la révision `75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2`. Le premier vecteur est réutilisé au rejeu. CAT-007 refuse la révision périmée et la révision 2 conserve son vecteur après réouverture. Les noms, tailles, dates de modification, empreintes, attributs et ACL des copies concordent. `worker/objects/qualify-prepared.ps1 -StreamedRegions -QualificationRoot <copie DirectML>` confirme deux régions pour la formation et zéro pour le ciel, avec manifestes identiques. `python -X utf8 docs/action-plan/status-v1.py` donne 81/160 DONE.
- Limites — La commande Tauri `encode_photo_image` traite un aperçu orienté par processus sur un runtime local provisionné. Le changement de contenu de la recette est représenté en reliant la même fiche à la deuxième copie dans le catalogue. Le parcours de validation appelle le moteur natif de Tauri et la commande est compilée. Le déclenchement dans la galerie et l’encodage par lots restent ouverts. Le worker reçoit le JPEG par flux et n’obtient aucun chemin de source. Aucun original n’a été ouvert.
- Suite — Reprendre OBJ-005 avec les vecteurs SigLIP 2 versionnés et qualifier les libellés de scène en français sur un corpus indépendant. OBJ-003 reste la voie parallèle pour afficher les zones. OBJ-006 attend OBJ-003 et OBJ-005, et OBJ-008 reste en attente d’un candidat qualifié.

- [x] **OBJ-003** Afficher les régions RT-DETR, leur score et la version du modèle sur l’aperçu orienté dans la fiche Tauri.

### Reprise après OBJ-003

- Fichiers — A0 a réservé à 20:24 UTC le worktree `.worktrees/obj-003-f` à partir de `81a19e73faad97ce5233c4383daf1d9ff9dab241`. Catalogue `crates/catalog/{src/repository.rs,tests/object_regions.rs}`, Tauri `src-tauri/src/{gallery.rs,main.rs,library/image_analysis.rs,worker.rs,worker/objects.rs,worker/detector_revision_test.rs}`, React `src/{main.tsx,object-regions.ts,index.css,components/LibraryNavigation.tsx,components/PhotoViewer.tsx}`, plan et suivi. Budget indicatif de 22 000 tokens, réserve à 21:13:20 UTC et fin avant 21:28:20 UTC. Créneau DirectML exclusif clôturé après validation à 20:35 UTC.
- Tests — `npm run build` réussi. `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` donne 41 succès et 14 recettes isolées ignorées. `cargo test --manifest-path crates/catalog/Cargo.toml --locked --offline` donne 37 succès, dont le refus d’une publication périmée, l’invalidation à la révision suivante, la publication vide et la préservation des notes manuelles. Format et `cargo clippy --manifest-path src-tauri/Cargo.toml --locked --offline --all-targets -- -D warnings` réussis. Sur l’hôte, `worker/objects/qualify-prepared.ps1 -StreamedRegions -QualificationRoot <copie DirectML>` confirme la concordance des zones affichables avec celles du catalogue, deux sur la formation et zéro sur le ciel. La sonde locale `target/priorites/obj-003-f-81a19e7/qualify-embedded.ps1` ouvre `formation.jpg` au clavier dans la fiche Tauri et active « Objets détectés », puis « Analyser les objets ». Elle relève deux zones « avion » à 95,6 % et 95,5 %, la révision `b5266597ef253407995497df94da34f244bbec05` et un écart géométrique inférieur à 0,02 pixel CSS aux zooms 100 % et 150 %. `empty-sky.jpg` passe de « Photo non analysée » à « Aucun objet détecté ». Les deux résultats sont relus au second lancement. Noms, tailles, dates de modification, SHA-256, attributs et ACL des copies concordent. `python -X utf8 docs/action-plan/status-v1.py` donne 82/160 DONE.
- Limites — La recette WebView2 couvre deux copies déjà qualifiées, sur Windows et un runtime local DirectML provisionné. Le refus du démarrage dans le bac à sable a été résolu par le rejeu hôte. Aucun original n’a été ouvert. La fiche lit les régions du fichier principal courant et superpose les zones sur l’aperçu. Les tags automatiques, leurs corrections et le déclenchement à l’import restent ouverts.
- Suite — Reprendre OBJ-005 avec les vecteurs SigLIP 2 versionnés. Définir un vocabulaire français et qualifier le seuil d’abstention sur un corpus indépendant avant d’alimenter OBJ-006, puis OBJ-007 et INT-015-OBJETS. OBJ-008 reste en attente d’un candidat qualifié.

- [x] **OBJ-005-A** Scorer huit catégories françaises versionnées avec SigLIP 2, vérifier le multilibellé et l’abstention, puis mesurer le premier seuil sur des vues indépendantes.

### Reprise après OBJ-005-A

- Fichiers — A0 a réservé à 20:40 UTC le worktree `.worktrees/obj-005-a` sur `150228c4d168c96a8b949d4609dc55939db808db`, `worker/semantic/{scene_labels.py,test_scene_labels.py,qualify_scenes.py,qualify_worker.py,scene_results.json,evaluation.md}`, ADR-0009, le plan et ce suivi. Travail en série sur CPU, budget de 13 000 tokens, réserve à 21:13:20 UTC et fin avant 21:28:20 UTC. Les quatre worktrees préexistants, dont OBJ-003-F encore modifié, et le registre modifié par des tiers sont préservés. Réservation du jalon libérée à la clôture.
- Tests — Depuis `worker`, `python -X utf8 -B -m pytest tests semantic -q -p no:cacheprovider` compte 63 succès et 2 ignorés, dont huit cas nouveaux réussis. `python -X utf8 -B -m unittest discover -s worker/objects` donne 42 succès. Le témoin embarqué SRC-001-AZ reproduit 20 classements de 30 vues, écart maximal 7,8623 × 10⁻⁷ sur 200 cosinus. La [recette OBJ-005-A](../../worker/semantic/evaluation.md#obj-005-a--libellés-de-scène-et-abstention) sur Windows, CPython 3.12.10 et ONNX Runtime 1.23.0 CPU retient 0,06 sur quatre illustrations. Sur neuf vues indépendantes, elle mesure six vrais positifs, quatre faux positifs, une omission et trois abstentions. La crique ressort avec plage, montagne et paysage. Au point de reprise de 20:48 UTC, le rejeu rend le même rapport octet pour octet. Noms, tailles, dates de modification, SHA-256, attributs et ACL des cinq copies concordent aux deux passes. `python -X utf8 docs/action-plan/status-v1.py` donne 82/160 DONE.
- Limites — OBJ-005 reste TODO. Le seuil 0,06 est écarté pour l’usage local. Deux témoins sur quatre sont étiquetés à tort et jardin, repas et événement n’ont pas d’exemple positif. Le moteur lit des vecteurs existants avec contrôle de la clé de contenu et du modèle. La recette passe par le point d’entrée du worker embarqué hors LPAC, sans branchement au catalogue ni à Tauri. Aucun original n’a été ouvert.
- Suite — Pour OBJ-005, constituer deux jeux annotés distincts de copies photographiques couvrant les huit catégories, puis calibrer et confirmer l’abstention. Raccorder le résultat qualifié à la révision courante avant OBJ-006, OBJ-007 et INT-015-OBJETS. Maintenir OBJ-008 en attente de qualification indépendante.

- [x] **OBJ-005-B** Mesurer l’abstention de SigLIP 2 sur deux lots annotés de copies photographiques et décider du seuil global.

### Reprise après OBJ-005-B

- Fichiers — Réservation A0 à 20:53 UTC depuis `e9a18c97e8eb53a9b3992c0279360d7b0c5802d2`, worktree `.worktrees/obj-005-b`, CPU, 12 000 tokens, réserve à 21:13:20 UTC et fin avant 21:28:20 UTC. Recette `worker/semantic/qualify_scene_photos.py`, manifeste `scene_photo_corpus.json`, rapport `scene_photo_results.json`, `evaluation.md` et suivi A0. Copies, point de reprise et scripts de vérification locaux sous `target/priorites/obj-005-b-e9a18c9`.
- Tests — Depuis `worker`, `python -X utf8 -B -m pytest tests semantic -q -p no:cacheprovider` compte 63 succès et 2 ignorés, et `python -X utf8 -B -m unittest discover -s objects` donne 42 succès. Le rejeu de `semantic.qualify_scenes` restitue le rapport OBJ-005-A octet pour octet. La [recette OBJ-005-B](../../worker/semantic/evaluation.md#obj-005-b--abstention-sur-des-scènes-photographiques) via `semantic.qualify_scene_photos` sur Windows, CPython 3.12.10 et ONNX Runtime 1.23.0 CPU retient 0,08 sur vingt copies. Sur vingt autres copies, elle donne 7 vrais positifs, 1 faux positif, 12 omissions et 14 abstentions. À 0,06, elle donne 15 vrais positifs, 4 faux positifs, 4 omissions et 7 abstentions. Le rejeu à 21:06 UTC restitue le rapport OBJ-005-B octet pour octet (SHA-256 `541f97a8f4f98844033d39a3949a725072441513b7c8914a1f2453e0be3555aa`). Recalcul indépendant des métriques et du choix du seuil. Noms, tailles, dates de modification, SHA-256, attributs et ACL des quarante copies concordent. `python -X utf8 docs/action-plan/status-v1.py` donne 82/160 DONE.
- Limites — Le seuil 0,08 est écarté pour l’usage local. Il omet toutes les scènes de jardin, repas et activité de la validation, et classe à tort un panorama rocheux comme plage. Les vues ont été choisies et annotées par A0. La recette utilise des copies isolées et le worker embarqué hors LPAC. OBJ-005 demeure TODO, publication et invalidation applicatives ouvertes.
- Suite — Comparer sur le lot de calibration des formulations françaises ou des seuils par catégorie, en priorité pour jardin, repas et activité. Réserver un nouveau lot photographique pour la décision d’activation et conserver les résultats actuels comme référence de régression. Raccorder ensuite la révision courante avant OBJ-006, OBJ-007 et INT-015-OBJETS. OBJ-008 attend sa décision indépendante.

- [x] **OBJ-005-C** Comparer les seuils par catégorie aux deux seuils globaux sur les scores archivés et décider de leur activation locale.

### Reprise après OBJ-005-C

- Fichiers — Réservation A0 à 21:09 UTC depuis `6b931cc1f98c5aba84481b7d952d26d0b4ad1a78`, CPU, 8 000 tokens, worktree `.worktrees/obj-005-c`, réserve à 21:13:20 UTC et fin avant 21:28:20 UTC. Recette `worker/semantic/compare_scene_thresholds.py`, son test, rapport `evaluation.md`, ADR-0009, plan et suivi A0. Point de reprise local sous `target/priorites/obj-005-c-6b931cc`.
- Tests — Depuis `worker`, `python -X utf8 -B -m semantic.compare_scene_thresholds` restitue les deux références globales et donne 14 vrais positifs, 5 faux positifs, 5 omissions, 5 abstentions et 3 témoins étiquetés sur 5 avec les seuils par catégorie. `python -X utf8 -B -m pytest tests semantic -q -p no:cacheprovider` donne 65 succès et 2 ignorés, et `python -X utf8 -B -m unittest discover -s objects` donne 42 succès. Le rapport source conserve le SHA-256 `541f97a8f4f98844033d39a3949a725072441513b7c8914a1f2453e0be3555aa`. `python -X utf8 docs/action-plan/status-v1.py` donne 82/160 DONE.
- Limites — A0 écarte les seuils par catégorie pour l’activation locale. « Plage » reste suggéré sur le panorama rocheux. Le rejeu utilise les scores des 40 vues déjà mesurées. Aucune nouvelle inférence, aucune lecture de photo et aucune écriture dans une source. OBJ-005 demeure TODO. OBJ-008 reste bloqué après les essais de description et attend D1. OBJ-006, OBJ-007 et les cases INT-015 attendent leurs prérequis.
- Suite — Comparer de nouvelles formulations françaises sur le lot de calibration, puis figer le candidat et réserver un lot inédit avec des scènes multilibellées et des témoins, en particulier pour « plage » et « événement ». Qualifier ensuite le raccordement des scènes à la révision courante avant OBJ-006.
