# Passation de session · Photo Finder V1

Le [plan d’implémentation](implementation-plan.md) comptabilise **65 tâches V1 validées et intégrées sur 161**, soit **40 %**. Trois tâches sont bloquées et trois lots partiels restent en revue. [Procédure d’exécution V1](execution-v1.md) · [Post-mortem du 14 décembre](post-mortem-reprise-v1-2026-12-14.md)

## Derniers résultats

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

## Prochaines tâches

- **Priorité produit.** [UI-010](implementation-plan.md#ui-010) conserve `7512656` sur `task/ui-010`. La persistance a été rejouée sur un profil applicatif synthétique. Le sélecteur natif WebView2, les décodeurs, les consommateurs du quota et du périphérique et le registre de sources du catalogue restent à vérifier.
- **Chemin critique.** [SEC-006](implementation-plan.md#sec-006) conserve `ec811c9` sur `task/sec-006`. Le point d’entrée refuse de lancer le worker sans confinement vérifié. La sonde LPAC n’a pas lancé Python. Qualifier le lancement Windows avec un flux ou dérivé autorisé et les refus d’accès sur des fichiers synthétiques. Les dépendants directs sont **AI-004**, **IDX-005**, **IDX-006** et **SEC-014**.
- **Coordination ADR.** Les branches UI-010 et SEC-006 utilisent toutes deux le numéro 0023 pour des décisions distinctes. Attribuer des numéros distincts et mettre à jour les liens à l’intégration.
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
