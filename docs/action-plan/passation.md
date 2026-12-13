# Passation de session · Photo Finder V1

Reprendre sur le dernier `origin/main` depuis `F:\MesDevs\photo-finder`. Le [plan d’implémentation](implementation-plan.md) comptabilise **47 tâches V1 validées sur 161**, soit **29 %**. Les tâches restantes sont ordonnées par leurs prérequis dans le [graphe de dépendances](dependencies.md). La V2 reste différée.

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

Les contrôles locaux couvrent le build Tauri côté interface, le parcours Chromium, les crates Rust, les schémas SQLite et le worker Python. [Dernières exécutions GitHub Actions sur main](https://github.com/Mandrakx/photo-finder/actions/workflows/ci.yml?query=branch%3Amain)

## Reprise

1. Lire [AGENTS.md](../../AGENTS.md), puis vérifier `git status --short --branch` et récupérer `origin/main`. Les changements locaux déjà présents dans `.gitignore`, `AGENTS.md`, `.claude/` et `Inventaire-Images-v1.1.0.ps1` sont hors périmètre de cette livraison.
2. Interroger Graphify avant les lectures de code. Par exemple, `graphify query "SEC-006 worker isolation IDX-005 IDX-006 AI-004"`. Les sorties locales de Graphify sont ignorées par Git. Après une modification de code, exécuter `graphify update .`.
3. Réserver les tâches et chemins dans le [registre](agent-coordination.md), puis utiliser un worktree par chantier. Les changements de chaque tâche et ses tests vont dans un commit dédié. Le suivi partagé peut faire l’objet d’un commit documentaire. Intégrer en avance rapide et pousser `main` après validation.

## Prochaines tâches

- **Priorité produit.** Commencer [UI-010](implementation-plan.md#ui-010) par le volet « Sources et formats ». Le sélecteur de dossiers locaux s’appuie sur IDX-001 et la sélection de formats sur IDX-004. Enchaîner avec [INT-001](implementation-plan.md#int-001) dès que ses prérequis sont validés pour tester l’import sur un périmètre synthétique choisi, en lecture seule.
- **Chemin critique.** Reprendre [SEC-006](implementation-plan.md#sec-006) avec une preuve que le worker reçoit uniquement un flux ou un dérivé autorisé et ne peut pas accéder aux originaux. Hyper-V a refusé les droits du compte de validation et le moteur Docker Desktop n’était pas disponible. WSL2 a accepté un test élémentaire de namespaces, mais `bwrap` était absent et le confinement du lanceur de production reste à démontrer. Ce blocage retient **AI-004**, **IDX-005** et **IDX-006**.
- **Chantiers indépendants.** [IDX-002](implementation-plan.md#idx-002) pour SMB/UNC avec un partage synthétique de recette en lecture seule. [AI-006](implementation-plan.md#ai-006) pour le registre des modèles, [UI-007](implementation-plan.md#ui-007) pour la recherche unifiée et [ANN-005](implementation-plan.md#ann-005) pour l’édition des sélections.
- **Mesure de débit.** Le lanceur de [QA-003](implementation-plan.md#qa-003) est prêt à recevoir l’adaptateur local. Le benchmark sur 1 000 photos attend la publication effective des résultats du pipeline dans le catalogue. Utiliser uniquement des données synthétiques ou copies isolées.

## Reprise du registre de modèles

Pour AI-006, les URL, tailles, empreintes et licences suivantes ont été relevées à la révision `48b10fa505aeb51fbd127fc60a5c660040e823b7` d’OpenCV Zoo. Ces références restent à intégrer au registre de `crates/models/`. Les vérifications HTTPS ont porté sur les en-têtes et les pointeurs Git LFS. Aucun poids n’a été téléchargé. [OpenCV Zoo](https://github.com/opencv/opencv_zoo/tree/48b10fa505aeb51fbd127fc60a5c660040e823b7/models)

| Version | Licence | Taille en octets | SHA-256 |
|---|---|---:|---|
| [YuNet 2023mar](https://media.githubusercontent.com/media/opencv/opencv_zoo/48b10fa505aeb51fbd127fc60a5c660040e823b7/models/face_detection_yunet/face_detection_yunet_2023mar.onnx) | MIT | 232 589 | `8f2383e4dd3cfbb4553ea8718107fc0423210dc964f9f4280604804ed2552fa4` |
| [SFace 2021dec](https://media.githubusercontent.com/media/opencv/opencv_zoo/48b10fa505aeb51fbd127fc60a5c660040e823b7/models/face_recognition_sface/face_recognition_sface_2021dec.onnx) | Apache-2.0 | 38 696 353 | `0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79` |
