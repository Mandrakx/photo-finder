# Passation de session · Photo Finder V1

Le [plan d’implémentation](implementation-plan.md) comptabilise **79 tâches V1 validées sur 160 (49 %)**. Il reste 74 tâches à faire, trois en revue, trois bloquées et une en pause. Le [suivi des parcours](todo-priorites.md#parcours-visibles) compte quatre validations sur sept.

## Reprise du 17 décembre 2026 à 17 h 10 UTC (vague 2, INT-015)

Jalons intégrés sur main : SRC-002-B, GEO-001-A, IDX-008-A, DIST-004-C, OBJ-002-C, OBJ-003-A, SRC-003-A, IDX-015-A, OBJ-003-B, SRC-002-C (SHA dans `git log 66263ab..HEAD`). OBJ-002 est DONE : 79/160. Aucun worktree actif hors `lon-wave-report` (préexistant) ; branches `task/cat-010`, `task/dist-001`, `task/idx-002`, `task/ui-010` inchangées. Première action suivante : publier depuis le worker de production les zones d’objets (OBJ-003) et les vecteurs d’image (SRC-002) via CAT-007 (raccordement Tauri, A0), ce qui ouvre OBJ-005, OBJ-006 puis OBJ-007 et INT-015-OBJETS. En parallèle : décodage de repli LibRaw (IDX-008), câblage de `verify-runtime.ps1` (DIST-004), branchement de `normalize_gps` (GEO-001) et stockage de l’empreinte dHash (IDX-015).

## Reprise du 17 décembre 2026 à 17 h 55 UTC (vague 1, INT-015)

Jalons intégrés sur main : SRC-002-A `e1eef0d`, OBJ-002-B `613e497`, IDX-013-B `70b797f`, OBJ-004-A (commit suivant). Compteur inchangé, 78/160 : aucune tâche entièrement validée. Worktrees `obj-002`, `obj-004`, `src-002`, `idx-013` retirés ; `lon-wave-report` et `visible-grid-qa` préexistants conservés. Première action suivante : rejouer la recette LPAC d'OBJ-002 avec `detections.py` livré à côté d'`evaluation_native.py`, confirmer l'ordre des 80 classes d'OBJ-004 contre le `config.json` du modèle, rejouer SRC-002 sur l'ONNX CPU, puis OBJ-003 et OBJ-005.

## Reprise du 17 décembre 2026 à 16 h 31 UTC (vague 1)

OBJ-001 et SRC-001 adoptés pour l’usage local (`d9cc143`), 78/160. OBJ-002-A (`3b4630b`, post-traitement 0..N détections) et IDX-013-A (`7e57875`, point de reprise de l’indexeur) intégrés sur main. Aucun worktree actif, branches task/obj-002 et task/idx-013 supprimées. Première action suivante : brancher `detections()` dans le worker de production (OBJ-002), puis OBJ-004 ; raccorder `ResumePoint` à l’import (IDX-008, IDX-002). Vague 1 non terminée : OBJ-008 candidat 1, UI-010, DIST-001 et DIST-003 restent à lancer.

## Reprise du 17 décembre 2026 après IDX-009

**Livré sur main.** La galerie et la visionneuse prennent en charge HEIC sur le poste équipé de libheif. Le cache conserve les miniatures orientées de 320 px et propose une limite initiale de 1 Gio. Les aperçus de 1 600 px restent à la demande. Les commits `bbc52f0`, `b063a00` et `0a50050` couvrent le décodage, le cache et les panoramas. [Résultats détaillés](implementation-plan.md#idx-007)

**Vérifications.** Les 394 copies affichées correspondent aux originaux par empreinte SHA-256, taille et date de modification. La sonde sur source synthétique a observé zéro demande de mutation. Compilation, 21 tests de l’indexeur, 39 tests actifs Tauri et 26 tests TypeScript réussis. Cinq tests spécialisés Tauri sont hors suite standard. La recette WebView2 a contrôlé deux passages sur 61 fiches synthétiques et l’affichage sous verrou.

**Suite.** Qualifier les objets et les scènes, puis livrer les tags corrigibles et recherchables. Évaluer les descriptions en parallèle dès qu’un candidat justifie de reprendre OBJ-008. Se reporter à la [procédure active](execution-v1.md#ordre-de-reprise). Les anciennes consignes relatives aux notices, à SEC-006 et au raccordement initial de la grille sont dépassées.

## Historique des sessions

[Priorités produit](implementation-plan.md#priorités-produit-du-16-décembre-2026) — SEC-006 débloque l’import des métadonnées et les analyses locales. Viser INT-014 puis INT-015.

### Session A0 du 16 décembre, ouverte à 22:14 UTC

La base de départ est `cd170e9` sur `main`. Les branches `task/idx-005`, `task/idx-006` et `task/ai-004` disposent chacune de leur dossier homonyme sous `.worktrees/`. Les changements documentaires présents à l’ouverture sont conservés dans le répertoire principal. Cette session prévoit uniquement des intégrations locales.

- **IDX-005.** Le normaliseur et ses sept nouveaux tests sont intégrés dans `8986aef`. Les fichiers sont `crates/indexer/{Cargo.toml,Cargo.lock,src/lib.rs,src/metadata.rs,tests/metadata.rs}`. Les deux tentatives de récupération de la distribution Windows x64 13.69 depuis SourceForge ont donné HTTP 503. Reprendre avec une archive vérifiée, une exécution LPAC et une image synthétique comportant un appareil connu et le mot-clé IPTC « Été ». IDX-011 et INT-014 attendent cette qualification.
- **IDX-006.** Le commit de tâche `514bfcc` est intégré en `e9151d8` avec le manifeste et le verrou communs. Fichiers propres au décodeur : `crates/indexer/src/decode.rs` et `crates/indexer/tests/decode.rs`. Les quatre formats donnent les pixels orientés attendus, et un JPEG tronqué laisse traiter l’image suivante. Les seuils de l’API sont 128 Mio en entrée, 32 768 pixels par côté et 512 Mio pour les tampons de pixels.
- **Contrôles communs.** Depuis `main`, `cargo fmt --manifest-path crates/indexer/Cargo.toml --check`, `cargo test --locked --manifest-path crates/indexer/Cargo.toml` (12 tests) et `cargo clippy --locked --manifest-path crates/indexer/Cargo.toml --all-targets -- -D warnings` réussissent. La suite `cargo test --locked --manifest-path crates/source-access/Cargo.toml` passe aussi, ainsi que les sept essais du corpus et du benchmark avec `python -B -m pytest qa -p no:cacheprovider -q`. Le worker de base passe 22 tests sur Python 3.12 avec la commande uv du README, en mode hors ligne.

| Tâche | Résultat et vérification |
|---|---|
| IDX-004 | Présélection des formats par en-tête, via une lecture d’au plus 4 Kio sur un handle vérifié. Les essais Windows couvrent la casse, les exclusions et les contenus incompatibles. |
| AI-005 | Acquisition HTTPS avec contrôle de la taille et du SHA-256 avant publication. Cache utilisable hors ligne et versions précédentes conservées après un échec. Aucun poids réel téléchargé pendant les tests. |
| UI-004 et UI-005 | Grille testée sur 500 000 entrées synthétiques. Visionneuse avec navigation clavier, zoom et repli sur miniature. Le raccordement au catalogue et au canal local de miniatures relève d’INT-002. |
| ANN-002 et ANN-003 | Les mots-clés personnels alimentent FTS5. Notes de 0 à 5 et favoris sont indépendants, avec filtre combinable. Les données importées restent conservées. |
| SRC-008 | Le parseur local garde les personnes distinctes et demande confirmation pour les homonymes. Le raccordement au moteur relève d’INT-004. |
| AI-007 | Budget et réserve de VRAM configurables. Les tests synthétiques vérifient l’éviction des modèles inactifs et la protection des modèles en cours d’utilisation. Le raccordement aux lots est distinct. |
| SRC-009 | Les alias géographiques sont reconnus. En cas d’homonymie, le parseur propose la région et le pays et conserve le texte résiduel. Le moteur devra fournir son dictionnaire local. |
| ANN-004 | Le catalogue gère les albums et leurs membres. Les tests vérifient la conservation des annotations et des autres albums après un retrait. |
| UI-006 | Le panneau de la visionneuse affiche les provenances et les valeurs absentes. Chromium valide le parcours sur deux fiches synthétiques, à 320 pixels. |
| IDX-010 | `9f147b3` vérifie le BLAKE3 complet en lecture seule et retrouve les copies dans le catalogue. Le parcours de consultation relève d’INT-010. |
| SEC-010 | `47e54e9` conserve les exclusions dans SQLite. Le retrait et la réintégration préservent les fiches, les annotations et les fichiers synthétiques. |
| UI-007 | `099ffcb` soumet une phrase au contrat de recherche. Chromium vérifie la réponse tardive et la réinitialisation avec un IPC synthétique. INT-004 raccorde le moteur. |
| SEC-009 | L’audit de `91f0e14` confirme l’absence de commande ou d’action physique sur les copies. Le parcours Doublons raccordé sera contrôlé dans INT-010. |
| UI-008 et UI-009 | `8d74215` et `6fe6cc3` livrent les filtres modifiables et le suivi par source. Les parcours Chromium utilisent des réponses IPC synthétiques. |
| SRC-006 | `8b163f0` étend FTS5 au texte effectif, aux noms de fichiers et aux libellés liés. La migration et la mise à jour transactionnelle sont vérifiées sur catalogue synthétique. |
| GEO-003 et GEO-004 | `da6ea76` et `bdcd0b1` importent les limites ADM0 et ADM1 avec leurs crédits, puis indexent localités et enveloppes avec SQLite R-tree. Tests hors ligne sur des couches synthétiques. |
| ANN-006 et ANN-007 | `59fd96a` et `0a44d04` conservent les zones orientées et les corrections au réimport. Chromium valide l’alignement au zoom. Les exclusions de mots-clés s’appliquent aussi à FTS5 après réanalyse. |
| SEC-007, ANN-008 et SEC-008 | `6810f3d` ajoute les exports JSON, CSV et XMP. Les audits et essais sur une source synthétique vérifient le confinement des annotations au catalogue et la création exclusive hors sources. |

Les contrôles locaux couvrent le build Tauri côté interface, le parcours Chromium, les crates Rust, les schémas SQLite et le worker Python. [Dernières exécutions GitHub Actions sur main](https://github.com/Mandrakx/photo-finder/actions/workflows/ci.yml?query=branch%3Amain)

## Reprise

1. Lire [AGENTS.md](../../AGENTS.md), relever les changements locaux et suivre la procédure d’exécution V1 avant de créer ou de synchroniser un worktree de tâche.
2. Interroger Graphify avant les lectures de code. Par exemple, `graphify query "SEC-006 worker isolation IDX-005 IDX-006 AI-004"`. Les sorties locales de Graphify sont ignorées par Git. Après une modification de code, exécuter `graphify update .`.
3. Réserver les tâches et chemins dans le [registre](agent-coordination.md), puis utiliser un worktree par chantier. Les changements de chaque tâche et ses tests vont dans un commit dédié. Le suivi partagé peut faire l’objet d’un commit documentaire. Intégrer en avance rapide et pousser `main` après validation.

## Prochaines tâches consignées avant la session du 17 décembre

- **Priorité produit.** [UI-010](implementation-plan.md#ui-010) conserve `7512656` sur `task/ui-010`. La persistance a été rejouée sur un profil applicatif synthétique. Le sélecteur natif WebView2, les décodeurs, les consommateurs du quota et du périphérique et le registre de sources du catalogue restent à vérifier.
- **Chemin critique.** SEC-006 validée dans `cd170e9`. IDX-005, IDX-006 et AI-004 sont prioritaires.
- **Coordination ADR.** Le confinement utilise ADR-0024. UI-010 conserve ADR-0023.
- **Lots intégrés.** [ANN-005](implementation-plan.md#ann-005) `6d9cdb7`, [AI-006](implementation-plan.md#ai-006) `5cf953d` et [GEO-002](implementation-plan.md#geo-002) `d4814b3` avec la CI `030f81a`. Les changements de coordination du worktree ANN-005 et les préférences locales d’UI-010 ont été préservés.
- **Sauvegarde en revue.** [DIST-001](implementation-plan.md#dist-001) conserve `febe3e4` dans `.worktrees/dist-001`. L’archive quotidienne est vérifiée avec un catalogue WAL synthétique. Raccorder le déclenchement dans Tauri après ouverture vérifiée du catalogue et du profil, puis rejouer les contrôles avec le schéma intégré.
- **Diagnostics en revue.** [DIST-003](implementation-plan.md#dist-003) conserve `202712e` dans `.worktrees/dist-003`. Aperçu, export et segments bornés sont vérifiés sur données synthétiques. Le collecteur de production et la rotation à cinq fichiers restent à raccorder.
- **SMB en revue.** [IDX-002](implementation-plan.md#idx-002) conserve `6b99b27` dans `.worktrees/idx-002`. Un réel lecteur mappé temporaire et son équivalent UNC ont donné la même identité en lecture seule. La déduplication de l’inscription et l’isolation des destinations restent à démontrer avec le catalogue.
- **Mesure de débit.** Le lanceur de [QA-003](implementation-plan.md#qa-003) est prêt à recevoir l’adaptateur local. Le benchmark sur 1 000 photos attend la publication effective des résultats du pipeline dans le catalogue. Utiliser uniquement des données synthétiques ou copies isolées.

## Reprise du registre de modèles

Pour AI-006, les URL, tailles, empreintes et licences suivantes ont été relevées à la révision `48b10fa505aeb51fbd127fc60a5c660040e823b7` d’OpenCV Zoo. Le registre a été intégré dans `crates/models/registry.json` avec `5cf953d`. Les références HTTPS ont été contrôlées à partir des en-têtes et pointeurs Git LFS. [OpenCV Zoo](https://github.com/opencv/opencv_zoo/tree/48b10fa505aeb51fbd127fc60a5c660040e823b7/models)

| Version | Licence | Taille en octets | SHA-256 |
|---|---|---:|---|
| [YuNet 2023mar](https://media.githubusercontent.com/media/opencv/opencv_zoo/48b10fa505aeb51fbd127fc60a5c660040e823b7/models/face_detection_yunet/face_detection_yunet_2023mar.onnx) | MIT | 232 589 | `8f2383e4dd3cfbb4553ea8718107fc0423210dc964f9f4280604804ed2552fa4` |
| [SFace 2021dec](https://media.githubusercontent.com/media/opencv/opencv_zoo/48b10fa505aeb51fbd127fc60a5c660040e823b7/models/face_recognition_sface/face_recognition_sface_2021dec.onnx) | Apache-2.0 | 38 696 353 | `0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79` |

### Reprise du 16 décembre à 23 h 30 UTC

Main 0c40208, 73/164. Les écritures documentaires présentes à l’ouverture sont conservées. Worktrees int-014-app (2ed562b, quatre fichiers de raccordement dont gallery.rs non suivi, et tests/qualify-exiftool.ps1), int-014-webview (f8b762c propre), int-014-benchmark (35f43bb propre, moteur équivalent à 3dd673e). Les trois missions et chemins sont réservés au registre. Prochaine vérification à 23 h 39 UTC. Arrêt des nouvelles missions à 00 h 04 min 35 s.

- 23 h 32 UTC · INT-014 verrou intégré sur main par avance rapide en da87bce, branche integration/int-014-app. Seul src-tauri/Cargo.lock ajoute serde au catalogue. cargo metadata --offline --locked --format-version 1 sur cible Windows et diff indexé --check réussis. A3 reprend le build, A8 la recette et A10 la mesure dans les trois worktrees réservés. Prochain contrôle du binaire et des tests à 23 h 39 UTC.

- 23 h 35 UTC · 79006a8 sur integration/int-014-app, src-tauri/tests/qualify-exiftool.ps1. Deux exécutions -Gallery sur profils et jeux neufs, 36 copies, premier lot à 9,047 s puis 7,335 s, fin à 10,074 s puis 8,225 s, relecture après arrêt du processus, comparaison finale noms, tailles, dates, ACL et empreintes. Intégrer avec les tests Rust du commit IPC attendu. Main a passé le build Vite et 25 tests TypeScript. Prochain contrôle 23 h 39 UTC.

- 23 h 38 UTC · Intégration locale vérifiée sur main depuis integration/int-014-app : 79006a8, src-tauri/tests/qualify-exiftool.ps1, recette 36 copies sur deux processus, deux passages réussis. Worktrees int-014-webview (f8b762c, deux scripts PowerShell), int-014-benchmark (35f43bb), int-014-app (a4ecdf9, propre). Prochain contrôle à 23 h 39 UTC.

- 23 h 38 UTC · Intégration locale vérifiée sur main depuis integration/int-014-app : d1f0d37, src-tauri/src/library.rs et library_tests.rs, 4 tests moteur dont refus du recouvrement LPAC pour les catalogues neufs et existants. Worktrees int-014-webview (f8b762c, deux scripts PowerShell), int-014-benchmark (35f43bb), int-014-app (a4ecdf9, propre). Prochain contrôle à 23 h 39 UTC.

- 23 h 38 UTC · Intégration locale vérifiée sur main depuis integration/int-014-app : a4ecdf9, src-tauri/src/{gallery,frontend_contract,main,source_selection}.rs, six tests Rust, fmt et Clippy strict, deux processus de qualification hors sandbox avec premier lot à 9,394 s et import à 11,074 s. Worktrees int-014-webview (f8b762c, deux scripts PowerShell), int-014-benchmark (35f43bb), int-014-app (a4ecdf9, propre). Prochain contrôle à 23 h 39 UTC.

- 23 h 39 UTC · Contrôle à dix minutes. Main a4ecdf9, int-014-app a4ecdf9 propre (mission IPC libérée). int-014-benchmark 35f43bb, src-tauri/examples en cours. int-014-webview f8b762c, tests/qualify-gallery-webview.ps1 et tests/support/gallery-webview.ps1 en cours. obj-001 71ac004, A6 reprend le corpus difficile dans worker/objects. Le système indique No Auditing pour File System. Les instantanés synthétiques et contrôles du code sont disponibles, le relevé des demandes d’écriture reste à vérifier. Prochain relevé à 23 h 49 UTC, et revue des deux recettes à 23 h 41.

- 23 h 43 UTC · Intégration de cc2506a sur main en 89b644b, task/obj-001, worker/objects (script, résultat JSON, rapport et test), deux tests réussis, calcul GPU terminé. int-014-app a4ecdf9 propre, obj-001 cc2506a propre, benchmark b9f4bf1 avec le verrou local, WebView f8b762c avec deux scripts en cours. Prochain contrôle à 23 h 45 UTC.

- 23 h 43 UTC · Intégration de b9f4bf1 sur main en 2b1d570, task/int-014-benchmark, qa/{README.md,import_benchmark.py,indexing_benchmark.py} et src-tauri/examples/import_benchmark.rs, 7 tests QA et 3 x 33 PNG sous LPAC. int-014-app a4ecdf9 propre, obj-001 cc2506a propre, benchmark b9f4bf1 avec le verrou local, WebView f8b762c avec deux scripts en cours. Prochain contrôle à 23 h 45 UTC.

- 23 h 46 UTC · A0 reprend les deux scripts WebView non commités. Source synthétique intacte après refus du bouton ambigu. Benchmark 3 × 1 000 en cours sur SSD CT2000P5PSSD8, racines temporaires unique et profiles dans photo-finder-int014-qa003-59294dd2b00446d0ba0908bf351f7db8. Main 2b1d570 a passé fmt, test et Clippy strict Tauri, le worker LPAC refuse les deux demandes d’accès en écriture du témoin et 30 tests Python passent. Point suivant à 23 h 49 UTC.

- 23 h 49 UTC · Main 2b1d570. int-014-webview 2b1d570, deux scripts de recette : 61 fichiers importés, pagination et recherche confirmées, nouvelle vérification du bouton à bascule et du redémarrage en cours. int-014-app 2b1d570, qa/qualify_import_access.py, qa/README.md et sonde dans src-tauri/tests/support. obj-008 c9be816 (script BLIP+Marian, manifestes et mesures), rapport en cours. src-001 9fcf7de, qualification CPU attendue. Benchmark premier profil en cours. Source-access et catalog-storage : tests, fmt et Clippy strict réussis ; catalogue : ordre de deux exports à corriger. Prochain relevé à 23 h 59 UTC, revue des qualifications à 23 h 54 UTC.

- 23 h 49 UTC · OBJ-008 c9be816 (task/obj-008) intégré sur main en 7f12464. worker/captions/{blip-marian-models.json,evaluate_blip_marian.py,results-blip-marian.json}. Contrôle des empreintes et sept sorties réelles, 2 tests de référence. Rapport qualitatif en cours sur la même branche. Autres worktrees inchangés depuis le relevé précédent. Prochaine vérification : rapport avant 23 h 54 UTC.

- 23 h 51 UTC · Intégration de 9a7a383 sur main en bc5ebd4, task/int-014-webview, crates/catalog/src/lib.rs, fmt, 33 tests catalogue, Clippy strict. int-014-webview 9a7a383 (deux scripts en vérification), int-014-app e36d104 propre, obj-008 9504fc2 propre, src-001 9fcf7de. Benchmark 1 000 au deuxième profil. Prochaine vérification : WebView et CPU à 23 h 54 UTC.

- 23 h 51 UTC · Intégration de 9504fc2 sur main en 092ac4a, task/obj-008, worker/captions/qualification-blip-marian.md, revue des 7 phrases et 14 détails, 4/7 utilisables et 2/14 détails, aucun modèle adopté. int-014-webview 9a7a383 (deux scripts en vérification), int-014-app e36d104 propre, obj-008 9504fc2 propre, src-001 9fcf7de. Benchmark 1 000 au deuxième profil. Prochaine vérification : WebView et CPU à 23 h 54 UTC.

- 23 h 51 UTC · Intégration de e36d104 sur main en b4e72b0, integration/int-014-app, qa/{README.md,qualify_import_access.py}, src-tauri/tests/support/import_access_probe.rs, 15 ouvertures relatives des copies et zéro demande de mutation dans le module hôte, témoin positif et refusé, 7 tests QA. int-014-webview 9a7a383 (deux scripts en vérification), int-014-app e36d104 propre, obj-008 9504fc2 propre, src-001 9fcf7de. Benchmark 1 000 au deuxième profil. Prochaine vérification : WebView et CPU à 23 h 54 UTC.

- 23 h 52 UTC · INT-014 WebView2 a44d785 sur task/int-014-webview intégré en 0c22f39. Deux scripts src-tauri/tests/{qualify-gallery-webview.ps1,support/gallery-webview.ps1}. Les deux processus sur le même profil isolé ont montré la liste vide de critères, la page suivante (60 puis 61), la ponctuation sans résultat, le nom, l’appareil, ete et le filtre exact Été. Les 61 fichiers et ACL sont identiques. Les vignettes présentent un substitut sans miniature. Autres travaux : benchmark 1 000, verrou crates/indexer et revue SRC-001. Prochaine vérification 23 h 56 UTC.

- 23 h 53 UTC · 4b693bd sur task/int-014-webview intégré sur main en d315eca. Seul crates/indexer/Cargo.lock ajoute serde ; 16 tests, fmt et Clippy strict. Prochain contrôle du benchmark à 23 h 59 UTC. WebView propre, int-014-app e36d104 propre, src-001 en qualification, obj-001 cc2506a et obj-008 9504fc2 propres.

- 23 h 59 UTC · Intégration de 824c310 sur main en 562b679, task/int-014-webview, src-tauri/tests/support/gallery-webview.ps1 ; sélection native, interrogation de 32 sur 61 pendant import, deux passages UI complets. int-014-webview 824c310 propre, int-014-app e36d104 (mesure recherche), obj-001 e1a4c87, src-001 9fcf7de (windows_cpu_probe.py). Prochaine revue à 00 h 03 UTC.

- 23 h 59 UTC · Intégration de e1a4c87 sur main en fae0f3b, task/obj-001, worker/objects/{evaluation_native.py,resultats-rt-detr-lpac-cpu.json}. CPU Windows LPAC, 20 vues, 32 régions concordantes, IoU minimale 0,9996398. DirectML encore en revue. int-014-webview 824c310 propre, int-014-app e36d104 (mesure recherche), obj-001 e1a4c87, src-001 9fcf7de (windows_cpu_probe.py). Prochaine revue à 00 h 03 UTC.

- 23 h 59 UTC · Relevé des trente minutes. Les trois passages du moteur intégré 2b1d570 sur 1 000 PNG synthétiques uniques du SSD NTFS CT2000P5PSSD8 sont terminés, 1 000 résultats chacun. Premiers lots à 8,480 / 9,677 / 6,961 s ; fin à 274,680 / 272,266 / 268,167 s. Comparaisons des empreintes, tailles, dates, attributs et ACL réussies. A0 archive la mesure dans qa. Aucune nouvelle mission à compter de 00 h 04 min 35 s. Prochain relevé au plus tard à 00 h 09 UTC.

- 00 h 00 UTC · Intégration de 7d2e99d sur main en 2649e6e, task/int-014-webview, qa/import-metadata-1000-ssd.json, 3 x 1 000, débits et projections recalculés, 1 000 SHA-256 distincts. int-014-webview 7d2e99d propre ; int-014-app e36d104 (mesure recherche), obj-001 6ce5c61 (rapport en cours), src-001 (deux fichiers CPU). Prochaine revue à 00 h 03 UTC.

- 00 h 00 UTC · Intégration de 6ce5c61 sur main en 448d646, task/obj-001, worker/objects/resultats-rt-detr-lpac-dml.json, 20 vues et 32 régions concordantes, fournisseurs DirectML et CPU, 20,41 images/s. int-014-webview 7d2e99d propre ; int-014-app e36d104 (mesure recherche), obj-001 6ce5c61 (rapport en cours), src-001 (deux fichiers CPU). Prochaine revue à 00 h 03 UTC.

- 00 h 00 UTC · SRC-001 333d43a intégré en a6733dc, task/src-001 propre, worker/semantic/{evaluation.md,windows_cpu_probe.py}. Trois classements CPU FP32 sous LPAC, écart maximal 0,000000349 avec les scores CUDA arrondis ; qualification du backend distribué et du corpus complet à poursuivre. int-014-app poursuit QA-003, obj-001 la comparaison des fournisseurs. Prochain relevé 00 h 03 UTC.

- 00 h 02 UTC · Intégration de 1cee37c sur main en 540b19c, integration/int-014-app, qa/{import_benchmark.py,test_search_benchmark.py,search-benchmark-int014.md} et exemple Rust ; 33 recherches, 3 catalogues, 10 tests QA. Tous les worktrees de développement sont libérés, sauf le verrou antérieur de benchmark, conservé en place. A0 vérifie les contrôles intégrés à 00 h 04 UTC.

- 00 h 02 UTC · Intégration de 22fe60d sur main en da344ef, task/obj-001, worker/objects/{memoire-rt-detr-lpac.json,qualification-rt-detr.md,test_evaluation.py}, 3 tests de recalcul et 4 exécutions LPAC, pics de 377,4 et 473,4 Mio. Tous les worktrees de développement sont libérés, sauf le verrou antérieur de benchmark, conservé en place. A0 vérifie les contrôles intégrés à 00 h 04 UTC.

- 00 h 03 UTC · QA-003 3b46302 intégré sur main en 9892f51, task/int-014-webview. qa/import-metadata-1000-ssd.json conserve les 33 recherches FTS5 de 0000, toujours une fiche qa-0000.png. Ouverture 41,14–46,62 ms, première recherche 0,909–1,230 ms, répétitions 0,265–0,445 ms. Cache Windows conservé, rendu de galerie exclu. A0 libère le worktree ; contrôles intégrés et passation avant 00 h 14 min 35 s.

- 00 h 05 UTC · Contrôle de clôture : Tauri passe, mais la suite parallèle IDX-011 a rencontré AlreadyExists sur la création de son dossier temporaire (tests/reconcile.rs). La combinaison PID et horloge peut se répéter dans le même processus. A0 reprend la vérification dans int-014-webview à 3b46302 sur ce seul test ; les copies existantes sont conservées. Aucune nouvelle mission déléguée.

- 00 h 06 UTC · IDX-011 ed0f512 sur task/int-014-webview intégré en 9dfecbd. crates/indexer/tests/reconcile.rs distingue les essais concurrents par compteur. Huit répétitions à quatre threads et Clippy strict passent. Seul le nom du dossier temporaire synthétique change. Prochaine vérification : suites intégrées avant clôture.

### Clôture de la session du 17 décembre

**INT-014 est validée sur Windows.** Avec le runtime ExifTool confiné installé à côté de l’exécutable, ouvrir Paramètres, choisir Ajouter un dossier, puis revenir à Photothèque. Les résultats s’affichent par lots. La fiche de la photo donne l’appareil et les mots-clés importés. Cliquer sur un mot-clé filtre la galerie. La recherche et les fiches sont disponibles après redémarrage. Le canal des miniatures reste associé à INT-002.

| Travail | Worktree / branche | Dernier commit de travail | Reprise |
|---|---|---|---|
| Raccordement Tauri, sonde de fichiers et recherche QA-003 | int-014-app / integration/int-014-app | 1cee37c | Intégrés. Rejouer la sonde ciblée et le benchmark depuis main. |
| Benchmark d’import initial | int-014-benchmark / task/int-014-benchmark | b9f4bf1 | Le seul changement local est la ligne serde de src-tauri/Cargo.lock, déjà intégrée sur main en da87bce. |
| Recette WebView2, mesures sur SSD et fiabilité du test | int-014-webview / task/int-014-webview | ed0f512 | Intégrés. Les scripts de recette et les 33 mesures de recherche figurent sur main. |
| Objets | obj-001 / task/obj-001 | 22fe60d | CPU et DirectML qualifiés sur 20 vues. Reprendre sur un corpus indépendant. Revue de redistribution suspendue. |
| Recherche sémantique | src-001 / task/src-001 | 333d43a | Trois classements NumPy FP32 concordent sous LPAC. Qualifier le backend de production sur le corpus complet. |
| Descriptions | obj-008 / task/obj-008 | 9504fc2 | BLIP + Marian conserve 2 détails sur 14. Comparer les prochaines sorties à la grille de fidélité avant activation. |
| Lanceur d’évaluation antérieur | qualification-modeles / integration/qualification-modeles | cb25fcb | Les 29 lignes locales du test confiné dans src-tauri/src/worker/windows.rs restent dans ce worktree. Les rapports donnent le protocole de reproduction. |

**Contrôles de reprise.** Depuis la racine, exécuter `python -X utf8 docs/action-plan/status-v1.py`, puis `npm run build`. Sous PowerShell, `./src-tauri/tests/qualify-gallery-webview.ps1 -RuntimeRoot <worker-runtime-qualifié>` crée un profil neuf et rejoue les deux passages. La commande et le format du profil du benchmark figurent dans [le protocole QA](../../qa/README.md). [Mesures 1 000 photos](../../qa/import-metadata-1000-ssd.json) · [Sonde des ouvertures](../../qa/qualify_import_access.py)

**Intégrité.** Les contrôles portent sur des images synthétiques ou des copies publiques isolées. Les instantanés ont conservé noms, empreintes, dates de modification et droits. La sonde observe les demandes relatives du module source-access dans le processus hôte sur une source plate. Les refus d’accès directs du worker ont été vérifiés séparément sous LPAC.

**Prochaine livraison.** INT-015 attend les mots-clés corrigibles d’OBJ-007 et la description qualifiée d’OBJ-008. L’adoption des modèles conditionne les tâches intermédiaires. Le benchmark complet QA-003 attend les mesures NAS, miniatures, IA et géocodage sur un échantillon représentatif. Le journal ci-dessus conserve les SHA de travail et d’intégration, les commandes, les fichiers et les limites. Toutes les réservations de la session sont libérées.

**Relevé final à 00 h 09 UTC.** Main contient tous les jalons de code jusqu’à `9dfecbd`. Les six worktrees de cette session et leurs derniers commits figurent au tableau. Le verrou de benchmark et le lanceur antérieur de qualification restent les deux différences locales signalées. Aucun agent actif et aucune publication distante. La prochaine vérification porte sur le corpus indépendant pour OBJ-001 et la fidélité des légendes pour OBJ-008.

Les contrôles intégrés passent pour les crates Tauri, source-access, catalog-storage, catalog et indexer (format, tests verrouillés et Clippy strict). Le build Vite et les 25 tests TypeScript passent, ainsi que 10 tests QA, 3 contrôles de régions et 32 tests du worker et des légendes. Les tests spécialisés LPAC et WebView2 ont été exécutés séparément. La sonde de qualification a été rejouée sur `9dfecbd` avec 15 ouvertures en lecture et les deux témoins attendus. Le plan de travail et sa version indexée donnent 74/164. Le graphe de code local a été actualisé avec `graphify update .`.

## Décision de reprise du 17 décembre 2026 · LON-002

Après SRC-001-AY (`175e610`), l’utilisateur suspend les audits de licences, les notices et les attributions de redistribution jusqu’à demande explicite. Archiver la suite pyo3. Conserver les preuves existantes. L’évaluation locale de SigLIP 2 reprend sur les vingt classements reproduits par SRC-001-H (`9e3ae5b`). Poursuivre les mesures indépendantes de RT-DETR et de fidélité des descriptions. SEC-007 est déjà validée. INT-015 dépend encore d’OBJ-007 et OBJ-008.

## Priorité aux parcours visibles · LON-003 · 17 décembre 2026

Les deux lanceurs partent des [cases ouvertes](todo-priorites.md#parcours-visibles). Commencer par relier les images aux résultats de la galerie locale. La grille et la visionneuse existent déjà. Vérifier la photo affichée après import et après filtrage dans WebView2. Reporter les évaluations indépendantes de modèles au mode ciblé INT-015. La pause LON-002 reste applicable. Aucun parcours supplémentaire validé par ce changement de plan.

## Vague 3 INT-015 · 17 décembre 2026

Départ `6d2b285`. Jalons intégrés : DIST-004-D, OBJ-003-C, SRC-002-D, GEO-001-B (SHA dans `git log`). Les quatre worktrees `.worktrees/{dist-004-d,obj-003-c,src-002-d,geo-001-b}` et leurs branches sont retirés après cherry-pick ; réservations libérées. Aucun agent actif. Originaux non touchés (données synthétiques). Première action suivante : brancher la publication des zones et du vecteur depuis le worker (A0, Tauri) en s’appuyant sur `payload.py` et `vector_payload.py`, puis OBJ-005 et OBJ-006 ; rejouer `prepare-runtime.ps1` avec l’archive CPython sur l’hôte.
