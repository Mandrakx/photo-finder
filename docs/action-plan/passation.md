# Passation de session · Photo Finder V1

Reprendre sur le dernier `origin/main` depuis `F:\MesDevs\photo-finder`. Le [plan d’implémentation](implementation-plan.md) comptabilise **44 tâches V1 validées sur 153**, soit **29 %**. Les tâches restantes sont ordonnées par leurs prérequis dans le [graphe de dépendances](dependencies.md). La V2 reste différée.

## Derniers résultats

| Tâche | Résultat et vérification |
|---|---|
| IDX-004 | Présélection des formats par en-tête, via une lecture d’au plus 4 Kio sur un handle vérifié. Les essais Windows couvrent la casse, les exclusions et les contenus incompatibles. |
| AI-005 | Acquisition HTTPS avec contrôle de la taille et du SHA-256 avant publication. Cache utilisable hors ligne et versions précédentes conservées après un échec. Aucun poids réel téléchargé pendant les tests. |
| UI-004 et UI-005 | Grille testée sur 500 000 entrées synthétiques. Visionneuse avec navigation clavier, zoom et repli sur miniature. Le raccordement au catalogue et au canal local de miniatures relève d’INT-002. |
| ANN-002 et ANN-003 | Les mots-clés personnels alimentent FTS5. Notes de 0 à 5 et favoris sont indépendants, avec filtre combinable. Les données importées restent conservées. |
| SRC-008 | Le parseur local garde les personnes distinctes et demande confirmation pour les homonymes. Le raccordement au moteur relève d’INT-004. |
| AI-007 | Budget et réserve de VRAM configurables. Les tests synthétiques vérifient l’éviction des modèles inactifs et la protection des modèles en cours d’utilisation. Le raccordement aux lots est distinct. |

Les contrôles locaux couvrent le build Tauri côté interface, le parcours Chromium, les crates Rust, les schémas SQLite et le worker Python. [Dernières exécutions GitHub Actions sur main](https://github.com/Mandrakx/photo-finder/actions/workflows/ci.yml?query=branch%3Amain)

## Reprise

1. Lire [AGENTS.md](../../AGENTS.md), puis vérifier `git status --short --branch` et récupérer `origin/main`. Les changements locaux déjà présents dans `.gitignore`, `AGENTS.md`, `.claude/` et `Inventaire-Images-v1.1.0.ps1` sont hors périmètre de cette livraison.
2. Interroger Graphify avant les lectures de code. Par exemple, `graphify query "SEC-006 worker isolation IDX-005 IDX-006 AI-004"`. Les sorties locales de Graphify sont ignorées par Git. Après une modification de code, exécuter `graphify update .`.
3. Réserver les tâches et chemins dans le [registre](agent-coordination.md), puis utiliser un worktree par chantier. Les changements de chaque tâche et ses tests vont dans un commit dédié. Le suivi partagé peut faire l’objet d’un commit documentaire. Intégrer en avance rapide et pousser `main` après validation.

## Prochaines tâches

- **Chemin critique.** Reprendre [SEC-006](implementation-plan.md#sec-006) avec une preuve que le worker reçoit uniquement un flux ou un dérivé autorisé et ne peut pas accéder aux originaux. Hyper-V a refusé les droits du compte de validation et le moteur Docker Desktop n’était pas disponible. WSL2 a accepté un test élémentaire de namespaces, mais `bwrap` était absent et le confinement du lanceur de production reste à démontrer. Ce blocage retient **AI-004**, **IDX-005** et **IDX-006**.
- **Chantiers indépendants.** [IDX-002](implementation-plan.md#idx-002) pour SMB/UNC avec un partage synthétique de recette en lecture seule. [AI-006](implementation-plan.md#ai-006) pour le registre des versions, provenances et licences. [UI-006](implementation-plan.md#ui-006) pour les métadonnées et [SRC-009](implementation-plan.md#src-009) pour les lieux cités, selon leurs prérequis et les chemins réservés.
- **Mesure de débit.** Le lanceur de [QA-003](implementation-plan.md#qa-003) est prêt à recevoir l’adaptateur local. Le benchmark sur 1 000 photos attend la publication effective des résultats du pipeline dans le catalogue. Utiliser uniquement des données synthétiques ou copies isolées.
