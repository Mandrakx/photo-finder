# Plan d’implémentation parallèle de Photo Finder

## Périmètre et état de départ

Ce plan organise les **79 fiches V1 ouvertes au 19 décembre 2026** en huit chantiers. Les 82 fiches déjà validées servent de base aux recettes de non-régression. Les [fiches V1](implementation-plan.md#tableau-de-bord) définissent les critères et les prérequis, le [plan d’action unique](plan-action-unique.md) suit les parcours U01 à U12 et le [registre A0](agent-coordination.md#réservation) indique les réservations réelles.

Conserver la priorité à la recette Personnes et au prochain résultat U06.1. Pendant ce travail, préparer les autres parcours sur des chemins distincts, notamment l’actualisation automatique des dossiers locaux. La recherche visuelle complète les tags. La description de scène par IA locale et la recherche par paraphrase font partie de la V1. La localisation sans GPS reste en V2. [Recherche visuelle](recherche-visuelle.md) · [Périmètre V1](../requirements/00-product/scope-v1.md) · [Périmètre V2](../requirements/00-product/scope-v2.md)

## Démarrage avec trois voies

| Voie | Première réservation proposée | Résultat observable | Suite ou repli indépendant |
|---|---|---|---|
| Visages | FAC-001, revue des preuves U01 et U03.1 et qualification manquante sur copies isolées | Retrouver les preuves du parcours Windows et mesurer les écarts du détecteur sur le corpus prévu par la fiche. Consigner ce qui permet sa clôture ou le critère encore ouvert. | FAC-002 dès validation de FAC-001, puis réserver FAC-003, FAC-012 ou FAC-011 sur des chemins distincts. A0 prépare le raccordement U06.1 à partir des preuves U06-AX. |
| Planification IA | AI-011, revue des scénarios U03/U06, puis recette manquante si nécessaire | Démontrer que les réglages persistants, l’admission et la reprise concernent le bon travail. Publier les écarts entre les preuves CPU et GPU et la fiche. | Si les preuves suffisent, libérer la voie et ouvrir SRC-003 ou SRC-004 côté moteur. Si la RTX est occupée, avancer sur les preuves CPU. |
| Import local | IDX-013, reprise de travaux par lots et suivi de progression | Interrompre un import de copies, relancer et reprendre au dernier lot validé sans créer de doublon. | Préparer le sous-lot local IDX-014, puis poursuivre IDX-008 ou remettre IDX-002 en revue selon les moyens de recette. |

A0 compare avant chaque réservation les prérequis, la base Git, les chemins libres, les budgets et le temps disponible. Les correctifs prioritaires de l’audit (U06.5 à U06.10) passent avant U06.1 dans le lanceur séquentiel. Les fiches qui apportent une preuve à ce résultat suivent leurs propres prérequis, notamment FAC-002 pour la clôture de FAC-011. Les voies de démarrage peuvent changer de chantier dès qu’un lot indépendant est prêt.

Pour la première répartition, réserver les fixtures et pilotes faciaux à FAC-001, l’ordonnanceur et ses tests à AI-011, et le découpage en lots de l’indexeur à IDX-013. Si leurs recettes nécessitent le même pilote WebView2, fichier Tauri ou corpus de sortie, A0 fixe l’ordre de passage pour ce raccordement.

## Répartition des fiches ouvertes

Chaque fiche ouverte a un chantier responsable. Les tâches citées dans les parcours et recettes des autres chantiers restent coordonnées par ce responsable et par A0.

| Chantier | Fiches ouvertes au relevé | Séquence et zones de travail |
|---|---|---|
| Sources et indexation | IDX-002, IDX-008, IDX-012, IDX-013, IDX-014, UI-010, INT-001 | Après IDX-013, qualifier le suivi automatique local et le rattrapage au démarrage. En parallèle, préparer RAW (IDX-008) et la reprise du réseau après IDX-002. Brancher le périmètre persistant de UI-010 et réunir les preuves locales/SMB dans INT-001. `crates/indexer`, `crates/source-access`, sélection des dossiers et réglages sources. |
| Visages et calculs de fond | AI-011, FAC-001, FAC-002, FAC-003, FAC-004, FAC-005, FAC-006, FAC-007, FAC-008, FAC-009, FAC-010, FAC-011, FAC-012, FAC-013, INT-005 | FAC-001 → FAC-002 ouvre trois axes sur SFace, le nommage et le moteur interchangeable. FAC-004 réunit SFace, le nommage et AI-011. Poursuivre vers l’index, le rapprochement, le regroupement et les corrections. U06 couvre ArcFace à l’import, la bascule et la reconstruction des références. INT-005 attend aussi la galerie et la recherche unifiée. `worker/faces`, traitement facial, écran Personnes et ordonnanceur. |
| Recherche, tags et descriptions | SRC-003, SRC-004, SRC-005, SRC-010, SRC-011, SRC-012, OBJ-005, OBJ-006, OBJ-007, OBJ-008, INT-003, INT-004, INT-006, INT-015 | Préparer séparément l’encodage de texte, la matrice CPU et les scènes. U07 livre la proximité texte–image. U08 publie les tags corrigibles. U09 qualifie le module IA de scène, publie ses descriptions puis les rapproche des paraphrases. INT-015 vérifie la fiche enrichie. INT-004 réunit les entrées de recherche et INT-006 finalise la vue Objets. `crates/search`, `worker/semantic`, `worker/objects`, `worker/captions`. |
| Géographie | GEO-001, GEO-005, GEO-006, GEO-007, GEO-008, GEO-009, GEO-010, INT-007 | Après GEO-001, avancer en parallèle sur la recherche dans un rayon et le géocodage hors ligne. Relier filtres et corrections de lieux connus, puis construire la carte et mesurer son coût. GEO-006/007/008 alimentent INT-004 et GEO-009 ouvre le raccordement de la carte. `crates/geo` et interface de carte. |
| Catalogue, collections et doublons | CAT-010, IDX-015, IDX-016, INT-008, INT-009, INT-010, INT-013 | Qualifier l’empreinte perceptuelle et les quasi-doublons indépendamment de la finition des vues. Après INT-002, raccorder albums et annotations puis la chronologie. INT-010 expose les doublons en lecture seule et INT-013 ajoute la comparaison des quasi-doublons. Pour CAT-010, synchroniser les producteurs SRC-004/IDX-015 et la sauvegarde/restauration selon la fiche. `crates/catalog`, `crates/catalog-storage`, modules d’empreintes et vues concernées. |
| Galerie et interface | INT-002, INT-011 | INT-002 complète la galerie à partir d’INT-001. En amont, inventorier les surfaces UX et préparer les correctifs sur composants libres. INT-011 clôture clavier et focus après les intégrations Personnes, Objets, carte, albums, chronologie et doublons. `src/components`, navigation et pilotes WebView2 associés. |
| Sauvegarde et livraison Windows | DIST-001, DIST-002, DIST-003, DIST-004, DIST-005, DIST-006, DIST-007, DIST-008, DIST-009, DIST-010 | Raccorder sauvegarde puis restauration, diagnostics et préparation du runtime sur des chemins distincts. Préparer les modèles et le guide à mesure que leurs prérequis sont validés. DIST-005 prépare l’installateur. DIST-008 le qualifie sur poste vierge après ses prérequis, dont DIST-007, en pause sur décision de l’utilisateur. DIST-010 suit la revue QA-015. `crates/admin`, diagnostics, `worker/distribution`, installateur. |
| Qualification et intégrité des originaux | SEC-011, SEC-013, INT-012, QA-002, QA-003, QA-004, QA-005, QA-006, QA-007, QA-008, QA-009, QA-010, QA-011, QA-013, QA-014, QA-015 | Préparer les jeux indépendants et les pilotes avant les intégrations. Qualifier formats, recherche, visages, géographie, interruption et fonctionnement hors ligne quand les parcours correspondants sont livrés. Vérifier la cohérence du catalogue avec INT-012, les volumes, la RAM/VRAM, le partage en lecture seule et les manifestes des copies avant la revue de couverture QA-015. `qa/`, fixtures et pilotes de recette réservés. |

### Travaux suivis en dehors des fiches V1

- **U01 à U05** fournissent les recettes de référence du parcours Personnes. **U06 à U11** portent les prochains résultats produit des chantiers ci-dessus. **U12** suit les évaluations P2 sur les petits sujets, les descriptions enrichies à la demande et les catégories personnalisées. [Plan d’action unique](plan-action-unique.md)
- **UX-COV-01 à UX-COV-05** couvrent l’inventaire, la visionneuse, l’interface AI-011, les autres surfaces et la fiabilité du lanceur. Relier le panneau latéral P2.2 à UX-COV-02. Regrouper les recettes Look & Feel, clavier et accessibilité avec UX-COV et INT-011 selon les composants concernés. [Couverture UX](ux-coverage-plan.md) · [Look & Feel](look-and-feel-plan.md)
- **V2-GEO-001 à V2-GEO-006** restent différées jusqu’à la clôture de DIST-010 et à une décision explicite de démarrage. En V2, les quatre premiers lots peuvent être préparés sur des chemins disjoints, puis V2-GEO-005 les réunit avant V2-GEO-006. [Fiches V2](implementation-plan.md#lot-v2-geo)

## Points de convergence à traiter dès que prêts

| Livraison | Prérequis qui commandent l’intégration | Recette de sortie |
|---|---|---|
| Indexation automatique | IDX-013 et branche locale d’IDX-014 pour la première recette. INT-001 réunit également RAW, formats persistants et reprise SMB. | Ajouter, modifier, déplacer et retirer des fichiers de recette en dehors de l’application. Vérifier la mise à jour automatique, le rattrapage après arrêt et après coupure SMB, les branches exclues, les annotations et la lecture seule des sources. |
| Recherche combinée | INT-004 réunit INT-003 (import et IA), INT-015 (tags et description IA), SRC-011/012, FAC-007 et GEO-006/007/008. | Dans la galerie, retrouver une paraphrase d’un détail de scène avec un tag exact et une personne confirmée. Réessayer hors ligne, avec témoins, filtre retiré et description corrigée. |
| Galerie complète | INT-002 ouvre les raccordements Personnes, Objets, carte, albums et doublons, sous réserve de leurs propres prérequis. INT-009 suit INT-008. INT-011 précède INT-012. | Retrouver les mêmes fiches, états et annotations dans les vues après redémarrage. Vérifier clavier, focus et cohérence des compteurs. |
| Qualification et livraison | INT-012 permet de clore QA-003 et participe aux portes de l’installateur et du guide. QA-009 et SEC-013 ouvrent la recette grand volume QA-004. DIST-008 et DIST-009 rejoignent les recettes QA/SEC dans QA-015, puis DIST-010. | Tester une installation Windows vierge, restauration comprise, vérifier l’intégrité des copies et publier les preuves de livraison. DIST-007 conditionne toujours DIST-008 selon le plan V1. |

## Règles d’exécution et de reprise

1. **Limiter la simultanéité.** A0 coordonne jusqu’à trois agents de développement. Chaque agent reçoit un lot, une branche, un worktree, la base Git, des chemins précis, un budget, une échéance UTC et une recette. Relire le registre avant toute attribution. [Coordination](agent-coordination.md)
2. **Travailler par fichiers indépendants.** Préparer le moteur, les fixtures et les composants isolés en parallèle. A0 réserve et séquence les raccordements qui touchent les mêmes migrations SQLite, contrats IPC, `src-tauri/src/main.rs`, `library.rs`, `library_tests.rs` ou `src/main.tsx`. Pour `worker/core`, l’ordonnanceur et les pilotes de recette communs, convenir du fichier et de l’ordre d’intégration avant les modifications.
3. **Réserver les ressources de recette.** Une seule qualification GPU à la fois sur la RTX 3090. Les essais CPU continuent si leurs chemins et profils sont distincts. Utiliser des profils et catalogues de test séparés, un répertoire de build distinct quand les compilations se chevauchent et un créneau pour les recettes WebView2 qui exigent le premier plan.
4. **Intégrer au fil de l’eau.** Une voie n’attend que ses prérequis et ses fichiers. Faire les tests ciblés sur le worktree, puis la suite applicable et la recette produit au point d’intégration. Réutiliser les contrôles valides dans les mêmes conditions selon le plan unique. A0 consigne le commit, les résultats, les limites et le point de reprise, puis valide la fiche et libère les chemins.
5. **Recalculer la file après chaque intégration.** Lancer `python -X utf8 docs/action-plan/status-v1.py`, relever les nouveaux prérequis validés et prendre le lot indépendant qui débloque la prochaine recette. Pour les fiches en revue ou bloquées, relire la preuve et sa condition de reprise avant réattribution. Si une ressource externe manque, consigner le blocage, réserver le prochain lot indépendant et garder ouverte la recette qui en dépend.
6. **Préserver l’intégrité des originaux.** Recettes exclusivement sur données synthétiques ou copies isolées. Les changements de fichiers requis par les tests sont réalisés de l’extérieur sur ces copies. Photo Finder garde les dossiers sources en lecture seule et écrit dans le profil ou le dossier d’export choisi.

## Lots exécutables par le lanceur

Avec `lancer-plan-unique.ps1 -Parallele`, le lanceur lit cette table depuis le checkout courant et complète la vague avec les critères ouverts des jalons suivants. Chaque ligne déclare un lot qui peut être préparé dès que ses prérequis sont validés, même si un autre jalon est encore ouvert. U00 conserve la priorité exclusive tant que sa case reste ouverte. Les réservations sont des chemins relatifs exacts ou des sous-arbres, séparés par des virgules. Une ressource identique impose le passage en séquence. Les prérequis sont des critères cochés ou des fiches V1 `DONE`. Un critère absent de la table forme une frontière séquentielle pour son jalon. Les autres jalons peuvent fournir des préparations indépendantes pendant qu’une mission de prérequis attend sa réalisation. Ajouter une ligne après revue des chemins et des dépendances du lot.

| Critère | Prérequis | Ressources exclusives | Chemins d’écriture |
|---|---|---|---|
| U06.5 | - | groupes-visages | crates/catalog/src/face_embeddings.rs, crates/catalog/src/connections/tests.rs, crates/catalog/tests |
| U06.6 | - | import | src-tauri/src/library.rs, src-tauri/src/library_tests.rs, src-tauri/src/library/image_analysis.rs |
| U06.7 | U06.6 | import | src-tauri/src/gallery.rs, crates/indexer/src/reconcile.rs, crates/indexer/tests/reconcile.rs, crates/source-access/src/inventory.rs, src/main.tsx |
| U06.8 | U06.7 | import | src-tauri/src/gallery.rs, src/components/FolderTree.tsx, tests/folder-selection.test.mjs |
| U06.9 | - | perimetre-dossiers | .github/workflows/ci.yml, src-tauri/src/folder_tree.rs |
| U07.1 | SRC-001 | - | worker/semantic/encode_texts.py, worker/semantic/test_encode_texts.py |
| U07.2 | SRC-002 | - | crates/search |
| U07.4 | SRC-002 | - | worker/semantic/scene_labels.py, worker/semantic/test_scene_labels.py, worker/semantic/qualify_scene_photos.py, worker/semantic/qualify_scenes.py, worker/semantic/compare_scene_thresholds.py, worker/semantic/test_compare_scene_thresholds.py, worker/semantic/scene_photo_corpus.json, worker/semantic/scene_photo_results.json, worker/semantic/scene_results.json, worker/semantic/evaluation.md |
| U11.1 | - | - | src/use-face-selection.ts, tests/face-selection.test.mjs |
| U11.2 | UI-005 | - | src/components/PhotoViewer.tsx, src/index.css, tests/viewer-context-menu.test.mjs |
| U11.3 | IDX-005 | - | crates/geo |
| U11.4 | AI-004, AI-006 | - | worker/distribution |
| U11.21 | IDX-011 | - | crates/indexer/src/resume.rs, crates/indexer/tests/resume.rs, crates/indexer/tests/batches.rs |
| U11.22 | IDX-006 | - | crates/indexer/src/decode.rs, crates/indexer/src/decode/raw.rs, crates/indexer/tests/raw.rs, crates/indexer/tests/decode.rs |
| U11.23 | IDX-006, CAT-009 | - | crates/indexer/src/phash.rs, crates/indexer/tests/phash.rs |
| U11.5 | INT-005 | contrat-visages | crates/catalog/src, crates/catalog/tests, src-tauri/src/gallery.rs, src-tauri/src/library_tests.rs, src/face-detection.ts |
| U11.6 | U11.1, U11.2 | - | src/components/UnknownFaceGroups.tsx, src/components/FaceCard.tsx, src/components/PhotoViewer.tsx, tests/unknown-face-groups.test.mjs |
| U11.7 | U11.5, U11.1 | - | src/components/FaceBulkActionBar.tsx, src/components/PersonCombobox.tsx, tests/face-bulk-action-bar.test.mjs |
| U11.8 | U11.6, U11.7 | - | src/components/PeopleRail.tsx, src/components/FaceReview.tsx, tests/people-rail.test.mjs |
| U11.9 | U11.5, U11.1, U11.7 | - | src/components/FaceReview.tsx, src/components/FaceReviewGrid.tsx, tests/face-review-grid.test.mjs |
| U11.25 | U11.24, U11.14, U11.18 | - | src/components/PhotoViewer.tsx, src/components/PhotoMetadata.tsx, src/index.css, tests/viewer-panel.test.mjs |
| U11.26 | U11.24, AI-011 | - | src/components/PerformanceSettings.tsx, src/components/IndexingDashboard.tsx, tests/indexing-dashboard.test.mjs |

Sur l’audit U06, U06.5, U06.6 et U06.9 peuvent démarrer ensemble. U06.7 et U06.8 se succèdent car ils partagent la galerie et le parcours d’import. Le refactoring transversal U06.10 reste séquentiel. Sur U07, l’encodeur de texte, la matrice CPU et la qualification des scènes pour U08 peuvent être préparés ensemble. Le raccordement au catalogue, au worker et à la galerie est un lot séquentiel.

Depuis la racine, `pwsh -NoProfile -File .\docs\action-plan\lancer-plan-unique.ps1 -Parallele -Simulation` affiche la vague proposée. Retirer `-Simulation` pour l’exécuter. Le lanceur crée une branche et un worktree par proposition depuis un checkout propre, attend les contrôles ciblés et écarte les commits hors périmètre. Une seule session A0 revoit et intègre ensuite les changements, traite l’objectif prioritaire encore ouvert et publie les preuves par jalon sur la branche de départ. Le [contrat du lanceur](../requirements/lanceur-plan-unique.md) décrit les limites et la reprise.

Sur U11, le moteur de sélection, le menu de la visionneuse et la normalisation GPS peuvent partir ensemble. Le runtime de distribution, la reprise d’indexation, le décodage RAW et le calcul d’empreintes perceptuelles fournissent d’autres préparations indépendantes dès qu’un créneau se libère. La grille des inconnus et la barre d’action peuvent ensuite être préparées simultanément une fois leurs prérequis validés. FB-05 et FB-06 partagent `FaceReview.tsx` et passent dans des vagues distinctes. Les raccordements et les recettes intégrées restent sous la responsabilité d’A0.

## Prérequis des lots séquentiels

Ces lots restent séquentiels. Leurs prérequis déclarés permettent au lanceur de vérifier leur disponibilité lorsqu’un lot antérieur attend.

| Critère | Prérequis |
|---|---|
| U06.3 | FAC-006, FAC-011 |
| U07.3 | U07.1, U07.2 |
| U08.1 | U07.3, U07.4, OBJ-007 |
| U09.1 | OBJ-007 |
| U09.2 | U09.1 |
| U09.3 | U09.2, U07.3 |
| U11.10 | U11.6, U11.7, U11.8, U11.9 |
| U11.11 | U11.10 |
| U11.12 | U11.2, ANN-003, ANN-004 |
| U11.13 | U11.2, U11.6, INT-005, INT-006 |
| U11.14 | U11.12, U11.13 |
| U11.15 | - |
| U11.16 | U11.15 |
| U11.17 | U11.16 |
| U11.18 | U11.17 |
| U11.24 | - |
| U11.27 | U11.24, U11.25, U11.26, U11.18 |
| U11.28 | - |
| U11.19 | U11.11, U11.14, U11.18, U11.27, U11.28, INT-011 |
| U11.20 | U11.3, U11.4, U11.19, U11.21, U11.22, U11.23, CAT-010, FAC-013, INT-013, DIST-010 |
