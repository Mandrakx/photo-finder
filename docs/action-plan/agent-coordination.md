# Coordination des agents

[Plan à cocher](implementation-plan.md) · [Ordre des tâches](dependencies.md) · [Règles permanentes](../../AGENTS.md)

## Réservation

A0 est le coordinateur. Au maximum trois sous-agents simultanés en plus de lui. Les rôles A1 à A12 désignent des responsabilités réutilisables. Le premier groupe peut répartir ARCH-001, ARCH-003 et SEC-001 entre trois personnes, sous la responsabilité de A0 pour ARCH et A12 pour SEC. Réserver séparément le squelette Tauri et le répertoire Python.

A0 choisit une tâche TODO dont les prérequis sont DONE. Il renseigne le registre ci-dessous, passe le statut à IN_PROGRESS dans le plan et communique le commit de départ. Le registre est vide au départ. Utiliser une branche `task/<id-minuscule>` et un worktree distinct pour chaque agent actif. Ne jamais placer ces espaces dans une source photo.

| Tâche | Agent | Base Git | Chemins réservés | Échéance UTC | Budget tokens | État |
|---|---|---|---|---|---:|---|
| U06-AW | A0 | 630b1f5 | runtime-check · worker/faces.rs, library/{image_analysis,background_jobs}.rs, library_tests.rs et suivi FAC-011 | 2026-12-19 09:55 UTC | 10 000 | DONE · réservé à 09:40 UTC après U03.1 et U06-AV, libéré à 09:44 UTC après recette CPU sur main en `2309733` |
| U06-AV | A0 | c421ef7 | runtime-check · worker.rs, worker/faces.rs, library/image_analysis.rs, library_tests.rs, JPEG synthétique de recette et suivi FAC-011 | 2026-12-19 09:44 UTC | 10 000 | DONE · réservé à 09:34 UTC après U03.1 et U06-AT/AU, libéré à 09:39 UTC après recette sur main en `6b5ba14` |
| U06-AU | A0 | 2de0e7c | runtime-check · repository.rs, connections/tests.rs du catalogue, fiche FAC-011 et suivi | 2026-12-19 09:45 UTC | 8 000 | DONE · réservé à 09:30 UTC après U03.1 et U06-AR/AT, 8f42a89 vérifié sur main et libéré à 09:32 UTC |
| U06-AT | A0 | 6b5f2a9 | runtime-check · worker/core, worker/faces, recette SCRFD et suivi | 2026-12-19 09:38 UTC | 8 000 | DONE · réservé à 09:23 UTC après U06-AS, entrée orientée U03.1, dd73a94 vérifié sur main et réservation libérée |
| U06-AS | A0 | 6a5461a | runtime-check · worker/core, worker/faces, recette ArcFace et suivi | 2026-12-19 09:32 UTC | 8 000 | DONE · réservé à 09:17 UTC après U06-AR, 6dda296 vérifié sur main, libéré à 09:20 UTC |
| U06-AR | A0 | a474ca3 | runtime-check · schéma des empreintes, test de migration et suivi | 2026-12-19 09:25 UTC | 8 000 | DONE · réservé à 09:10 UTC après U06-AQ, catalogue et fixture v11 vérifiés sur main en 1c05323, libéré à 09:15 UTC |
| U06-AQ | A0 | ccb7832 | runtime-check · catalogue, représentation des cadres, visionneuse, recette Windows et suivi | 2026-12-19 09:14 UTC | 10 000 | DONE · réservé à 09:03 UTC après U06-AP, a444337 vérifié sur main, libéré à 09:08 UTC |
| U06-AP | A0 | e2444bf | runtime-check · catalogue, recette de retour de moteur et suivi | 2026-12-19 09:14 UTC | 8 000 | DONE · réservé à 08:56 UTC après U06-AO, 5233814 vérifié sur main, libéré à 08:59 UTC |
| U06-AO | A0 | 4c11e58 | runtime-check · catalogue, IPC, visionneuse, recette de correspondance ambiguë et suivi | 2026-12-19 09:07 UTC | 8 000 | DONE · réservé à 08:48 UTC après U06-AN, 48b2ab0 validé sur main, libéré à 08:54 UTC |
| U06-AN | A0 | 3d5794f | runtime-check · catalogue, lecture Tauri, visionneuse, recette de changement de génération et suivi | 2026-12-19 08:58 UTC | 8 000 | DONE · réservé après U06-AL/AM à 08:39 UTC, d3f39a7 validé sur main, libéré à 08:46 UTC |
| U06-AM | A0 | 7ca2788 | runtime-check · ajout manuel sur aperçu analysé, catalogue, visionneuse, recette et suivi | 2026-12-19 08:49 UTC | 8 000 | DONE · réservé après U06-AL à 08:29 UTC, c716f59 validé sur main, libéré à 08:37 UTC |
| U06-AL | A0 | ed980e7 | runtime-check · masquage FAC-009, catalogue, Tauri, visionneuse, recette Windows et suivi | 2026-12-19 08:36 UTC | 8 000 | DONE · réservé à 08:19 UTC après la recette FAC-008, e341256 et e792d26 validés sur main, libéré à 08:27 UTC |
| U06-AK | A0 | 4ead636 | runtime-check · scission FAC-008, catalogue, commandes Tauri, Personnes, FacePair et suivi A0 | 2026-12-19 08:26 UTC | 8 000 | DONE · réservé après AJ à 08:10 UTC, e96a2c8 validé sur main, libéré à 08:17 UTC |
| U06-AJ | A0 | dbb5586 | runtime-check · fusion FAC-008, catalogue, Tauri, Personnes, FacePair et suivi | 2026-12-19 08:18 UTC | 9 000 | DONE · réservé à 08:02 UTC après U06-AI, 5771608 validé sur main, chemins libérés à 08:08 UTC |
| U06-AI | A0 | b071d66 | runtime-check · aperçu FAC-008 catalogue, commande Tauri, Personnes, pilote FacePair et suivi | 2026-12-19 08:10 UTC | 8 000 | DONE · réservé après U06-AH à 07:54 UTC, cce6e6f intégré et chemins libérés à 08:00 UTC |
| U06-AH | A0 | c4f1588 | runtime-check · renommage FAC-007 catalogue, Tauri, écran Personnes et recette, suivi A0 | 2026-12-19 08:04 UTC | 8 000 | DONE · après U05-I et U06-AG, réservé à 07:48 UTC, recette 9feac16 validée sur main, chemins libérés à 07:52 UTC |
| U06-AG | A0 | c4ea527 | runtime-check, recette catalogue FAC-005 et suivi A0 | 2026-12-19 07:58 UTC | 8 000 | DONE · après U06-AF, recette 1d1479d validée sur main à 07:46 UTC, chemins libérés |
| U06-AF | A0 | 10073c2 | runtime-check, recette FAC-004 (tests Tauri et mesure des trames), suivi A0 | 2026-12-19 07:51 UTC | 8 000 | DONE · après U06-AE, 07:35–07:41 UTC, recette 288a9b4 validée sur main, chemins libérés |
| U06-AE | A0 | c2e4de1 | Revue FAC-003/FAC-012 puis FAC-004 à FAC-007, fiches V1 et suivi A0 | 2026-12-19 07:36 UTC | 5 000 | DONE · après U06-AD, revue intégrée en bc96bc8, chemins libérés à 07:33 UTC |
| U06-AD | A0 | 8f85152 | diag-004 · worker/faces/stdio_detector et tests, Tauri build.rs, worker/faces, library_tests et pilote gallery-faces, suivi U06 | 2026-12-19 07:38 UTC | 8 000 | DONE · réservé à 07:23 UTC après FAC-002 et U06-AC, intégré en 2ca877b et 6e38f39, libéré à 07:30 UTC |
| U06-AC | A0 | 2c8a285 | diag-004 · worker/faces/measure_sface_blur.py, ADR-0028, copies CK/CL en lecture, suivi U06 | 2026-12-19 07:32 UTC | 6 000 | DONE · réservé à 07:17 UTC après FAC-002 et U06-AB, intégré en 6e70fa7, libéré à 07:21 UTC |
| U06-AB | A0 | e5b2361 | diag-004 · worker/faces (préparation et recette qualité), ADR-0028, copies CK/CL en lecture, suivi U06 | 2026-12-19 07:28 UTC | 6 000 | DONE · réservé à 07:13 UTC après AA, CK et CL, vérifié sur main en 2c8a285, libéré à 07:16 UTC |
| U06-AA | A0 | 15506a9 | diag-004 · worker/faces/measure_face_quality.py, copies OBJ-005-B en lecture, suivi U06 | 2026-12-19 07:24 UTC | 8 000 | DONE · réservé à 07:09 UTC après revue U03.1, U03-CP et U02-Z, intégré en a9ae5bf, recette CPU vérifiée et chemins libérés à 07:12 UTC |
| U06-Z | A0 | 698548e | diag-004 · sélection catalogue, attente du répartiteur Tauri, IndexingDashboard, recette synthétique et suivi U06 | 2026-12-19 07:15 UTC | 10 000 | DONE · réservé à 06:59 UTC après U06-W à Y, intégré en e886321, recette WebView validée et chemins libérés à 07:06 UTC |
| U06-Y | A0 | dc9c397 | diag-004 · jobs catalogue, image_analysis, gallery, library_tests et suivi U06 ; copies et runtime SRC-002, CPU | 2026-12-19 07:10 UTC | 10 000 | DONE · réservé à 06:53 UTC après U06-X, intégré en 9c7c357 et libéré à 06:58 UTC |
| U06-X | A0 | e18816d | diag-004 · catalogue jobs, library et worker, gallery et main Tauri, src/{object-regions,main,components/PhotoViewer}, recettes library_tests et qualify-gallery-webview/support/gallery-{faces,webview}, suivi U06 | 2026-12-19 06:55 UTC | 10 000 | DONE · réservé à 06:39 UTC après U06-W, vérifié sur main en 6aa20fb et libéré à 06:51 UTC |
| U06-W | A0 | bc61099 | diag-004 · library_tests.rs, revue des producteurs dans plan-visages, suivi U06 | 2026-12-19 06:43 UTC | 6 000 | DONE · réservé à 06:34 UTC après U05-E et U06-V, validé sur main en 5f452bf et libéré à 06:36 UTC |
| U06-V | A0 | 31d814b | diag-004 · FaceReview, notification galerie, recette WebView et suivi | 2026-12-19 06:40 UTC | 10 000 | DONE · réservé après U06-U à 06:24 UTC, validé sur main en 1692cf0 et libéré à 06:32 UTC |
| U06-U | A0 | d16d8fd | diag-004 · sface_candidate.sql, connections/tests.rs, library_tests.rs et suivi U06 | 2026-12-19 06:32 UTC | 8 000 | DONE · réservé à 06:19 UTC après U06-T, validé sur main en 382c1c9 et libéré à 06:22 UTC |
| U06-T | A0 | 3d08606 | diag-004 · face_embeddings.rs, connections/tests.rs et suivi U06 | 2026-12-19 06:28 UTC | 6 000 | DONE · réservé après U06-S à 06:15 UTC, vérifié sur main en e9678b7 et libéré à 06:17 UTC |
| U06-S | A0 | 33b582d | diag-004 · migrations et rapprochement catalogue, répartiteur facial, recette album et suivi | 2026-12-19 06:22 UTC | 8 000 | DONE · réservé à 06:09 UTC après U06-P/Q/R, validé sur main en c14f5f1 et libéré à 06:13 UTC |
| U06-R | A0 | 85044da | diag-004 · migrations catalogue, recette de migration et suivi U06 | 2026-12-19 06:17 UTC | 6 000 | DONE · réservé après U06-P/Q à 06:05 UTC, validé sur main en 5eda3b7 et libéré à 06:07 UTC |
| U06-Q | A0 | 5debc0e | diag-004 · crates/catalog/src/repository.rs, connections/tests.rs et suivi U06 | 2026-12-19 06:12 UTC | 6 000 | DONE · réservé à 06:00 UTC après U06-P, vérifié sur main en 856d5c3, libéré à 06:03 UTC |
| U06-P | A0 | e537d70 | diag-004 · repository.rs, connections/tests.rs, catalogue CPU et suivi U06 | 2026-12-19 06:12 UTC | 8 000 | DONE · après CAT-008 et U06-O, réservé à 05:56 UTC, producteur vérifié sur main en 3fe0b27, chemins libérés |
| U06-O | A0 | 0309acf | diag-004 · library_tests.rs, recette SFace et suivi | 2026-12-19 06:01 UTC | 8 000 | DONE · réservé à 05:51 UTC après U04-G et U06-M, recette et suite validées sur main en bec9334, chemins libérés à 05:54 UTC |
| U06-N | A0 | 2c3ac6d | diag-004 · background_jobs.rs et ses tests, RTX exclusive, suivi U06 | 2026-12-19 05:57 UTC | 8 000 | DONE · réservé à 05:47 UTC après U06-J/M, validé sur main en 40bf44d, RTX et chemins libérés à 05:49 UTC |
| U06-M | A0 | 861570c | diag-004 · src-tauri/src/library_tests.rs, recette YuNet sur copies et suivi AI-011 | 2026-12-19 05:51 UTC | 10 000 | DONE · réservé à 05:41 UTC, recette et suite applicative validées sur main en 791b997, chemins libérés |
| U06-L | A0 | 1315c57 | diag-004 · réglage général, IPC, Performances, recette WebView et suivi | 2026-12-19 05:41 UTC | 10 000 | DONE · réservé à 05:31 UTC, recettes ancien profil et profil neuf sur main en 2cd5cf3 et 73e4e96, chemins libérés à 05:40 UTC |
| U06-K | A0 | 17b284e | diag-004 · revue AI-011, plan-visages, fiche V1 et suivi U06 | 2026-12-19 05:32 UTC | 5 000 | DONE · revue réservée à 05:28 UTC après U06-J, trois modes validés, chemins libérés |
| U06-J | A0 | 07a2571 | diag-004 · catalogue, commande Indexation, répartiteur, recette WebView CUDA, RTX et suivi | 2026-12-19 05:35 UTC | 8 000 | DONE · réservé après U06-H/I à 05:19 UTC, recettes CUDA et YuNet sur main en 95b0f84, RTX et chemins libérés à 05:26 UTC |
| U06-I | A0 | b307a55 | diag-004 · motif horaire du répartiteur, recette WebView CUDA, RTX exclusive et suivi | 2026-12-19 05:27 UTC | 8 000 | DONE · réservé à 05:11 UTC après U06-A/B/G/H, WebView et suite sur main en 5990c9c, RTX et chemins libérés à 05:16 UTC |
| U06-H | A0 | 61b6da2 | diag-004 · catalogue, répartiteur, commande Indexation, recette et suivi | 2026-12-19 05:17 UTC | 8 000 | DONE · après U06-G, dérogation YuNet vérifiée sur main en ef6a0f5, recette V11 en c42b67b, libéré à 05:10 UTC |
| U06-G | A0 | eadfb0d | diag-004 · recette CUDA, pilote de restitution, RTX exclusive, plan et registre | 2026-12-19 05:12 UTC | 8 000 | DONE · après U06-C/E, restitution vérifiée sur main en 050bfad, réservation libérée à 05:00 UTC |
| U06-F | A0 | a874129 | diag-004 · library_tests.rs, pilote de mesure mémoire YuNet, suivi U06 et registre | 2026-12-19 05:08 UTC | 8 000 | DONE · après U06-D et E, sortie du worker CPU vérifiée sur main en 7f48f2f, réservation libérée |
| U06-E | A0 | b99f0c2 | diag-004 · recette Windows de restitution mémoire CUDA, RTX exclusive, suivi U06 et registre | 2026-12-19 05:00 UTC | 8 000 | DONE · mesure des deux PID validée en 8ad7fc6 sur main, réservation libérée |
| U06-D | A0 | 2109126 | diag-004 · library_tests.rs et worker.rs, recette CPU, suivi U06 et registre | 2026-12-19 04:56 UTC | 8 000 | DONE · après U06-C, 4c60de9 validé sur main, réservation libérée |
| U06-C | A0 | 2c40e4d | diag-004 · background_jobs.rs et ses tests, GPU de qualification, suivi U06 et registre | 2026-12-19 04:53 UTC | 8 000 | DONE · U06-A et B validées, 8915827 vérifié sur main à 04:42 UTC, réservation libérée |
| U06-B | A0 | 61f7b90 | diag-004 · pilote WebView CUDA, suivi U06 et registre | 2026-12-19 04:47 UTC | 8 000 | DONE · U03-BQ et U06-A intégrées, 5bf9407 vérifié sur main à 04:36 UTC, réservation libérée |
| U06-A | A0 | f429f0d | diag-004 · admission CUDA, réglages partagés, recette native et suivi | 2026-12-19 04:45 UTC | 8 000 | DONE · prérequis AI-009, AI-010, CAT-008 et UI-003 validés, f686f8c vérifié sur main, réservation libérée |
| U05-I | A0 | 5e9ee08 | diag-004 · recette Personnes P1/P2/P3, seed WebView et suivi | 2026-12-19 04:35 UTC | 8 000 | DONE · après U05-H, 74678c8 intégré, deux propositions confirmées et trois listes relues après redémarrage, réservation libérée |
| U05-H | A0 | aed0497 | diag-004 · recherche catalogue et galerie, Personnes, recette Windows et suivi | 2026-12-19 04:25 UTC | 8 000 | DONE · photos communes après redémarrage, 5c08402 à 820e4b8 intégrés, réservation libérée |
| U05-G | A0 | af64e46 | diag-004 · sélection Personnes, confirmation catalogue et Tauri, recette Windows et suivi | 2026-12-19 04:18 UTC | 8 000 | DONE · 472cb41 et 15a241d vérifiés sur main, réservation libérée |
| U05-F | A0 | f768f95 | diag-004 · catalogue portraits, galerie Tauri, Personnes, recettes et suivi U05 | 2026-12-19 04:10 UTC | 8 000 | DONE · 35e1afd vérifié sur main, réservation libérée à 04:00 UTC |
| U05-E | A0 | 9f3dede | diag-004 · catalogue, ordonnanceur facial, recette applicative et suivi U05 | 2026-12-19 03:57 UTC | 8 000 | DONE · fa24bef et 6e6155b vérifiés sur main, réservation libérée |
| U05-D | A0 | fc1ad32 | diag-004 · migration, regroupement par bloc, recette catalogue et suivi | 2026-12-19 03:58 UTC | 8 000 | DONE · be76f61 vérifié sur main, réservation libérée |
| U05-C | A0 | b5e297c | diag-004 · voisinage inter-lots, recette catalogue et suivi U05 | 2026-12-19 03:54 UTC | 8 000 | DONE · 903e0c5 vérifié sur main, réservation libérée |
| U05-B | A0 | 344974b | diag-004 · migration des séparations, API catalogue, requête de voisinage, recette catalogue et suivi U05 | 2026-12-19 03:48 UTC | 8 000 | DONE · aebb3b7 vérifié sur main, réservation libérée |
| U05-A | A0 | 09a695e | diag-004 · catalogue, recette de voisinage SFace et suivi U05 | 2026-12-19 03:43 UTC | 8 000 | DONE · 72a3348 validé sur main, 53 tests catalogue, réservation libérée |
| U04-K | A0 | e4aebd7 | runtime-check · recette gallery-{faces,webview}.ps1, seed library_tests.rs, preuves u04-k et suivi U04.2 | 2026-12-19 03:18 UTC | 10 000 | DONE · 62e6fe4 vérifié sur main, libéré à 03:11 UTC |
| U04-J | A0 | f59a956 | runtime-check · recette gallery-faces.ps1, journaux u04-j et suivi U04.2 | 2026-12-19 03:15 UTC | 5 000 | DONE · U04-I validée, 99dbea8 vérifié sur main, libéré à 03:05 UTC |
| U04-I | A0 | ddcae9f | runtime-check · liste catalogue SFace, commande galerie, rubrique Personnes et ouverture du cadre, recette WebView et suivi U04.2 | 2026-12-19 03:09 UTC | 8 000 | DONE · U04-H validée, 6c6368a vérifié sur main, libéré à 02:58 UTC |
| U04-H | A0 | a66b6fa | runtime-check · catalogue SFace, DTO et panneau Visages, recettes applicative et WebView (qualify-gallery-webview, support/gallery-{webview,faces}), suivi U04.2 | 2026-12-19 02:56 UTC | 8 000 | DONE · U04-G validée, 764287b et b2a127c vérifiés sur main, libéré à 02:51 UTC |
| U04-F | A0 | 40460c3 | runtime-check · répartiteur et worker Rust, recette CPU, suivi U04.1 | 2026-12-19 02:40 UTC | 8 000 | DONE · U04-B à E intégrés, a40ffd1 et be3de41 vérifiés sur main, libéré à 02:34 UTC |
| U04-E | A0 | ba29a69 | runtime-check · migration catalogue et test, preuve target/plan-unique/u04-e*, suivi U04.1 | 2026-12-19 02:36 UTC | 8 000 | DONE · libéré après validation de cb052b1 sur main à 02:24 UTC |
| U04-D | A0 | 4d3d0a5 | runtime-check · crates/catalog, recette CPU target/plan-unique/u04-d*, suivi U04.1 | 2026-12-19 02:31 UTC | 8 000 | DONE · réservé après U04-C, libéré à 02:19 UTC après validation de 841df74 sur main |
| U04-A | A0 | c9057b0 | runtime-check · catalogue (migration, accès aux empreintes), recette CPU target/plan-unique/u04-a*, suivi U04.1 | 2026-12-19 02:15 UTC | 8 000 | DONE · réservé après U03-CP, libéré à 02:04 UTC après validation de 0a92d90 sur main |
| U03-CP | A0 | 2b88ccd | runtime-check · ADR-0028, registre et plan U03 | 2026-12-19 02:09 UTC | 6 000 | DONE · réservé à 01:56 UTC après CO, libéré à 01:58 UTC après revue et intégration de e1e4e44 |
| U03-CO | A0 | 346daf3 | runtime-check · worker/faces/fgnet*, preuves target/plan-unique/u03-co*, suivi U03.2, RTX exclusive | 2026-12-19 02:08 UTC | 8 000 | DONE · réservé après CN à 01:53 UTC, libéré après validation de c9c9a32 sur main à 01:55 UTC |
| U03-CN | A0 | dffdf79 | runtime-check · worker/faces/measure_second_reference.py, preuves target/plan-unique/u03-cn*, suivi U03.2, RTX exclusive | 2026-12-19 02:00 UTC | 6 000 | DONE · réservé après CM à 01:48 UTC, libéré après vérification de 52b3993 sur main à 01:50 UTC |
| U03-CM | A0 | 547f54d | runtime-check · qualification mono-identité worker/faces, preuves target/plan-unique/u03-cm*, suivi U03.2, RTX exclusive | 2026-12-19 01:55 UTC | 8 000 | DONE · libéré à 01:46 UTC après vérification de 6c1212f sur main |
| U03-CL | A0 | 4558865 | runtime-check · annotations de test et comparaison worker/faces, copies et preuves target/plan-unique/u03-cl*, suivi U03.2, RTX exclusive | 2026-12-19 01:52 UTC | 8 000 | DONE · après CK, libéré à 01:42 UTC après vérification de f22391a sur main |
| U03-CK | A0 | 5890b05 | runtime-check · annotations de calibration worker/faces, copies et preuves target/plan-unique/u03-ck*, suivi U03.2, CPU | 2026-12-19 01:38 UTC | 6 000 | DONE · réservé à 01:32 UTC après CJ, libéré à 01:36 UTC après vérification de 75a255a sur main |
| U03-CJ | A0 | 39f859b | runtime-check · annotations STS-87, comparaison worker/faces, copies et preuves target/plan-unique/u03-cj*, suivi U03.2, RTX exclusive | 2026-12-19 01:43 UTC | 6 000 | DONE · réservé après CI à 01:28 UTC, libéré après vérification de e3cab1f sur main à 01:31 UTC |
| U03-CI | A0 | 2e1017f | runtime-check · annotations de calibration de groupe, copies et preuves target/plan-unique/u03-ci*, suivi U03.2, CPU | 2026-12-19 01:38 UTC | 6 000 | DONE · réservé après CH à 01:24 UTC, libéré après vérification de 3662903 sur main |
| U03-CH | A0 | f440723 | runtime-check · préparation du corpus et comparaison des classements sous worker/faces, preuves target/plan-unique/u03-ch*, suivi U03.2, RTX exclusive | 2026-12-19 01:34 UTC | 6 000 | DONE · réservé à 01:20 UTC après CG et BX, libéré après vérification de 0f1fd06 sur main |
| U03-CG | A0 | 92263e2 | runtime-check · annotations Gemini, recette et copies target/plan-unique/u03-cg*, suivi U03.2, CPU | 2026-12-19 01:30 UTC | 6 000 | DONE · réservé à 01:16 UTC après CF, libéré après vérification de 219a5af sur main |
| U03-CF | A0 | f150e8f | runtime-check · annotations Kelly, copies et recette target/plan-unique/u03-cf*, suivi U03.2, CPU | 2026-12-19 01:26 UTC | 6 000 | DONE · réservé à 01:12 UTC après CE, libéré à 01:14 UTC après vérification de 0890043 sur main |
| U03-CE | A0 | f6df3a7 | runtime-check · annotations navy_test_annotations.json, copies et recette target/plan-unique/u03-ce*, suivi U03.2, CPU | 2026-12-19 01:24 UTC | 6 000 | DONE · réservé après CD à 01:09 UTC, libéré à 01:10 UTC après rejeu de ac339bd sur main |
| U03-CD | A0 | 85f458a | runtime-check · annotations de calibration et recette sous worker/faces, copies et preuves target/plan-unique/u03-cd*, suivi U03.2, CPU | 2026-12-19 01:20 UTC | 8 000 | DONE · réservé à 01:05 UTC après CC, libéré à 01:07 UTC après rejeu de 288a2ac sur main |
| U03-CC | A0 | 78060ab | runtime-check · annotations du témoin inconnu sous worker/faces, copies et recette target/plan-unique/u03-cc*, suivi U03.2, CPU | 2026-12-19 01:12 UTC | 6 000 | DONE · après CB, libéré à 01:03 UTC après rejeu de ac7f806 sur main |
| U03-CB | A0 | 0941f4e | runtime-check · recette interséance Apollo sous worker/faces, copies isolées target/plan-unique/u03-cb, suivi U03 | 2026-12-19 01:10 UTC | 6 000 | DONE · réservé après CA, libéré à 00:59 UTC après le rejeu de 8b8307f sur main |
| U03-CA | A0 | 7175a32 | runtime-check · worker/faces/{prepare_sface_corpus,qualify_sface_retrieval,test_sface_retrieval}.py, suivi U03.2, CPU | 2026-12-19 01:04 UTC | 8 000 | DONE · après BY et BZ, libéré à 00:56 UTC après revue de 28e2e41 sur main |
| U03-BZ | A0 | c2b968f | runtime-check · worker/faces/prepare_sface_corpus.py, suivi U03.2, CPU | 2026-12-19 01:01 UTC | 8 000 | DONE · après BR et BY, libéré à 00:52 UTC après revue de 6b15825 sur main |
| U03-BY | A0 | dfcd316 | runtime-check · worker/faces/{qualify,test}_sface_retrieval.py et suivi U03.2, CPU | 2026-12-19 00:56 UTC | 8 000 | DONE · après BX, libéré à 00:48 UTC après revue de b632ea4 sur main |
| U03-BX | A0 | 80e37d5 | runtime-check · worker/faces/qualify_sface_pipeline.py, suivi U03.2, RTX exclusive | 2026-12-19 00:51 UTC | 8 000 | DONE · après BW, libéré à 00:44 UTC après revue de 4d2af7c sur main |
| U03-BW | A0 | db06174 | runtime-check · worker/faces/qualify_sface_pipeline.py et suivi U03.2, RTX exclusive | 2026-12-19 00:48 UTC | 8 000 | DONE · après BV, libéré à 00:39 UTC après revue de ad4f572 sur main |
| U03-BV | A0 | ef11625 | runtime-check · worker/faces/qualify_sface_{pipeline,backends}.py et suivi U03.2, RTX exclusive | 2026-12-19 00:43 UTC | 8 000 | DONE · réservé à 00:33 UTC après BT/BU, libéré à 00:35 UTC après revue de 201a81d sur main |
| U03-BU | A0 | 34aef33 | runtime-check · worker/faces/qualify_sface_{backends,pipeline}.py, suivi U03.2, CPU | 2026-12-19 00:39 UTC | 8 000 | DONE · réservé à 00:29 UTC après BT, libéré à 00:31 UTC après revue de 15db0a1 sur main |
| U03-BT | A0 | 7d54e1f | runtime-check · worker/faces/qualify_sface_backends.py, suivi U03.2, RTX exclusive | 2026-12-19 00:35 UTC | 8 000 | DONE · réservé à 00:25 UTC après BR/BS, libéré à 00:27 UTC après revue de 2a1c004 sur main |
| U03-BS | A0 | 0572b30 | runtime-check · worker/faces/qualify_sface_backends.py et suivi U03.2, RTX exclusive | 2026-12-19 00:28 UTC | 10 000 | DONE · réservée à 00:18 UTC après BR, libérée à 00:23 UTC après revue de aa9511e sur main |
| U03-BR | A0 | 0fff0e5 | runtime-check · worker/faces/qualify_sface_input.py, modèle de qualification dans target, suivi U03.1 | 2026-12-19 00:23 UTC | 10 000 | DONE · réservée à 00:13 UTC après U03-A à R, libérée à 00:16 UTC après revue de 87cc234 sur main, CPU |
| U03-BQ | A0 | 40f6359 | runtime-check · recette WebView CUDA dans src-tauri/tests, profil de qualification dans library_tests.rs, suivi U03 · RTX exclusive | 2026-12-19 00:12 UTC | 10 000 | DONE · réservée à 00:01 UTC après BP, libérée à 00:11 UTC après rejeu de d891d10 sur main |
| U03-BP | A0 | 74d7f23 | runtime-check · gallery.rs, library/background_jobs et recette matérielle, suivi U03 · RTX exclusive | 2026-12-19 00:03 UTC | 10 000 | DONE · réservé à 23:53 UTC après BN/BO, libéré à 23:59 UTC après le rejeu de dc0795d sur main |
| U03-BO | A0 | dd78309 | runtime-check · library.rs, background_jobs, image_analysis et test matériel, suivi U03 · RTX exclusive | 2026-12-19 00:04 UTC | 6 000 | DONE · réservé à 23:49 UTC après BI/BJ/BN, libéré à 23:52 UTC après rejeu de dab9493 sur main, progression du lot CUDA validée sur RTX 3090 |
| U03-BN | A0 | 5fd5f22 | runtime-check · src/main.tsx, IndexingDashboard.tsx, src-tauri/src/library_tests.rs, src-tauri/tests/support/gallery-webview.ps1 et suivi | 2026-12-18 23:56 UTC | 8 000 | DONE · après BM/BJ, réservation de 23:42 UTC libérée à 23:47 UTC après rejeu de 2daaba5 sur main en WebView, témoin générique et reprise faciale validés |
| U03-BM | A0 | 7f9a55e | runtime-check · lecture catalogue jobs.rs, commande Indexation gallery.rs et main.rs, test background_jobs/tests.rs, suivi U03 | 2026-12-18 23:51 UTC | 6 000 | DONE · après BI, BK et BL, réservé à 23:37 UTC et libéré à 23:40 UTC après rejeu de 30dff0e sur main, CPU et profil synthétique |
| U03-BL | A0 | 312f306 | runtime-check · admission de qualification dans library/image_analysis.rs, pilotes WebView GPU sous src-tauri/tests, suivi U03 | 2026-12-18 23:45 UTC | 8 000 | DONE · après BH, BJ et BK, réservé à 23:30 UTC et libéré à 23:35 UTC après rejeu de f2e015a sur main, bureau Windows et CPU |
| U03-BK | A0 | ac403dc | runtime-check · recette native GPU indisponible dans library/background_jobs/tests.rs et suivi U03 | 2026-12-18 23:40 UTC | 6 000 | DONE · après BG et BJ, réservation CPU libérée après rejeu de a16fd76 sur main avant 23:40 UTC |
| U03-BJ | A0 | 8ecad8e | runtime-check · répartiteur, bibliothèque, IPC Indexation, tableau de bord, recette GPU et suivi U03 | 2026-12-18 23:34 UTC | 6 000 | DONE · réservé à 23:19 UTC après BI, libéré à 23:23 UTC après rejeu de a40d026 sur main, jeton GPU libre |
| U03-BI | A0 | d8c66d4 | runtime-check · admission dans scheduler/planning.rs, test library/background_jobs/tests.rs et qualify-gpu-usage.py, suivi U03 · RTX exclusive | 2026-12-18 23:29 UTC | 6 000 | DONE · réservé à 23:14 UTC après BH, libéré après rejeu de 25528fc sur main avant 23:19 UTC |
| U03-BH | A0 | e4407b4 | runtime-check · recette WebView dans src-tauri/tests, suivi U03 | 2026-12-18 23:23 UTC | 8 000 | DONE · après BG, réservé à 23:08 UTC et libéré à 23:12 UTC après rejeu de 38600de sur main, CPU et bureau Windows |
| U03-BG | A0 | 1c78c05 | runtime-check · planning/tests.rs, suivi U03 | 2026-12-18 23:12 UTC | 5 000 | DONE · réservé à 23:03 UTC après BF, libéré à 23:05 UTC après rejeu de 4883f0c sur main |
| U03-BF | A0 | 8ac9b02 | runtime-check · tests d’admission dans planning/tests.rs, recette GPU dans src-tauri/tests, suivi U03 · RTX exclusive | 2026-12-18 23:08 UTC | 6 000 | DONE · réservé à 22:59 UTC après BE, libéré à 23:01 UTC après rejeu de 1ce267b sur main |
| U03-BE | A0 | 8ea6f1b | runtime-check · collecteur Windows, ordonnanceur, dépendances Cargo, recette GPU, suivi U03 · RTX exclusive | 2026-12-18 23:06 UTC | 8 000 | DONE · réservé à 22:51 UTC après BD, libéré à 22:57 UTC après rejeu de e18af84 sur main |
| U03-BD | A0 | 4388069 | runtime-check · recette de mesure RTX 3090 dans src-tauri/tests, GPU exclusif, suivi U03 | 2026-12-18 22:54 UTC | 6 000 | DONE · réservé à 22:47 UTC après BC, libéré à 22:50 UTC après rejeu de 574af4f sur main |
| U03-BC | A0 | 3bd9f95 | runtime-check · qualify-gallery-webview.ps1, support/gallery-webview.ps1 et suivi U03 | 2026-12-18 22:55 UTC | 8 000 | DONE · réservé à 22:39 UTC après AX, BA et BB, libéré à 22:45 UTC après rejeu de 04b0d22 sur main, CPU |
| U03-BB | A0 | 99f008f | runtime-check · qualify-gallery-webview.ps1, support/gallery-webview.ps1 et suivi U03 | 2026-12-18 22:44 UTC | 8 000 | DONE · réservé après AX, AY et BA à 22:30 UTC, libéré à 22:38 UTC après rejeu de 10f6f3c et de la fermeture horaire sur main, CPU |
| U03-BA | A0 | 29f10af | runtime-check · library/profile_schedule.rs, library/image_analysis.rs, library/background_jobs/tests.rs, background_policy.rs, IndexingDashboard.tsx, pilotes qualify-gallery-webview.ps1 et support/gallery-webview.ps1, suivi U03 | 2026-12-18 22:34 UTC | 8 000 | DONE · réservé à 22:20 UTC après AY/AZ, libéré à 22:28 UTC après rejeu de 326cb7b sur main, CPU |
| U03-AZ | A0 | 8c2b695 | runtime-check · PerformanceSettings.tsx, support/gallery-webview.ps1 et suivi U03 | 2026-12-18 22:28 UTC | 8 000 | DONE · après AY, libéré à 22:18 UTC après rejeu de c6acb88 sur main, CPU |
| U03-AY | A0 | 7018920 | runtime-check · profil de planification, admission CPU et tests Rust associés, suivi U03 | 2026-12-18 22:22 UTC | 8 000 | DONE · réservé à 22:08 UTC après AX et prérequis AI-011, libéré à 22:12 UTC après rejeu de 0910993 sur main, CPU |
| U03-AX | A0 | 8e82118 | runtime-check · gallery.rs, qualify-gallery-webview.ps1 et support/gallery-webview.ps1, suivi A0 | 2026-12-18 22:09 UTC | 8 000 | DONE · réservé à 21:53 UTC après AW, libéré à 22:06 UTC après rejeu de d5cc6eb sur main, CPU |
| U03-AW | A0 | bcae127 | runtime-check · src-tauri/src/library_tests.rs, suivi A0 | 2026-12-18 22:04 UTC | 8 000 | DONE · réservé à 21:49 UTC après AV, libéré à 21:52 UTC après rejeu de 3536407 sur main, CPU |
| U03-AV | A0 | 718a292 | runtime-check · qualify-gallery-webview.ps1 et support/gallery-webview.ps1, suivi A0 | 2026-12-18 21:58 UTC | 8 000 | DONE · réservé à 21:43 UTC, libéré à 21:48 UTC après rejeu de eb10b3b sur main, CPU |
| U03-AU | A0 | 680e5b0 | runtime-check · IndexingDashboard, jours du formulaire Performances, recette gallery-webview, suivi A0 | 2026-12-18 21:51 UTC | 8 000 | DONE · réservé à 21:37 UTC, libéré à 21:41 UTC après rejeu de d9a09c5 sur main, CPU |
| U03-AT | A0 | aa08179 | runtime-check · src-tauri/src (galerie, bibliothèque, commande et test), suivi U03 | 2026-12-18 21:46 UTC | 8 000 | DONE · libéré à 21:36 UTC après rejeu de 1823e0f sur main, CPU |
| U03-AS | A0 | 9e10d07 | runtime-check · recette WebView pause manuelle et admission horaire, suivi U03 | 2026-12-18 21:40 UTC | 8 000 | DONE · libéré à 21:32 UTC après rejeu de 2db67e7 sur main, CPU |
| U03-AR | A0 | a1e157c | runtime-check · politique horaire du consommateur facial, recette WebView et suivi U03 | 2026-12-18 21:34 UTC | 8 000 | DONE · après AQ, libéré à 21:26 UTC après rejeu de af60b05 sur main, CPU |
| U03-AQ | A0 | ec848bc | runtime-check · src/main.tsx, src/components/PerformanceSettings.tsx, recette du formulaire et suivi U03 | 2026-12-18 21:28 UTC | 8 000 | DONE · après AP et les prérequis AI-011, libéré à 21:22 UTC après rejeu de 05532ba sur main, CPU |
| U03-AP | A0 | f5761c7 | runtime-check · réglages horaires natifs et IPC dans src-tauri, Cargo.lock, suivi U03 | 2026-12-18 21:24 UTC | 8 000 | DONE · réservé après AO et les prérequis AI-011, libéré à 21:17 UTC après rejeu de 00e1a64 sur main, CPU |
| U03-AO | A0 | 7b70b3f | runtime-check · src-tauri/src/{background_policy,library/image_analysis,library_tests,gallery}.rs, tests library/background_jobs, suivi U03 | 2026-12-18 21:20 UTC | 8 000 | DONE · réservé à 21:10 UTC après AN et les prérequis AI-011, libéré à 21:12 UTC après rejeu de 4ba0dd8 sur main, CPU |
| U03-AN | A0 | e1d0774 | runtime-check · pilote support/gallery-webview.ps1, crates/catalog/src/jobs.rs, src-tauri/src/{gallery,main}.rs, src/{main.tsx,indexing-monitor.ts}, test indexing-monitor et suivi U03 | 2026-12-18 21:14 UTC | 8 000 | DONE · réservé à 21:03 UTC après U03-AM, libéré à 21:08 UTC après rejeu de d057d69 sur main, CPU |
| U03-AM | A0 | baad29d | runtime-check · src-tauri/tests/support/gallery-webview.ps1 et suivi U03 | 2026-12-18 21:10 UTC | 8 000 | DONE · réservé à 20:59 UTC après U03-AH/AJ/AL, libéré à 21:01 UTC après rejeu de 1256e20 sur main, CPU |
| U03-AL | A0 | e4c59f3 | runtime-check · deux pilotes PowerShell gallery-webview, suivi U03 | 2026-12-18 21:05 UTC | 8 000 | DONE · réservé à 20:54 UTC après U03-AK, libéré à 20:57 UTC après rejeu de 91b37e8 sur main, CPU |
| U03-AK | A0 | 82a03cd | runtime-check · deux pilotes PowerShell gallery-webview, suivi U03 | 2026-12-18 21:00 UTC | 8 000 | DONE · réservé à 20:49 UTC après U03-AH/AJ, libéré à 20:53 UTC après rejeu de 296d341 sur main, CPU |
| U03-AJ | A0 | b79fae5 | runtime-check · PhotoViewer.tsx, library.rs, library/background_jobs.rs et tests, library_tests.rs (manifeste), gallery.rs, main.rs, suivi U03 | 2026-12-18 20:53 UTC | 10 000 | DONE · réservé à 20:43 UTC après U03-AI, libéré à 20:47 UTC après rejeu de 8b1edf2 sur main, CPU |
| U03-AI | A0 | e1c06f4 | runtime-check · crates/catalog (sélection du prochain travail et test), suivi U03 | 2026-12-18 20:49 UTC | 6 000 | DONE · réservé à 20:39 UTC après U03-AH, libéré à 20:42 UTC après rejeu de 10d809d sur main, CPU |
| U03-AH | A0 | 3e3202e | runtime-check · src-tauri/{Cargo.toml,src/gallery.rs,tests/qualify-gallery-webview.ps1,tests/support/gallery-webview.ps1}, src/components/IndexingDashboard.tsx, suivi U03 | 2026-12-18 20:45 UTC | 10 000 | DONE · réservé à 20:32 UTC après U03-AE/AF/AG, libéré à 20:37 UTC après rejeu WebView de 195c6cd sur main, CPU |
| U03-AG | A0 | de4f050 | runtime-check · crates/catalog/src/jobs.rs, src-tauri/src/{gallery.rs,main.rs,library/background_jobs.rs,library/image_analysis.rs,library/background_jobs/tests.rs,library_tests.rs}, suivi U03 | 2026-12-18 20:35 UTC | 6 000 | DONE · réservé à 20:26 UTC après U03-AF, libéré à 20:30 UTC après rejeu de 97860d1 sur main, CPU |
| U03-AF | A0 | 122f418 | runtime-check · crates/catalog/src/jobs.rs, src-tauri/src/{gallery.rs,main.rs,library/background_jobs.rs,library/background_jobs/tests.rs,library_tests.rs}, suivi U03 | 2026-12-18 20:26 UTC | 6 000 | DONE · réservé à 20:20 UTC après U03-AE, libéré à 20:24 UTC après rejeu de 68281bb sur main, CPU |
| U03-AE | A0 | d3624c7 | runtime-check · src-tauri/tests/{qualify-gallery-webview.ps1,support/gallery-webview.ps1}, suivi U03 | 2026-12-18 20:24 UTC | 10 000 | DONE · réservé après U03-AD à 20:14 UTC, libéré à 20:19 UTC après rejeu WebView de 6a1c3c2 sur main, CPU |
| U03-AD | A0 | 1f4af71 | runtime-check · crates/catalog/src/jobs.rs, src-tauri/src/{gallery.rs,library.rs,library/background_jobs.rs}, suivi U03 | 2026-12-18 20:19 UTC | 6 000 | DONE · réservé à 20:09 UTC après U03-AC, libéré à 20:12 UTC après rejeu de 5a54839 sur main, CPU |
| U03-AC | A0 | d0f98e5 | runtime-check · src-tauri/src/{gallery.rs,library/image_analysis.rs,library_tests.rs}, suivi U03 | 2026-12-18 20:15 UTC | 6 000 | DONE · réservé à 20:05 UTC après U03-AA/AB, libéré à 20:07 UTC après rejeu de dcda195 sur main, CPU |
| U03-AB | A0 | fa69067 | runtime-check · crates/catalog (jobs, migration, tests), suivi U03 | 2026-12-18 20:10 UTC | 6 000 | DONE · réservé à 20:01 UTC après U03-AA, libéré à 20:03 UTC après rejeu de ce81eaa sur main, CPU |
| U03-AA | A0 | 325fe12 | runtime-check · crates/catalog/src/jobs.rs, src-tauri/src/{frontend_contract,gallery,main}.rs, suivi U03 | 2026-12-18 20:02 UTC | 6 000 | DONE · après U03-Z, libéré à 19:59 UTC après rejeu de b685993 sur main, CPU |
| U03-Z | A0 | ee0acf7 | runtime-check · src-tauri/src/gallery.rs, library.rs, library/background_jobs.rs, library_tests.rs et suivi U03 | 2026-12-18 20:00 UTC | 6 000 | DONE · réservé à 19:49 UTC après U03-V/Y, libéré à 19:54 UTC après rejeu de 3b511c1 sur main, CPU |
| U03-Y | A0 | 65662b9 | runtime-check · src-tauri/Cargo.toml, src-tauri/src/gallery.rs, recette native et suivi U03 | 2026-12-18 19:54 UTC | 6 000 | DONE · réservé après U03-V/W/X à 19:44 UTC, libéré à 19:47 UTC après rejeu de 032e374 sur main, CPU |
| U03-X | A0 | 7362f62 | runtime-check · gallery.rs, main.rs, library/background_jobs.rs, worker/scheduler/dispatch.rs, tests et suivi U03 | 2026-12-18 19:49 UTC | 6 000 | DONE · après U03-V/W, libéré à 19:42 UTC après les cinq tests de 22cce82 sur main |
| U03-W | A0 | 0f07ebc | runtime-check · src-tauri/src/library.rs, library/image_analysis.rs, worker/scheduler et library_tests.rs, suivi U03 | 2026-12-18 19:44 UTC | 6 000 | DONE · réservé à 19:35 UTC après U03-V et AI-011-F/H, libéré à 19:38 UTC après rejeu de 7e4d192 sur main, CPU |
| U03-V | A0 | 2f3f4b5 | runtime-check · crates/catalog/src/sources.rs, src-tauri/src/gallery.rs, library/background_jobs.rs, library_tests.rs et suivi U03 | 2026-12-18 19:39 UTC | 6 000 | DONE · réservé à 19:30 UTC après U03-U, libéré à 19:34 UTC après rejeu de 4b98642 sur main |
| U03-U | A0 | 4f9a9c9 | runtime-check · crates/catalog/src/jobs.rs, src-tauri/src/library/background_jobs.rs, src-tauri/src/library_tests.rs et suivi U03 | 2026-12-18 19:34 UTC | 6 000 | DONE · réservé à 19:25 UTC après U03-T, libéré à 19:28 UTC après les quatre contrôles de 6b4ea91 sur main |
| U03-T | A0 | ca83d3c | runtime-check · crates/catalog/src/gallery.rs, src-tauri/src/library/image_analysis.rs, src-tauri/src/library_tests.rs et suivi U03 | 2026-12-18 19:28 UTC | 6 000 | DONE · réservé à 19:20 UTC après U03-S et AI-011-G/H, libéré à 19:23 UTC après rejeu de 1d80aa5 sur main |
| U03-S | A0 | 4624473 | runtime-check · src-tauri/src/library_tests.rs, suivi U03 et target/plan-unique/u03-s* | 2026-12-18 19:23 UTC | 6 000 | DONE · réservé à 19:15 UTC après AI-008, QA-001 et U03-R, libéré à 19:18 UTC après rejeu de e198fad sur main |
| U03-R | A0 | 1a0f6ab | runtime-check · worker/faces/qualify_profile.py, suivi U03 et target/plan-unique/u03-r* | 2026-12-18 19:18 UTC | 6 000 | DONE · réservé à 19:11 UTC après AI-008, QA-001 et U03-Q, libéré à 19:13 UTC après rejeu des quatre mesures de 2961cbf et du témoin Apollo sur main |
| U03-Q | A0 | ea96b7a | runtime-check · worker/faces/qualify_profile.py, suivi U03 et target/plan-unique/u03-q* | 2026-12-18 19:15 UTC | 6 000 | DONE · réservé à 19:08 UTC après AI-008, QA-001 et U03-P, libéré à 19:10 UTC après rejeu des quatre mesures de f0fa950 sur main |
| U03-P | A0 | 663f990 | runtime-check · worker/faces/qualify_negatives.py, suivi U03 et target/plan-unique/u03-p* | 2026-12-18 19:11 UTC | 6 000 | DONE · réservé à 19:05 UTC après AI-008, QA-001 et U03-O, libéré à 19:07 UTC après rejeu des huit mesures de 3944401 et des 36 passes U03-L sur main |
| U03-O | A0 | 1bd4a1e | runtime-check · docs/action-plan/u03-o-calibration.md et suivi U03 | 2026-12-18 19:09 UTC | 6 000 | DONE · réservé à 19:02 UTC après AI-008, QA-001 et U03-N, libéré à 19:04 UTC après rejeu des 44 mesures de 697ccc0 sur main |
| U03-N | A0 | 3219eaf | runtime-check · worker/faces/qualify_profile.py et suivi U03 | 2026-12-18 19:06 UTC | 6 000 | DONE · réservé à 18:59 UTC après AI-008, QA-001 et U03-M, libéré à 19:00 UTC après rejeu des six mesures de 337ed7b sur main |
| U03-M | A0 | 872364e | runtime-check · worker/faces/qualify_profile.py et suivi U03 | 2026-12-18 19:02 UTC | 6 000 | DONE · réservé à 18:56 UTC après AI-008, QA-001 et U03-L, libéré à 18:58 UTC après rejeu des six mesures de 4de3f13 sur main |
| U03-L | A0 | 55124b3 | runtime-check · worker/faces/qualify_negatives.py et suivi U03 | 2026-12-18 19:03 UTC | 6 000 | DONE · réservé à 18:53 UTC après AI-008, QA-001 et U03-K, libéré à 18:55 UTC après rejeu des 36 mesures de 7640024 sur main |
| U03-K | A0 | f828e07 | runtime-check · worker/faces/qualify_profile.py, ADR-0028 et suivi U03 | 2026-12-18 18:57 UTC | 6 000 | DONE · réservé après AI-008, QA-001 et U03-J à 18:51 UTC, libéré à 18:52 UTC après rejeu des 16 mesures de fefb1ca sur main |
| U03-J | A0 | 6240f96 | runtime-check · worker/faces/qualify_profile.py et suivi U03 | 2026-12-18 18:58 UTC | 6 000 | DONE · réservé à 18:48 UTC après AI-008, QA-001 et U03-I, libéré à 18:49 UTC après rejeu de 5b0838f sur main |
| U03-I | A0 | f1955e0 | runtime-check · worker/faces/qualify_profile.py et suivi U03 | 2026-12-18 18:55 UTC | 6 000 | DONE pour la mesure CPU · réservé à 18:45 UTC après AI-008, QA-001 et U03-H, libéré à 18:46 UTC après rejeu de d9bee15 sur main |
| U03-H | A0 | eb8254d | runtime-check · worker/faces/qualify_profile.py et suivi U03 | 2026-12-18 18:53 UTC | 6 000 | DONE pour la mesure CPU · réservé à 18:43 UTC après AI-008, QA-001 et U03-G, libéré à 18:44 UTC après rejeu de 4e659a5 sur main |
| U03-G | A0 | 26d705b | runtime-check · worker/faces/qualify_profile.py et suivi U03 | 2026-12-18 18:50 UTC | 6 000 | DONE pour la scène entière · réservé à 18:40 UTC après AI-008, QA-001 et U03-F, libéré à 18:41 UTC après rejeu de 8693813 sur main |
| U03-F | A0 | 4ebe31c | runtime-check · worker/faces/qualify_profile.py et suivi U03 | 2026-12-18 18:47 UTC | 6 000 | DONE pour la mesure · réservé à 18:37 UTC après AI-008, QA-001 et U03-E, libéré à 18:38 UTC après rejeu de 1619609 sur main |
| U03-E | A0 | 795e31c | runtime-check · worker/faces/qualify_crop.py et suivi U03 | 2026-12-18 18:40 UTC | 6 000 | DONE pour la mesure · réservé à 18:34 UTC après AI-008, QA-001 et U03-C/D, libéré à 18:35 UTC après rejeu de 41ef068 sur main |
| U03-D | A0 | 266ff10 | runtime-check · worker/faces/qualify_profile.py et suivi U03 | 2026-12-18 18:41 UTC | 6 000 | DONE pour la mesure · réservé à 18:31 UTC après AI-008, QA-001 et U03-C, libéré à 18:32 UTC après rejeu de ed6346c sur main |
| U03-C | A0 | b42939d | runtime-check · worker/faces/qualify_landmarks.py et suivi U03 | 2026-12-18 18:38 UTC | 6 000 | DONE pour la mesure · réservé à 18:28 UTC après U03-B, libéré à 18:30 UTC après rejeu de 0ac77a7 sur main · deux dépassements sur la vue inclinée |
| U03-B | A0 | e85231b | runtime-check · worker/faces/qualify_groups.py et suivi U03 | 2026-12-18 18:31 UTC | 6 000 | DONE · réservé à 18:25 UTC après U03-A, libéré à 18:26 UTC après rejeu des six mesures de 299855d sur main |
| U03-A | A0 | 3e036e6 | runtime-check · worker/faces/qualify_resolution.py et suivi U03 | 2026-12-18 18:32 UTC | 6 000 | DONE · réservé à 18:22 UTC après AI-008 et QA-001, libéré à 18:24 UTC après rejeu de 95eb076 sur main |
| U02-Z | A0 | 4156120 | runtime-check · crates/catalog/src/connections/tests.rs et suivi U02 | 2026-12-18 18:28 UTC | 6 000 | DONE · réservé à 18:18 UTC après U02-Y, libéré à 18:20 UTC · d64a7a6 intégré, plein texte et trois exports vérifiés |
| U02-Y | A0 | 05bb9b8 | runtime-check · library_tests.rs, support/gallery-faces.ps1 et suivi U02 | 2026-12-18 18:24 UTC | 6 000 | DONE · réservé à 18:14 UTC après U02-X, libéré à 18:16 UTC · 52327f2 intégré, trois recherches vérifiées en galerie après correction |
| U02-X | A0 | bf0cd67 | runtime-check · PhotoViewer.tsx, support/gallery-faces.ps1 et suivi U02 | 2026-12-18 18:19 UTC | 6 000 | DONE · réservé à 18:09 UTC après U02-W, libéré à 18:13 UTC · 4209a8f intégré, correction et recherche vérifiées en WebView |
| U02-W | A0 | 3f7126e | runtime-check · library.rs, library/image_analysis.rs, library_tests.rs, face-detection.ts et suivi U02 | 2026-12-18 18:12 UTC | 6 000 | DONE · réservé à 18:06 UTC après U02-V, libéré à 18:07 UTC · dccde69 intégré, correction qualifiée côté commande |
| U02-V | A0 | e9920e5 | runtime-check · crates/catalog (migration 0016, migrations.rs, repository.rs et connections/tests.rs), suivi U02 | 2026-12-18 18:12 UTC | 6 000 | DONE · réservé à 18:02 UTC après U02-U, libéré à 18:04 UTC · 12d1da7 intégré, correction indépendante qualifiée dans le catalogue |
| U02-U | A0 | f42acff | runtime-check · support/gallery-faces.ps1 et suivi U02 | 2026-12-18 18:07 UTC | 6 000 | DONE · réservé à 17:57 UTC après U02-T, libéré à 18:00 UTC · 538159c intégré, recherche par les deux noms vérifiée en WebView |
| U02-T | A0 | 7db35e6 | runtime-check · support/gallery-faces.ps1 et suivi U02 | 2026-12-18 18:01 UTC | 6 000 | DONE pour l’index plein texte · réservé à 17:51 UTC après U02-S, libéré à 17:56 UTC · 04b527a intégré, contrôle en galerie à reprendre après deux essais |
| U02-S | A0 | f83b1d2 | runtime-check · PhotoViewer.tsx et support/gallery-faces.ps1, suivi U02 | 2026-12-18 17:56 UTC | 6 000 | DONE · réservé après U02-R à 17:46 UTC, libéré à 17:50 UTC · 8b70ecc intégré, quatre passages WebView validés |
| U02-R | A0 | e95c2f1 | runtime-check · recette WebView Visages (qualify-gallery-webview.ps1, support/gallery-{webview,faces}.ps1), library_tests.rs et suivi U02 | 2026-12-18 17:52 UTC | 6 000 | DONE · après U02-Q, libéré à 17:45 UTC · aa14260 intégré, quatre passages WebView réussis |
| U02-Q | A0 | ba241c4 | runtime-check · src/{face-detection.ts,main.tsx,components/PhotoViewer.tsx}, recette WebView Visages et suivi U02 | 2026-12-18 17:46 UTC | 6 000 | DONE · réservé à 17:36 UTC après U02-P, libéré à 17:39 UTC après intégration de cb67dee et deux passages WebView |
| U02-P | A0 | e24e1e6 | runtime-check · src-tauri/src/{gallery.rs,main.rs,library_tests.rs,library/image_analysis.rs}, suivi U02 | 2026-12-18 17:43 UTC | 6 000 | DONE · libéré à 17:34 UTC après intégration de 6f5b8b4, test de réouverture et build Windows réussis |
| U02-O | A0 | f04f796 | runtime-check · crates/catalog/src/{repository.rs,lib.rs,connections/tests.rs}, suivi U02 | 2026-12-18 17:40 UTC | 6 000 | DONE · après U02-N, libéré à 17:31 UTC · ccfbdc8 intégré, 42 tests catalogue réussis |
| U02-N | A0 | 342748d | runtime-check · src/face-detection.ts, main.tsx, components/PhotoViewer.tsx, recette WebView Visages et suivi U02 | 2026-12-18 17:29 UTC | 6 000 | DONE · réservé à 17:23 UTC après U02-M, libéré à 17:28 UTC · 16c1764 intégré, deux passages WebView validés |
| U02-M | A0 | a6b754b | runtime-check · gallery.rs, main.rs, library.rs, library/image_analysis.rs, library_tests.rs et suivi U02 | 2026-12-18 17:25 UTC | 6 000 | DONE · réservé à 17:19 UTC après U02-J à L, libéré à 17:22 UTC · e035ca8 intégré et vérifié |
| U02-L | A0 | e22816a | runtime-check · repository.rs, connections/tests.rs et suivi U02 | 2026-12-18 17:30 UTC | 6 000 | DONE · réservé à 17:16 UTC après U02-J et K, libéré à 17:17 UTC · edd426d intégré, 42 tests catalogue réussis |
| U02-K | A0 | 24cbf4d | runtime-check · repository.rs, lib.rs catalogue, worker/faces.rs, library_tests.rs, contrat TS, PhotoViewer.tsx et suivi U02 | 2026-12-18 17:26 UTC | 6 000 | DONE · réservé à 17:12 UTC après U02-I et J, libéré à 17:14 UTC · ba6e847 intégré, deux identités homonymes relues après réouverture |
| U02-J | A0 | 16cce9c | runtime-check · migration v15, repository.rs, tests catalogue et démarrage, suivi U02 | 2026-12-18 17:22 UTC | 6 000 | DONE · réservé à 17:08 UTC après U02-I, libéré à 17:10 UTC · 5262f85 intégré, 42 tests catalogue et migration du profil réussis |
| U02-I | A0 | 5185ed9 | runtime-check · lecture catalogue, bibliothèque, contrat visionneuse, tests et suivi U02 | 2026-12-18 17:17 UTC | 6 000 | DONE · réservé à 17:02 UTC, libéré à 17:06 UTC · 51a5700 intégré, identifiants relus et sélection vérifiée sur deux lancements WebView |
| U02-H | A0 | 37e7a96 | runtime-check · repository.rs, connections/tests.rs et suivi U02 · révision vers un contenu déjà analysé | 2026-12-18 17:05 UTC | 6 000 | DONE · réservé à 16:59 UTC, libéré à 17:00 UTC · 643c199 intégré, 41 tests catalogue réussis |
| U02-G | A0 | e7bfda7 | runtime-check · migration v14, tests migrations et démarrage, suivi U02 | 2026-12-18 17:10 UTC | 6 000 | DONE · réservé à 16:55 UTC après U02-F, libéré à 16:57 UTC · 7fabe8e intégré, 41 tests catalogue et démarrage v11 réussis |
| U02-F | A0 | d15e09f | runtime-check · repository.rs, connections/tests.rs et suivi U02 · copies présentes à la publication | 2026-12-18 17:07 UTC | 6 000 | DONE · réservé à 16:52 UTC après U02-E, libéré à 16:54 UTC · fdf7b82 intégré, 40 tests catalogue réussis |
| U02-E | A0 | 72e5dd9 | runtime-check · repository.rs, connections/tests.rs et suivi U02 · import après mise en cache YuNet | 2026-12-18 17:05 UTC | 6 000 | DONE · réservé après U02-D, libéré à 16:51 UTC · 22fed04 intégré, 40 tests catalogue réussis |
| U02-D | A0 | 610c671 | runtime-check · publication catalogue des cadres YuNet, tests et suivi U02 | 2026-12-18 17:01 UTC | 6 000 | DONE · réservé à 16:46 UTC après U02-C, libéré à 16:47 UTC · 10a6556 intégré, 40 tests catalogue réussis |
| U02-C | A0 | 782bf96 | runtime-check · migration des zones YuNet v12, tests de migration et de démarrage, suivi U02 | 2026-12-18 16:58 UTC | 6 000 | DONE · réservé à 16:43 UTC après U02-B, libéré à 16:44 UTC · 94eb515 intégré, deux cadres v12 relus avec leurs identifiants en v13 |
| U02-B | A0 | 605a2d0 | runtime-check · connexions et migrations du catalogue, démarrage Library, test et suivi U02 | 2026-12-18 16:53 UTC | 6 000 | DONE · réservé à 16:38 UTC après U02-A, libéré à 16:41 UTC · 7c4b00d intégré, sauvegarde v11 et deux démarrages validés |
| U02-A | A0 | fce6d6e | runtime-check · migration des liens historiques, test catalogue et suivi U02 | 2026-12-18 16:50 UTC | 6 000 | DONE · réservé à 16:35 UTC après U01, libéré à 16:37 UTC · 11fa92f intégré, reprise SQL des deux homonymes vérifiée |
| U01-L | A0 | 6e1810e | runtime-check · pilote qualify-gallery-webview, release et installation de recette, suivi U01 | 2026-12-18 16:45 UTC | 6 000 | DONE · réservé à 16:30 UTC après U01-K, libéré à 16:33 UTC · 82d1ef8 intégré, deux passages sur release installée, manifestes identiques, U01 validé |
| U01-K | A0 | 1c9357d | runtime-check · distribution Windows NSIS, installation isolée et suivi U01 | 2026-12-18 16:42 UTC | 6 000 | DONE · réservé à 16:27 UTC après U01-J, libéré à 16:29 UTC · f6d39b2 intégré, installation neuve, 1 148 fichiers identiques, droits et inférence CPU vérifiés |
| U01-J | A0 | 90ffaa1 | runtime-check · src-tauri/build.rs, sortie Cargo release neuve, suivi U01 | 2026-12-18 16:35 UTC | 6 000 | DONE · réservé à 16:21 UTC après U01-F, H et I, libéré à 16:24 UTC · e1da598 intégré, release neuve qualifiée, deux inférences et quatre copies intactes |
| U01-I | A0 | 969c30e | runtime-check · pilotes qualify-gallery-webview, gallery-webview et gallery-faces, sorties de diagnostic, suivi U01 | 2026-12-18 16:30 UTC | 6 000 | DONE · réservée à 16:16 UTC après U01-E et U01-H, libérée à 16:19 UTC · ea4ac68 intégré, deux diagnostics WebView corrélés au journal, manifestes identiques |
| U01-H | A0 | 1b5d25c | runtime-check · préparation de distribution, installation de développement, sortie u01-f, recette WebView et suivi U01 | 2026-12-18 16:25 UTC | 6 000 | DONE · réservée à 16:10 UTC, libérée à 16:14 UTC · cca63dd intégré, deux passages WebView validés, copies intactes |
| U01-G | A0 | 2ee0e94 | runtime-check · library_tests.rs, pilote WebView Visages et suivi U01 | 2026-12-18 16:15 UTC | 6 000 | DONE · réservé à 16:00 UTC, libéré à 16:08 UTC · b435c6d intégré, catalogue de trois copies et diagnostic aperçu vérifiés en WebView, reprise sur le portrait sous U01 |
| U01-F | A0 | 209ed5d | runtime-check · build Cargo Windows, préparation de distribution et suivi U01 | 2026-12-18 16:10 UTC | 6 000 | DONE · réservé à 15:53 UTC, libéré à 15:57 UTC · b4bec32 intégré, build Cargo neuf et réutilisation validés, deux inférences CPU et quatre copies intactes |
| U01-E | A0 | `13d7bcd` | runtime-check · worker Rust, registre V1, contrat erreurs, visionneuse, tests et suivi U01 | 2026-12-18 16:00 UTC | 6 000 | DONE · libérée à 15:50 UTC · e3f03d8 intégré, deux tests Rust Windows, cinq tests Node et build validés · recette WebView restante sous U01 |
| U01-D | A0 | `2ce6702` | runtime-check · diagnostic aperçu (contrat erreurs V1, bibliothèque, visionneuse, recettes), suivi U01 | 2026-12-18 15:50 UTC | 6 000 | Réservation libérée à 15:47 UTC · diagnostic intégré en 4cd18fd, tests Rust et build validés · recette WebView BLOCKED au sélecteur des copies, reprise sous U01 |
| U01-C | A0 | `d3087da` | worktree runtime-check · worker/distribution, target de préparation, suivi U01 | 2026-12-18 15:45 UTC | 6 000 | DONE · réservé après U01-B, libéré à 15:36 UTC · d59dfb2 intégré, deux inférences CPU et manifeste vérifiés |
| U01-B | A0 | `c623ee1` | worktree runtime-check · install-dev-runtime, qualify-image-runtime, suivi U01 et target/debug/worker-runtime | 2026-12-18 15:35 UTC | 6 000 | DONE · réservé à 15:29 UTC, libéré à 15:32 UTC · 70ca016 intégré en f6bf7ce, inférence CPU sur le runtime adjacent et manifeste vérifiés |
| U01-A | A0 | `dfb03da` | worktree diag-004 · scripts qualify-gallery-webview et support/gallery-webview, test de régression et suivi U01 | 2026-12-18 15:40 UTC | 6 000 | DONE · réservé à 15:26 UTC, FAC-001-B et binaire Cargo disponibles · e78827e intégré, test Windows validé, libéré à 15:27 UTC |
| AI-011-H | A0 | `6805f37` | `.worktrees/ai-011-h` · producteur YuNet dans `src-tauri/src/library/image_analysis.rs`, recette `library/background_jobs/tests.rs` et suivi A0 · `target/priorites/ai-011-h/` | 2026-12-18 03:00 UTC | 8 000 | DONE · réservé à 02:51 UTC · point de reprise à 02:55 UTC · recette SQLite CPU validée, réservation libérée, aucun créneau GPU · fin absolue à 03:05:01 UTC |
| AI-011-G | A0 | `7e16b5f` | `.worktrees/ai-011-g` · jobs du catalogue, consommateur Tauri et suivi A0 · `target/priorites/ai-011-g/` | 2026-12-18 02:50:01 UTC | 12 000 | DONE · réservé à 02:44 UTC · recette SQLite et rejeu Windows CPU · réservation libérée, aucun créneau GPU · fin avant 03:05:01 UTC |
| AI-011-F | A0 | `bdb1c5f` | `.worktrees/ai-011-f` · répartiteur, recette Windows et suivi A0 · `target/priorites/ai-011-f/` | 2026-12-18 02:50:01 UTC | 12 000 | DONE · réservé à 02:36 UTC · validation CPU Windows et point de reprise à 02:40 UTC · réservation libérée, aucun créneau GPU · fin avant 03:05:01 UTC |
| AI-011-E | A0 | `37d70a4` | `.worktrees/ai-011-e` · ordonnanceur, transport, recette Windows et suivi A0 · `target/priorites/ai-011-e/` | 2026-12-18 02:50:01 UTC | 12 000 | DONE · réservé à 02:30 UTC · point de reprise et validation CPU Windows à 02:33 UTC · réservation libérée, aucun créneau GPU · fin avant 03:05:01 UTC |
| AI-011-D | A0 | `024e508` | `.worktrees/ai-011-d` · ordonnanceur et tests Tauri, politique et suivi A0 · `target/priorites/ai-011-d/` | 2026-12-18 02:50:01 UTC | 12 000 | DONE · réservé à 02:19 UTC · point de reprise à 02:25 UTC · validé à 02:26 UTC sur CPU Windows · réservation libérée, aucun jeton GPU · fin avant 03:05:01 UTC |
| AI-011-C | A0 | `42ac407` | `.worktrees/ai-011-c` · `src-tauri/{Cargo.toml,src/lib.rs,src/background_usage.rs}`, plan, registre et TODO | 2026-12-18 02:50:01 UTC | 10 000 | DONE · réservé à 02:14 UTC · point de reprise 02:15 UTC : collecteur écrit, tests Rust lancés · validé à 02:16 UTC sur CPU Windows · réservation libérée, aucun jeton GPU · fin avant 03:05:01 UTC |
| AI-011-B | A0 | `3057d55` | `.worktrees/ai-011-b` · `src-tauri/src/{lib.rs,background_policy.rs}`, plan, registre et TODO | 2026-12-18 02:50:01 UTC | 12 000 | DONE · réservé à 02:07 UTC · validé à 02:10 UTC sur CPU · réservation libérée, aucun jeton GPU · fin avant 03:05:01 UTC |
| AI-011-A | A0 | `32bb080` | `.worktrees/ai-011-a` · `src-tauri/src/{lib.rs,background_schedule.rs}`, suivi A0 et `target/priorites/ai-011-a/` | 2026-12-18 02:50:01 UTC | 8 000 | DONE · réservé à 02:01 UTC · calendrier hebdomadaire validé sur CPU, réservation libérée, aucun jeton GPU |
| FAC-001-B | A0 | `81416fd` | `.worktrees/fac-001-b` · `src-tauri/src/{gallery,main,worker,library}`, `src/` (visionneuse et raccordement), `src-tauri/tests/` (recette), suivi A0 et `target/priorites/fac-001-b/` | 2026-12-18 02:50 UTC | 18 000 | DONE · réservé à 01:44 UTC · validé à 01:57 UTC sur CPU · réservation libérée |
| FAC-001-A | A0 | `a098d8e` | `.worktrees/fac-001-a` · `worker/faces/`, `worker/core/__main__.py`, suivi A0 et `target/priorites/fac-001-a/` | 2026-12-18 02:50 UTC | 12 000 | DONE · réservé à 01:36 UTC · validé à 01:40 UTC sur CPU · réservation libérée |
| PLAN-FAC-ADR | A0 | `a58a641` | `.worktrees/plan-fac-adr` · ADR-0032 à 0034, AI-011, exigences UI et ressources, matrice, plan Visages, dépendances, priorités et plan V1 | 2026-12-18 01:25 UTC | 11000 | DONE · 04d2a47, f626267, 95ff196, b75564a · documentation, graphe et simulation Vagues validés, réservation libérée |
| PLAN-VISUEL | A0 | `a58a641` | `.worktrees/plan-visuel` · docs/adr, plan visuel, plan général, dépendances, priorités et matrice de traçabilité | 2026-12-18 01:25 UTC | 11000 | DONE · afd7ef2 · 15 jalons, 167 tâches et 2 147 liens contrôlés, deux recettes hors ligne validées, réservation libérée |
| PLAN-FAC-REVUE | A0 | `31b5cf7` | `.worktrees/plan-fac-revue` · plan, dépendances, priorités et ADR visages | 2026-12-18 01:10 UTC | 9000 | DONE · f6fa7c7 et a58a641 · mesure CPU synthétique, graphe et recette Vagues validés, réservation libérée |
| INT-014-ETAT | A0 | `e09ed38` | `src/components/FolderTree.tsx` et recette dossier | 2026-12-18 00:45 UTC | 3000 | DONE · cfc56e0 · case vérifiée après redémarrage |
| INT-014-SUIVI | A0 | `31840df` | `.worktrees/int-014-suivi` · indexeur, Tauri, dossiers et recettes | 2026-12-18 00:55 UTC | 12000 | DONE · e09ed38 · tests et WebView2, réservation libérée |
| INT-014-DOSSIERS | A0 | `955c9e6` | `.worktrees/int-014-dossiers` · sources, catalogue, import, Tauri et React | 2026-12-18 00:45 UTC | 13500 | DONE · 31840df · recette Windows validée, réservation libérée |
| INT-014-IMPORT | A0 | `286478a` | `src/main.tsx`, navigation et recette WebView2 | 2026-12-18 00:10 UTC | 5000 | DONE · 955c9e6 · navigation WebView2 validée, réservation libérée |
| LON choix du modèle | A0 | `80bcc12` | `.worktrees/lon-modele-sol/docs/action-plan/` | 2026-12-17 20:55 UTC | 3500 | DONE · 6878eec · recette hors ligne, réservation libérée |
| LON reprise par Git | A0 | `c40e007` | `.worktrees/lon-report-recovery/docs/action-plan/` | 2026-12-17 19:00 UTC | 5000 | DONE · 80bcc12 · recette et vague réelle vérifiées, réservation libérée |
| OBJ-003-C (vague 3) | sous-agent | `6d2b285` | `worker/objects/payload.py`, `worker/objects/test_payload.py` (`.worktrees/obj-003-c`), sans GPU, jeton GPU : aucun | 2026-12-17 18:25 UTC | 10 000 | DONE · réservé à 17:06 UTC, libéré après OBJ-003-C (1d3b96d) |
| SRC-002-D (vague 3) | sous-agent | `6d2b285` | `worker/semantic/vector_payload.py`, `worker/semantic/test_vector_payload.py` (`.worktrees/src-002-d`), CPU, sans GPU, jeton GPU : aucun | 2026-12-17 18:25 UTC | 10 000 | DONE · réservé à 17:06 UTC, libéré après SRC-002-D (0628ce2) |
| GEO-001-B (vague 3) | sous-agent | `6d2b285` | `crates/indexer/src/metadata.rs`, `crates/indexer/Cargo.toml`, `crates/indexer/tests/` GPS (`.worktrees/geo-001-b`), sans GPU, jeton GPU : aucun | 2026-12-17 18:25 UTC | 10 000 | DONE · réservé à 17:06 UTC, libéré après GEO-001-B (5c6b38e) |
| DIST-004-D (vague 3) | sous-agent | `6d2b285` | `worker/distribution/prepare-runtime.ps1` (`.worktrees/dist-004-d`), sans GPU, jeton GPU : aucun | 2026-12-17 18:25 UTC | 10 000 | DONE · réservé à 17:06 UTC, libéré après DIST-004-D (4f221f3) |
| OBJ-003-B (vague 2) | sous-agent | `095af11` | `crates/catalog/tests/object_regions.rs` (`.worktrees/obj-003-b`), sans GPU, jeton GPU : aucun | 2026-12-17 18:05 UTC | 8 000 | DONE · réservé à 17:00 UTC, libéré après OBJ-003-B (b626a2c) |
| SRC-002-C (vague 2) | sous-agent | `095af11` | `crates/catalog/tests/image_vectors.rs` (`.worktrees/src-002-b`), sans GPU, jeton GPU : aucun | 2026-12-17 18:05 UTC | 8 000 | DONE · réservé à 17:00 UTC, libéré après SRC-002-C (a381d0f) |
| OBJ-003 (vague 2) | sous-agent | `6a0f667` | `worker/objects/regions.py`, `worker/objects/test_regions.py` (`.worktrees/obj-003`), sans GPU, jeton GPU : aucun | 2026-12-17 18:05 UTC | 10 000 | DONE · réservé à 17:00 UTC, libéré après OBJ-003-A (d606d3c) |
| SRC-003 (vague 2) | sous-agent | `6a0f667` | `worker/semantic/encode_texts.py`, `worker/semantic/test_encode_texts.py` (`.worktrees/src-003`), CPU seulement, jeton GPU : aucun | 2026-12-17 18:05 UTC | 10 000 | DONE · réservé à 17:00 UTC, libéré après SRC-003-A (9642228) |
| IDX-015 (vague 2) | sous-agent | `6a0f667` | `crates/indexer/src/phash.rs`, `crates/indexer/tests/phash.rs` et raccord dans `crates/indexer/src/lib.rs` (`.worktrees/idx-015`), sans GPU | 2026-12-17 18:05 UTC | 10 000 | DONE · réservé à 17:00 UTC, libéré après IDX-015-A (261d4be) |
| SRC-002 (vague 2) | sous-agent | `66263ab` | `worker/semantic/encode_images.py`, `worker/semantic/test_encode_images.py` (`.worktrees/src-002`), CPU seulement, jeton GPU : aucun | 2026-12-17 18:05 UTC | 10 000 | DONE · réservé à 17:02 UTC, libéré après SRC-002-B (3a37784) |
| IDX-008 (vague 2) | sous-agent | `66263ab` | `crates/indexer/src/decode/raw.rs`, `crates/indexer/tests/raw.rs` et raccord dans `crates/indexer/src/decode.rs` (`.worktrees/idx-008`), sans GPU | 2026-12-17 18:05 UTC | 10 000 | DONE · réservé à 17:02 UTC, libéré après IDX-008-A (bcea375) |
| DIST-004 (vague 2) | sous-agent | `66263ab` | `worker/distribution/` (`.worktrees/dist-004`), sans GPU | 2026-12-17 18:05 UTC | 10 000 | DONE · réservé à 17:02 UTC, libéré après DIST-004-C (94f36e3) |
| GEO-001 (vague 2) | sous-agent | `66263ab` | `crates/geo/src/gps.rs`, `crates/geo/tests/gps.rs` et raccord dans `crates/geo/src/lib.rs` (`.worktrees/geo-001`), sans GPU | 2026-12-17 18:05 UTC | 8 000 | DONE · réservé à 17:02 UTC, libéré après GEO-001-A (1c4df86) |
| OBJ-002 (vague 2) | A0 | `66263ab` | `worker/objects/` (recette LPAC, copie temporaire), CPU, jeton GPU : aucun | 2026-12-17 18:05 UTC | 8 000 | DONE · réservé à 17:02 UTC, libéré après OBJ-002-C |
| OBJ-002 (vague 1) | sous-agent | `6cce47b` | `worker/objects/evaluation_native.py`, `worker/objects/detections.py`, `worker/objects/test_detections.py` (`.worktrees/obj-002`), sans GPU, jeton GPU : aucun | 2026-12-17 17:40 UTC | 10 000 | DONE · réservé à 16:50 UTC, libéré après OBJ-002-B (ebe9100) |
| OBJ-004 (vague 1) | sous-agent | `6cce47b` | `worker/objects/labels_fr.py`, `worker/objects/test_labels_fr.py` (`.worktrees/obj-004`), sans GPU, jeton GPU : aucun | 2026-12-17 17:40 UTC | 10 000 | DONE · réservé à 16:50 UTC, libéré après OBJ-004-A (077aed6) |
| SRC-002 (vague 1) | sous-agent | `6cce47b` | `worker/semantic/encode_images.py`, `worker/semantic/test_encode_images.py` (`.worktrees/src-002`), CPU seulement, jeton GPU : aucun | 2026-12-17 17:40 UTC | 10 000 | DONE · réservé à 16:50 UTC, libéré après SRC-002-A (85cb259) |
| IDX-013 (vague 1) | sous-agent | `6cce47b` | `crates/indexer/src/resume.rs`, `crates/indexer/tests/resume.rs` et raccord dans `crates/indexer/src/lib.rs` (`.worktrees/idx-013`), sans GPU | 2026-12-17 17:40 UTC | 10 000 | DONE · réservé à 16:50 UTC, libéré après IDX-013-B (5d1afb5) |
| LON suivi de vague | A0 | `aa92015` | `.worktrees/lon-wave-report/docs/action-plan/` et registre | 2026-12-17 16:55 UTC | 5000 | DONE · 6cce47b · recette hors ligne, réservation libérée |
| OBJ-001-M | A0 | ee2ccef | .worktrees/obj-001-m (test Rust Windows, worker/objects, registre et suivi), target/priorites/obj-001-m-ee2ccef, GPU DirectML | 2026-12-17 15:18 UTC | 8 000 | DONE · réservé à 15:08 UTC, libéré à 15:12 UTC après comparaison des trois aperçus |
| OBJ-001-L | A0 | 029faf9 | .worktrees/obj-001-l (worker/objects, registre et suivi), target/priorites/obj-001-l-029faf9, GPU DirectML | 2026-12-17 15:18 UTC | 8 000 | DONE · réservé à 15:00 UTC, libéré à 15:05 UTC après les deux mesures LPAC |
| OBJ-001-K | A0 | aebd9d2 | .worktrees/obj-001-k (test Rust Windows, worker/objects, registre et suivi), target/priorites/obj-001-k-aebd9d2, GPU DirectML | 2026-12-17 15:18 UTC | 8 000 | DONE · réservé à 14:53 UTC, libéré à 14:57 UTC après comparaison des deux aperçus |
| OBJ-001-J | A0 | 6c0356c | .worktrees/obj-001-j (worker/objects, registre et suivi), target/priorites/obj-001-j-6c0356c | 2026-12-17 15:18 UTC | 8 000 | DONE · réservé à 14:45 UTC, libéré à 14:51 UTC après les deux mesures LPAC |
| OBJ-001-I | A0 | 76453b9 | .worktrees/obj-001-i (test Windows, recette worker/objects, registre et suivi), copie temporaire pf-obj001-i-76453b9 | 2026-12-17 15:10 UTC | 8 000 | DONE · réservation de 14:37 UTC libérée à 14:42 UTC après relecture du catalogue |
| OBJ-001-H | A0 | cfbfe2f | .worktrees/obj-001-h (worker/core, worker/objects, tests Windows et Python, registre et suivi), copie temporaire pf-obj001-h-cfbfe2f | 2026-12-17 14:55 UTC | 8 000 | DONE · réservation de 14:31 UTC libérée à 14:35 UTC après contrôle LPAC |
| OBJ-001-G | A0 | 46febde | .worktrees/obj-001-g (worker/core, worker/objects, test Windows, registre et suivi), copie temporaire pf-obj001-g-46febde | 2026-12-17 14:50 UTC | 8 000 | DONE · réservation de 14:21 UTC libérée à 14:28 UTC après contrôle LPAC |
| OBJ-001-F | A0 | df7064c | .worktrees/obj-001-f (worker/objects, registre et suivi), copie temporaire pf-obj001-f-df7064c | 2026-12-17 14:35 UTC | 6 000 | DONE · réservation de 14:11 UTC libérée après contrôle des deux fournisseurs et des trois copies |
| OBJ-001-E | A0 | `699ead7` | `.worktrees/obj-001-e` (worker/objects, registre et suivi), copie temporaire pf-obj001-e-699ead7 | 2026-12-17 14:25 UTC | 6 000 | DONE · réservation de 14:00 UTC libérée après validation CPU, DirectML et transport |
| OBJ-001-D | A0 | `d9b41f3` | `.worktrees/obj-001-d` (worker/objects, test Windows du transport, registre et suivi), copie temporaire dédiée | 2026-12-17 14:25 UTC | 12 000 | DONE · réservation de 13:50 UTC libérée après validation du lot RT-DETR sous LPAC |
| OBJ-001-C | A0 | `5afe046` | `.worktrees/obj-001-c/worker/objects`, suivi A0 et copie temporaire pf-obj001-c-5afe046 | 2026-12-17 14:15 UTC | 8 000 | DONE · réservation de 13:43 UTC libérée après validation des huit vues sous LPAC DirectML |
| OBJ-001-B | A0 | `9fb68c3` | `.worktrees/obj-001-b/worker/objects`, suivi A0 et copie temporaire pf-obj001-b-9fb68c3 | 2026-12-17 14:00 UTC | 12 000 | DONE · qualification CPU LPAC en série, réservation de 13:34 UTC libérée après validation |
| PLAN-INT-015 | A0 | `fcccc73` | `.worktrees/plan-int-015/docs/action-plan/` et suivi A0 | 2026-12-17 12:30 UTC | 4500 | DONE · 9fb68c3 · simulation et recette hors ligne, réservation libérée |
| PLAN-IDX | A0 | `0a50050` | `.worktrees/plan-idx/docs/action-plan/` et suivi A0 | 2026-12-17 11:10 UTC | 6 000 | DONE · fcccc73 · statut et recette hors ligne, réservation libérée |
| IDX-007 et IDX-009 galerie | A0 | `59bf94b` | `.worktrees/idx-007-009` indexer, src-tauri, src, tests et suivi A0 | 2026-12-17 10:15 UTC | 32 000 | DONE · bbc52f0, b063a00, 0a50050 · 394 miniatures sur 394, réservation libérée |
| IDX-005 | A2 | cd170e9 | idx-005, metadata.rs et test, A0 manifeste/module | 22:21 UTC | 6 000 | BLOCKED · libérée, normalisation intégrée en 8986aef, extraction LPAC à qualifier |
| IDX-005 raccordement | A2 | a3e8ad5 | idx-005, transport ExifTool Tauri, recette Windows, module extraction et manifeste/verrou | 22:56 UTC | 10 000 | DONE · libérée, 040ab76 intégré en e016c7d |
| IDX-011 | A2 | e016c7d | idx-011, crates/indexer et méthodes de réconciliation dédiées dans crates/catalog, manifestes des crates concernés, tests | 23:06 UTC | 10 000 | DONE · c32f9ad, libérée |
| INT-014 galerie | A8 | c32f9ad | int-014-ui, src/ et tests frontend | 23:16 UTC | 10 000 | DONE · libérée, f8b762c |
| INT-014 recette WebView2 | A8 | f8b762c | int-014-webview, src-tauri/tests/support/gallery_webview.rs et JS de recette | 23:25 UTC | 10 000 | DONE · libérée, voir la reprise du 16 décembre à 23 h 30 UTC |
| INT-014 recherche | A1 | c32f9ad | int-014-search, crates/catalog, migrations et tests associés | 23:16 UTC | 10 000 | DONE · libérée, 3a0dbcb |
| INT-014 mesure précoce | A10 | 3a0dbcb | int-014-benchmark, qa/ et src-tauri/examples/ ; branche moteur à reprendre localement | 23:24 UTC | 10 000 | DONE · libérée, voir la reprise du 16 décembre à 23 h 30 UTC |
| INT-014 raccordement | A0 | e016c7d / c32f9ad | int-014-files puis raccordement Tauri, manifestes, contrats et recette | 23:43 UTC | 25 000 | DONE · libérée, voir la reprise du 16 décembre à 23 h 30 UTC |
| IDX-006 | A2 | cd170e9 | idx-006, decode.rs et test, A0 manifeste/module | 22:21 UTC | 6 000 | DONE · libérée, 514bfcc intégré en e9151d8 |
| AI-004 | A3 | cd170e9 | ai-004, worker.rs, worker/, tests transport et qualification, lib.rs délégué par A0 | 22:25 UTC | 10 000 | DONE · libérée, eee90eb intégré en cb25fcb |
| AI-008 | A3 | cb25fcb | ai-008, worker/core et API Rust des lots, qualification Windows | 22:35 UTC | 10 000 | DONE · libérée, 446cdd6 |
| AI-009 | A3 | 446cdd6 | ai-009, scheduler.rs, tests et sonde LPAC | 22:43 UTC | 6 000 | DONE · libérée, af2c0a3 |
| SRC-001 | A4 | af2c0a3 | src-001, worker/semantic et rapport ; GPU après OBJ-001 | 22:53 UTC | 10 000 | REVIEW · libérée, 9fcf7de intégré en 12c0e80 |
| Revue préalable INT-014 | A1 | 12c0e80 | lecture seule des API catalogue et source-access depuis src-001, plan du répertoire principal | 22:55 UTC | 5 000 | Libérée · VFS Win32 standard non qualifié pour les auxiliaires |
| Préparation stockage INT-014 | A1 | e016c7d | int-014-storage, crate indépendante crates/catalog-storage (VFS WAL, tests, manifestes privés) ; A0 prépare les handles protégés | 23:08 UTC | 10 000 | DONE · libérée, 2ed562b |
| INT-014 moteur | A3 | 2ed562b | int-014-engine, src-tauri/src/library.rs, lib.rs, Cargo.toml et Cargo.lock, test moteur dédié | 23:18 UTC | 10 000 | DONE · libérée, 3dd673e |
| AI-010 | A3 | 446cdd6 | ai-010, recovery.rs, batches.py et tests | 22:43 UTC | 6 000 | DONE · libérée, d7db520 intégré en a3e8ad5 ; ordonnanceur commun dans 4a86ffe |
| OBJ-008 | A6 | a3e8ad5 | obj-008, worker/captions et rapport ; GPU après SRC-001 | 22:54 UTC | 10 000 | REVIEW · première évaluation livrée, 92505f3, candidat écarté |
| OBJ-008 candidat multilingue | A6 | 92505f3 | obj-008, worker/captions et rapport Qwen2-VL ; GPU exclusif | 23:02 UTC | 10 000 | BLOCKED · libérée, d02ac9f, qualité et débit insuffisants |
| OBJ-001 | A6 | 446cdd6 | obj-001, worker/objects, recette RT-DETR et rapport, créneau GPU exclusif | 22:47 UTC | 10 000 | REVIEW · libérée, 71ac004 intégré en 3925085 ; adoption Windows ouverte |
| Préparation OBJ-001 / SRC-001 / OBJ-008 | A0 | cb25fcb | qualification-modeles, recette Windows LPAC de mesure dans src-tauri/src/worker/windows.rs et tests, copies d’évaluation temporaires | 22:39 UTC | 10 000 | Libérée · refus Winsock sous LPAC, environnement indépendant WSL2 sans réseau préparé ; GPU attribué successivement |
| SEC-006 | A0 (A12) | `86faeb1` | `.worktrees/sec-006/src-tauri/`, worker, ADR, suivi | 2026-12-16 22:25 UTC | 20 000 | DONE · `cd170e9`, lancement LPAC et refus sur source synthétique validés, réservation libérée |
| LON-003 | A0 | `1f549e0` | `.worktrees/lon-003/docs/action-plan/` et suivi A0 | 2026-12-17 07:40 UTC | 10 000 | DONE · 07e2f3d · simulations et recette hors ligne, réservation libérée |
| LON-002 | A0 | `175e610` | `.worktrees/lon-002/docs/action-plan/` et suivi A0 | 2026-12-17 07:25 UTC | 8 000 | DONE · 1f549e0 · pause des audits de licences, réservation libérée |
| LON-001 | A0 | `622cc27` | `.worktrees/lon-001/docs/action-plan/` scripts, TODO et README | 2026-12-17 01:05 UTC | 20 000 | DONE · 11653da · deux contextes Edgee sur dépôt synthétique, réservation libérée |
| ARCH-001 | A0 | `d46669f` | `src-tauri/`, `.gitignore`, plan et registre | 2026-12-13 16:46 | 6 000 | DONE · libérée |
| ARCH-002 | A0 | `6cb9e72` | `src/`, manifestes npm et frontend, `src-tauri/`, `.gitignore`, plan et registre | 2026-12-13 16:55 | 6 000 | DONE · libérée |
| ARCH-003 | A0 | `fb315d8` | `worker/`, plan et registre | 2026-12-13 17:06 | 6 000 | DONE · libérée |
| ARCH-004 | A0 | `6e8ce29` | `docs/architecture/`, `docs/README.md`, plan et registre | 2026-12-13 17:14 | 6 000 | DONE · libérée |
| SEC-001 | A0 (rôle A12) | `1364e50` | `filesystem-access-contract.md`, plan et registre | 2026-12-13 17:16 | 6 000 | DONE · libérée |
| ARCH-005 | A0 | `670a403` | `contracts/`, plan et registre | 2026-12-13 17:24 | 6 000 | DONE · libérée |
| SEC-002 | A0 (rôle A12) | `7172c8a` | `crates/source-access/`, plan et registre | 2026-12-13 17:30 | 6 000 | DONE · libérée |
| ARCH-010 | A0 | `7574d00` | `docs/architecture/local-storage.md`, `docs/README.md`, plan et registre | 2026-12-13 17:33 | 6 000 | DONE · libérée |
| SEC-003 | A0 (rôle A12) | `57772ae` | `crates/source-access/`, plan et registre | 2026-12-13 17:35 | 6 000 | DONE · libérée |
| SEC-004 | A0 (rôle A12) | `3e181ba` | `crates/source-access/`, plan et registre | 2026-12-13 17:45 | 6 000 | DONE · libérée |
| ARCH-009 | A0 | `c76bbd6` | `contracts/`, `src-tauri/`, contrat d’erreurs, plan et registre | 2026-12-13 17:49 | 6 000 | DONE · libérée |
| ARCH-007 | A0 | `a1b9821` | `contracts/`, `worker/core/`, `worker/README.md`, `src-tauri/tests/`, contrat Rust/Python, plan et registre | 2026-12-13 18:10 | 6 000 | DONE · libérée |
| SEC-005 | A0 (rôle A12) | `5e09b23` | `crates/source-access/`, plan et registre | 2026-12-13 18:34 | 10 000 | DONE · libérée |
| CAT-001 | A0 (rôle A1) | `eebcf18` | `crates/catalog/`, plan et registre | 2026-12-13 18:57 | 6 000 | DONE · libérée |
| CAT-002 | A0 (rôle A1) | `c403cac` | `crates/catalog/`, `crates/source-access/src/root_registry.rs`, plan et registre | 2026-12-13 19:04 | 6 000 | DONE · libérée |
| CAT-003 | A0 (rôle A1) | `cb9c124` | `crates/catalog/`, plan et registre | 2026-12-13 19:20 | 6 000 | DONE · libérée |
| SEC-006 | A0 (A12) | `ec811c9` | worktree sec-006, sonde LPAC, ADR et registre | 2026-12-16 21:28 UTC | 10 000 | BLOCKED · réservation libérée, création LPAC réussie, Python quitte avec 0xC0000135 puis 0xC0000022 sur copie isolée |
| SEC-006 | A0 (A12) | `ce5d728` | `crates/source-access/`, `docs/adr/`, plan et registre | 2026-12-13 19:44:59 | 6 000 | BLOCKED · libérée |
| CAT-004 | A0 (A1) | `dbb0d40` | `crates/catalog/`, plan et registre | 2026-12-13 19:51:09 | 10 000 | DONE · libérée |
| CAT-005 | A0 (A1) | `ac4bd91` | `crates/catalog/`, plan et registre | 2026-12-13 20:03:32 | 6 000 | DONE · libérée |
| ARCH-006 | A0 | `f6155fe` | `contracts/v1/frontend*`, exemples frontend, `src/frontend-contract.ts`, `src-tauri/src/frontend_contract.rs`, `src-tauri/src/lib.rs`, tests et contrat frontend | 2026-12-13 20:08:46 | 6 000 | DONE · libérée |
| ARCH-008 | A0 | `f6155fe` | `contracts/v1/indexing*`, exemples indexing, `src/indexing-progress.ts`, tests Rust progression autonomes et contrat progression | 2026-12-13 20:08:46 | 6 000 | DONE · libérée |
| CAT-006 | A0 | `f6155fe` | `crates/catalog/`, exigence recherche textuelle | 2026-12-13 20:08:46 | 6 000 | DONE · libérée |
| ARCH-012 | A0 | `f6155fe` | `.github/workflows/ci.yml`, plan et registre | 2026-12-13 20:08:46 | 6 000 | DONE · libérée |
| ARCH-011 | A0 | `f0c5a66` | contrats, jeux de données fictifs et tests associés | 2026-12-13 20:43:34 | 10 000 | DONE · libérée |
| CAT-007 | A0 | `f0c5a66` | crates/catalog et contrat de versionnement | 2026-12-13 20:39:34 | 6 000 | DONE · libérée |
| AI-001 | A0 | `f0c5a66` | worker, verrou et documentation IA | 2026-12-13 20:39:34 | 6 000 | DONE · libérée |
| CAT-008 | A0 | `2c58bfa` | crates/catalog et contrats de traitements | 2026-12-13 20:45:24 | 6 000 | DONE · libérée |
| QA-001 | A0 | `2c58bfa` | qa, corpus et tests de référence | 2026-12-13 20:45:24 | 6 000 | DONE · libérée |
| AI-002 | A0 | `2c58bfa` | worker/core, tests du diagnostic et documentation worker | 2026-12-13 20:49:24 | 10 000 | DONE · libérée |
| UI-001 | A0 (A8) | `2c58bfa` | `src/components/`, `src/main.tsx` | 2026-12-13 20:54:22 | 6 000 | DONE · libérée |
| IDX-001 | A0 | `01d2c80` | crates/indexer, crates/source-access et dépôt de sources du catalogue | 2026-12-13 20:57:38 | 6 000 | DONE · libérée |
| UI-002 | A0 | `01d2c80` | src/index.css, src/components, src/main.tsx et index.html | 2026-12-13 20:57:39 | 6 000 | DONE · libérée |
| AI-003 | A0 | `01d2c80` | worker/core, worker/tests et README worker | 2026-12-13 20:57:39 | 6 000 | DONE · libérée |
| IDX-003 | A0 | `34ae4ba` | crates/indexer et parcours source-access | 2026-12-13 21:04:47 | 6 000 | DONE · libérée |
| UI-003 | A0 | `34ae4ba` | src/main.tsx, navigation, composants et styles associés | 2026-12-13 21:04:47 | 6 000 | DONE · libérée |
| SRC-007 | A0 | `34ae4ba` | crates/search et contrat de dates | 2026-12-13 21:04:47 | 6 000 | DONE · libérée |
| ANN-001 | A0 (A9) | `34ae4ba` | `crates/catalog` | 2026-12-13 21:07:28 | 6 000 | DONE · libérée |
| IDX-004 | A0 | `504456d` | crates/indexer et classification source-access | 2026-12-13 21:20:08 | 6 000 | DONE · libérée |
| UI-004 | A0 | `504456d` | src, composants de galerie et tests dédiés | 2026-12-13 21:24:08 | 10 000 | DONE · libérée |
| AI-005 | A0 | `504456d` | src-tauri, modèles et cache applicatif | 2026-12-13 21:20:08 | 6 000 | DONE · libérée |
| ANN-002 | A0 | `504456d` | crates/catalog et API des annotations | 2026-12-13 21:20:08 | 6 000 | DONE · libérée |
| SRC-008 | A0 | `86383e5` | crates/search et contrat de reconnaissance des personnes | 2026-12-13 21:37:42 | 6 000 | DONE · libérée |
| UI-005 | A0 | `86383e5` | src, visionneuse et tests dédiés | 2026-12-13 21:37:42 | 6 000 | DONE · libérée |
| AI-007 | A0 | `86383e5` | worker/core, worker/tests et README worker | 2026-12-13 21:37:42 | 6 000 | DONE · libérée |
| ANN-003 | A0 | `86383e5` | crates/catalog et API des préférences | 2026-12-13 21:37:42 | 6 000 | DONE · libérée |
| AI-006 | A3 | `ad87714` | `crates/models/`, registre des modèles, tests et exigence IA | 2026-12-13 21:50:30 | 6 000 | TODO · libérée à échéance |
| SRC-009 | A4 | `ad87714` | `crates/search/`, exigence recherche géographique | 2026-12-13 21:50:30 | 6 000 | DONE · libérée |
| ANN-004 | A9 | `ad87714` | `crates/catalog/`, exigence albums | 2026-12-13 21:50:30 | 6 000 | DONE · libérée |
| UI-006 | A0 (A8) | `ad87714` | `src/`, tests UI et exigence visionneuse | 2026-12-13 21:50:30 | 6 000 | DONE · libérée |
| CAT-010 | A0 (A1) | ba3f127 | crates/catalog/, registre et plan | 2026-12-14 06:49:00 | 6 000 | BLOCKED · contrôle du lecteur livré, réservation libérée |
| CAT-009 | A0 (A1) | 7e67cac | crates/catalog/, registre et plan | 2026-12-14 06:37:00 | 6 000 | DONE · libérée |
| UI-010 | A0 (A8) | `e1d8060` | `src/`, `src-tauri/`, preuves du volet Sources et formats | 2026-12-13 23:53:00 | 10 000 | TODO · volet de session livré, réservation libérée |
| UI-010 | A0 (A8) | `5af7b18` | `src/`, `src-tauri/`, recette native du sélecteur | 2026-12-14 07:00 | 6 000 | BLOCKED · préférences en mémoire conservées localement, réservation libérée |
| ANN-005 | A9 | `5af7b18` | `crates/catalog/` | 2026-12-14 07:03 | 10 000 | REVIEW · contrôles locaux, commit en attente, réservation libérée |
| AI-006 | A3 | `5af7b18` | `crates/models/`, REQ-AI-003 | 2026-12-14 07:01 | 6 000 | REVIEW · contrôles locaux, commit en attente, réservation libérée |
| GEO-002 | A7 | `5af7b18` | `crates/geo/`, REQ-GEO-002 | 2026-12-14 07:04 | 6 000 | REVIEW · contrôles locaux, commit en attente, réservation libérée |
| ANN-005 | A0 (A9) | `5af7b18` | `.worktrees/ann-005/crates/catalog/` | 2026-12-14 23:24:30 | 5 000 | DONE · libérée · `6d9cdb7` |
| AI-006 | A0 (A3) | `5af7b18` | `.worktrees/ai-006/crates/models/`, REQ-AI-003 | 2026-12-14 23:26:00 | 5 000 | DONE · libérée · `5cf953d` |
| GEO-002 | A0 (A7) | `5af7b18` | `.worktrees/geo-002/crates/geo/`, REQ-GEO-002, matrice Rust CI | 2026-12-14 23:26:00 | 5 000 | DONE · libérée · `d4814b3` et `030f81a` |
| IDX-010 | A0 (A2) | `030f81a` | `crates/indexer/`, `crates/source-access/src/original.rs`, `crates/catalog/src/repository.rs` et tests associés | 2026-12-14 23:36:00 | 10 000 | DONE · libérée · `9f147b3` |
| SEC-010 | A0 (A12) | `9f147b3` | `crates/catalog/`, REQ-CAT-002 | 2026-12-14 23:39:00 | 10 000 | DONE · libérée · `47e54e9` |
| UI-007 | A0 (A8) | `47e54e9` | `src/`, tests frontend et matrice CI des tests TypeScript | 2026-12-14 23:38:00 | 6 000 | DONE · libérée · `099ffcb` |
| SEC-009 | A0 (A12) | `91f0e14` | Revue de `src-tauri/`, `src/`, `crates/indexer/` et `crates/catalog/`, suivi A0 | 2026-12-14 23:42:00 | 5 000 | DONE · libérée · audit de la surface existante |
| DIST-001 | A0 (A11) | `91f0e14` | `crates/catalog/`, REQ-ADM-001 et preuve de sauvegarde | 2026-12-14 23:44:30 | 6 000 | REVIEW · socle `febe3e4` testé, réservation libérée |
| UI-009 | A0 (A8) | `91f0e14` | `src/`, tests frontend, matrice CI TypeScript et écoute des événements dans `src-tauri/tauri.conf.json` | 2026-12-14 23:47:30 | 6 000 | DONE · libérée · `6fe6cc3` |
| UI-008 | A0 (A8) | `6fe6cc3` | `src/` et tests frontend | 2026-12-14 23:53:30 | 6 000 | DONE · libérée · `8d74215` |
| SRC-006 | A0 (A4, coordination A1) | `8d74215` | `crates/catalog/`, REQ-SRC-003 | 2026-12-14 23:57:00 | 6 000 | DONE · libérée · `8b163f0` |
| GEO-003 | A0 (A7) | `eb41074` | `crates/geo/`, REQ-GEO-002 | 2026-12-15 00:03:00 | 6 000 | DONE · libérée · `da6ea76` |
| GEO-004 | A0 (A7) | `da6ea76` | `crates/geo/`, REQ-GEO-002 | 2026-12-15 00:06:30 | 6 000 | DONE · libérée · `bdcd0b1` |
| ANN-006 | A0 (A9, coordination A1 et A8) | `bdcd0b1` | `crates/catalog/`, visionneuse et tests associés, REQ-ANN-001 | 2026-12-15 00:10:30 | 6 000 | DONE · libérée · `59fd96a` |
| ANN-007 | A0 (A9, coordination A1 et A4) | `59fd96a` | `crates/catalog/`, suivi A0 et correction d’indexation des exclusions personnelles de SRC-006 | 2026-12-15 00:17:45 | 10 000 | DONE · libérée · `0a44d04` |
| SEC-007 | A0 (A12) | `0a44d04` | Revue des écritures d’annotation et des preuves sur source synthétique | 2026-12-15 00:16:00 | 5 000 | DONE · libérée · audit de `0a44d04` |
| ANN-008 | A0 (A9, coordination A1 et A12) | `0a44d04` | `crates/catalog/`, REQ-ANN-006 | 2026-12-15 00:18:00 | 6 000 | DONE · libérée · `6810f3d` |
| SEC-008 | A0 (A12) | `6810f3d` | Revue des destinations et contrôles Windows sur fichiers synthétiques | 2026-12-15 00:19:00 | 5 000 | DONE · libérée · audit de `6810f3d` |
| DIST-003 | A0 (A11) | `6810f3d` | `crates/admin/`, tests et exigences de diagnostic | 2026-12-15 00:25:00 | 10 000 | REVIEW · socle `202712e` testé, réservation libérée |
| IDX-002 | A0 (A2 et A12) | `6810f3d` | `crates/source-access/`, REQ-IDX-007 | 2026-12-15 00:25:00 | 6 000 | REVIEW · inspection `6b99b27` testée, réservation libérée |
| QA-001 | A0 (A10) | `0d4ac51` | `qa/reference_corpus.py`, `qa/test_reference_corpus.py` | 2026-12-15 00:33:30 | 6 000 | DONE · libérée · horodatage ZIP déterministe dans `c037318` |
| DIST-001 | A0 (A11, coordination A12) | `febe3e4` | `.worktrees/dist-001/crates/catalog/`, `.worktrees/dist-001/crates/source-access/`, suivi A0 | 2026-12-15 06:45:00 | 6 000 | REVIEW · repérage des primitives d’accès terminé, réservation libérée |
| DIST-001 | A0 (A11, coordination A12) | `febe3e4` | `.worktrees/dist-001/crates/catalog/`, `.worktrees/dist-001/crates/source-access/`, suivi A0 | 2026-12-15 07:03:00 | 6 000 | REVIEW · découverte d’archives vérifiée dans `cf27866`, réservation libérée |
| CAT-010 | A0 (A1, coordination A12) | `cf6721f` | `.worktrees/cat-010/crates/catalog/src/derived/rebuild.rs`, `.worktrees/cat-010/crates/source-access/src/application_file.rs`, suivi A0 | 2026-12-15 07:03:00 | 5 000 | BLOCKED · correctif vérifié dans `7ec0dac`, producteurs et recette applicative attendus, réservation libérée |
| UI-010 | A0 (A8) | `7512656` | `.worktrees/ui-010/src-tauri/target/`, profil et source synthétiques de recette, suivi A0 | 2026-12-15 07:09:00 | 5 000 | BLOCKED · configuration de recette préparée, reprise interrompue, réservation libérée |
| UI-010 | A0 (A8) | `7512656` | `.worktrees/ui-010/src-tauri/target/`, profil et source synthétiques de recette, suivi A0 | 2026-12-15 13:55:00 | 5 000 | BLOCKED · sélecteur WebView2 et relance vérifiés, intégration des réglages ouverte, réservation libérée |

Les lignes de réservation conservent l’historique des reprises. Le statut courant est celui du [plan](implementation-plan.md). Un lot en `REVIEW` avec un commit en attente doit être repris dans son worktree avant la revue d’intégration. Les preuves et états du plan partagé sont tenus par A0.

| Rôle | Mission | Périmètre de référence |
|---|---|---|
| A0 | Fondations et contrats | `racine, contracts/ et CI` |
| A12 | Protection des originaux | `crates/source-access/` |
| A1 | Catalogue | `crates/catalog/` |
| A2 | Indexation | `crates/indexer/` |
| A3 | Infrastructure IA | `worker/core/` |
| A8 | Interface | `src/` |
| A4 | Recherche | `crates/search/ et worker/semantic/` |
| A5 | Visages | `crates/faces/ et worker/faces/` |
| A6 | Objets et scènes | `crates/objects/ et worker/objects/` |
| A7 | Géographie | `crates/geo/` |
| A9 | Annotations | `crates/annotations/` |
| A0 | Intégration | `src-tauri/ et raccordements dans src/` |
| A10 | Validation | `qa/` |
| A11 | Sauvegarde et distribution | `crates/admin/ et packaging/` |

A0 réserve aussi les fichiers partagés tels que manifestes, verrous, contrats, migrations communes et fichiers de navigation. Un seul auteur par fichier. Si deux tâches touchent la même zone, les séquencer ou fournir une interface fictive. A1 reste responsable des migrations. A7 reprend la géographie en V2 uniquement sur demande.

## Réservation INT-014-GRILLE du 17 décembre 2026

Base `07e2f3d`, début 07:31 UTC. A0 réserve sur `main` l’IPC Tauri, le raccordement des lots, la sonde d’intégrité et le suivi. Budget global de 180 minutes depuis 07:30:57 UTC, dont 15 minutes de réserve à partir de 10:15:57 UTC.

| Intervenant | Worktree | Chemins | Échéance UTC | Budget tokens |
|---|---|---|---|---:|
| Moteur | `visible-grid-engine` | Catalogue, indexeur, Library Rust et tests associés | 08:15 | 20 000 |
| Grille | `visible-grid-ui` | Galerie React, test des chargements et CI, reprise CSS à 07:43 | 08:15, puis 08:10 pour la reprise CSS | 16 000 |
| Recette | `visible-grid-qa` | Scripts WebView2 et JPEG synthétique | 08:15 | 20 000 |

Réservations libérées le 17 décembre à 07:52 UTC après restitution des trois lots et validation native par A0. [Geste et résultats](todo-priorites.md#reprise-après-int-014-grille)

## Limites d’exécution

- Avant chaque lancement, fournir une heure de fin absolue UTC et un nombre maximal de tokens. Par défaut pour une tâche M, demander 6 000 tokens et 6 minutes. Pour une tâche L, 10 000 tokens et 10 minutes. Pour une revue, 5 000 tokens et 4 minutes.
- Fixer les plafonds via l’outil quand il le permet. Sans compteur ou limite native de tokens, ces budgets sont indicatifs. Réduire les lectures au périmètre utile et restituer tôt. A0 vérifie les échéances au plus toutes les 60 secondes et interrompt les agents encore actifs à la limite.
- Pas de sous-délégation, de relance automatique ou de passage spontané à une autre tâche. Après deux tentatives infructueuses sur un obstacle, rendre un bilan BLOCKED. Une expiration ne vaut jamais validation.
- Une revue de cohérence ne modifie aucun fichier. Les corrections reviennent au propriétaire de la tâche.

## Modèle de mission

> Tu prends uniquement {ID} en tant que {rôle}. Pars de {commit} dans {worktree}. Tes fichiers sont {chemins}. Consulte AGENTS.md, le résultat attendu, les critères et les ADR liés. Les originaux sont intouchables. Utilise des données fictives ou copies dédiées. Respecte {budget} tokens maximum et termine avant {heure UTC}. Deux essais par obstacle, aucune délégation. Retourne le statut, les changements, les vérifications disponibles, les risques et les blocages. Ne coche pas le plan partagé.

## Revue et intégration

1. L’agent soumet son travail avec l’ID dans les commits et transmet les preuves. A0 passe la tâche à REVIEW ou inscrit BLOCKED avec le motif et la condition de reprise.
2. A0 contrôle le résultat attendu, les critères pertinents, les effets sur les sources, les liens et les contrats. Une tâche expérimentale doit aussi consigner la conclusion dans l’ADR concerné. Si la solution est écartée, documenter son remplacement avant de débloquer les consommateurs.
3. Intégrer dans l’ordre des dépendances. A0 seul inscrit DONE, coche la case et renseigne le commit ou rapport dans le plan. Reporter les critères satisfaits dans les fiches et actualiser les compteurs. Une tâche rouverte est décochée, ses dépendants sont réexaminés.
4. Libérer la réservation et signaler les tâches désormais disponibles. Pour toute modification des prérequis, mettre à jour le graphe, les niveaux et la matrice. Une livraison est bloquée si la sécurité des originaux ou une exigence impérative reste sans preuve.

### Reprise A0 à 23 h 30 UTC le 16 décembre

Trois réservations interrompues reprises pour INT-014 en cours. A3 dans int-014-app (integration/int-014-app, 2ed562b puis 0c40208), raccordement src-tauri/src/{gallery,frontend_contract,main,source_selection}.rs et tests de commandes. A8 dans int-014-webview (task/int-014-webview à f8b762c), recette native dédiée dans src-tauri/tests. A10 dans int-014-benchmark (task/int-014-benchmark à 35f43bb), qa et src-tauri/examples pour la mesure précoce. Chacun a 10 minutes et 10 000 tokens, fin 23 h 41 UTC. A0 réserve src-tauri/tests/qualify-exiftool.ps1 dans int-014-app et le suivi partagé jusqu’à 00 h 14 min 35 s UTC.

- 23 h 35 UTC · A0 réserve src-tauri/src/library.rs et library_tests.rs dans int-014-app (79006a8), protection du dossier Windows qui reçoit les profils LPAC au chargement du catalogue et à l'import. Fin 23 h 41 UTC, 6 000 tokens.

- 23 h 38 UTC · Mission IPC A3 et sous-jalon moteur A0 libérés. OBJ-001 en REVIEW, A6 reprend task/obj-001 dans .worktrees/obj-001 à 71ac004 (propre), en exclusivité GPU jusqu’à 23 h 49 UTC, 10 000 tokens. Réservation worker/objects seulement. Cas difficiles synthétiques, évaluation hors ligne et rapport, adoption Windows encore ouverte.

- 23 h 40 UTC · A0 réserve la mesure anticipée INT-014/QA-003 sur 1 000 copies synthétiques. Exécution dans un nouveau profil de qualification temporaire, depuis le futur commit du benchmark sur main, budget 20 minutes, fin 00 h 04 UTC. A8 et A10 disposent ensuite de la revue de quatre minutes prévue au TODO, jusqu’à 23 h 45 UTC, pour terminer les essais lancés, vérifier les résultats et committer.

- 23 h 43 UTC · A6 OBJ-001 et A10 mesure précoce libérés. A6 OBJ-008 reprend task/obj-008, worktree obj-008 à 53e52ec propre. Nouveau candidat BLIP et traduction locale, worker/captions uniquement, GPU exclusif, fin 23 h 54 UTC, 10 000 tokens. A10 reprend la revue des tentatives de mutation sur le parcours INT-014, int-014-app à la tête locale de main, src-tauri/tests/ et qa/ dédiés à la qualification, 10 000 tokens, fin 23 h 54 UTC.

- 23 h 46 UTC · INT-014 WebView2 A8 libérée (sélecteur ambigu). A0 reprend task/int-014-webview à f8b762c et ses deux scripts, validation du bouton natif du sélecteur. Fin 23 h 56 UTC, 10 000 tokens. A4 reprend SRC-001 en revue dans src-001 à 9fcf7de (propre), worker/semantic et rapport seulement, qualification Windows du candidat sur CPU, GPU déjà réservé. Fin 23 h 56 UTC, 10 000 tokens.

- 23 h 49 UTC · A0 réserve crates/catalog/src/lib.rs dans int-014-webview (2b1d570) pour corriger le seul écart rustfmt du raccordement catalogue. Revue quatre minutes, 5 000 tokens.

- 23 h 51 UTC · Réservations A6 OBJ-008 et A10 sonde INT-014 libérées après intégration. CPU SRC-001 et WebView2 poursuivent leur qualification.

- 23 h 52 UTC · A0 réserve crates/indexer/Cargo.lock sur int-014-webview après refus de cargo test --locked sur main. Base 9a7a383, fin 23 h 56 UTC, 5 000 tokens.

- 23 h 53 UTC · A6 reprend OBJ-001 natif sur task/obj-001 cc2506a, worker/objects seulement. Qualification de RT-DETR en environnement Windows LPAC, CPU ou GPU exclusif A6. Fichiers temporaires de qualification distincts de SRC-001. Fin 00 h 03 UTC, 10 000 tokens. A0 poursuit la recette WebView avec lecture du premier lot en cours d’import dans son worktree, fin 00 h 00 UTC.

- 23 h 56 UTC · A4 arrêté à la limite du développement SRC-001. Revue de la qualification isolée siglip-cpu en cours de restitution, fin 00 h 00 UTC, 5 000 tokens. Worktree src-001 propre au relevé, modèle encore en revue.

- 23 h 58 UTC · A10 QA-003, consultation après import INT-014, benchmark à chaud et au démarrage d’un nouveau processus. Reprise dans int-014-app à e36d104 propre, lequel contient le moteur et le benchmark intégrés ; qa/import_benchmark.py, src-tauri/examples/import_benchmark.rs et tests/rapport QA dédiés. Budget M 6 000 tokens, fin 00 h 04 UTC. Mesure sur catalogue synthétique uniquement.

- 23 h 59 UTC · A0 réserve qa/import-metadata-1000-ssd.json dans int-014-webview, base 824c310, pour conserver la mesure réelle QA-003, clôture 00 h 03 UTC.

- 00 h 00 UTC · Revue A4 SRC-001 libérée. INT-014 validée sur les commits de main et sous-jeux synthétiques. A0 réserve la mise à jour des références, cases et compteurs dans les documents de suivi.

- 00 h 02 UTC · A6 natif et A10 recherche libérés. A0 réserve qa/import-metadata-1000-ssd.json dans le worktree WebView pour mesurer également la recherche sur les trois profils de 1 000 fichiers déjà créés, fin avant 00 h 06 UTC. Aucune autre attribution.

- Clôture A0. Toutes les réservations de la session du 16–17 décembre sont libérées. INT-014 est DONE, INT-015 attend ses prérequis. Les preuves et limites sont dans la [passation](passation.md).

- 16 h 20 UTC · Vague 1, base d9cc143. Voie 1 : OBJ-002 dans `.worktrees/obj-002`, chemins `worker/objects/` (hors fichiers de qualification existants), jeton GPU : OBJ-002 seul, fin 16 h 38 UTC. Voie 3 : IDX-013 dans `.worktrees/idx-013`, chemins `crates/indexer/`, sans GPU, fin 16 h 38 UTC.

- 16 h 31 UTC · Réservations OBJ-002 et IDX-013 libérées après intégration des sous-jalons OBJ-002-A et IDX-013-A. Jeton GPU libre.

## Réservation OBJ-005-B du 17 décembre 2026

| Tâche | Agent | Base Git | Chemins réservés | Échéance UTC | Budget tokens | État |
|---|---|---|---|---|---:|---|
| OBJ-005-B | A0 | `e9a18c9` | `.worktrees/obj-005-b` (recette et preuves `worker/semantic`, suivi A0), `target/priorites/obj-005-b-e9a18c9` (copies et exécution CPU) | Réserve 21:13:20, fin avant 21:28:20 | 12 000 | DONE · réservé à 20:53 UTC, libéré après le rejeu de 21:06 UTC, SRC-002 livré, aucun jeton GPU |
| OBJ-005-C | A0 | `6b931cc` | `.worktrees/obj-005-c` (`worker/semantic`, ADR-0009 et suivi A0), `target/priorites/obj-005-c-6b931cc` (point de reprise), CPU | Réserve 21:13:20 UTC, fin avant 21:28:20 UTC | 8 000 | DONE · réservé à 21:09 UTC, libéré après validation du rejeu comparatif, aucun jeton GPU |
| INT-014-COUVERTURE | A0 | cfc56e0 | arbre et IPC | 2026-12-18 01:15 UTC | 5000 | DONE · recette Windows validée, réservation libérée |
| PLAN-VISAGES | A0 | `97cf86e` | plan et architecture personnes | 2026-12-18 01:15 UTC | 5000 | DONE · 31b5cf7 · plan et simulation vérifiés |
| PLAN-EXEC | A0 | f440723 | lanceur du plan unique, consignes d’exécution et exclusion Git des caches pytest, worktree plan-exec | 2026-12-19 01:45 UTC | 6 000 | DONE · recette CPU hors ligne sur dépôt synthétique, rapports absent, vide et présent, codes 14 et 0, stdout et stderr séparés, cache pytest désactivé pour le processus enfant |
