# Post-mortem — avertissements du lanceur du 20 décembre 2026

## Périmètre et bilan

Analyse de l’extrait de journal fourni, arrêté pendant une session U11.22 à 06:14 de temps écoulé. Les heures de fin et le devenir des travaux ultérieurs ne figurent pas dans cet extrait. Sept tâches sont annoncées terminées et intégrées : FAC-003, FAC-012, AI-011, FAC-004, FAC-005, FAC-006 et FAC-011. Le compteur reste ensuite à sept dans la portion fournie.

## Avertissements de prérequis

- U06.3 attend d’abord la validation Git de FAC-006 et FAC-011, puis celle de FAC-011 seule. Le journal annonce ensuite l’intégration des deux tâches.
- U08.1 attend U07.3 et OBJ-007. U09.1 attend OBJ-007, U09.2 attend U09.1 et U09.3 attend U09.2 et U07.3.

Ces avertissements décrivent l’état au moment de leur émission. L’extrait ne permet pas de conclure à l’état actuel de chaque dépendance.

## Propositions parallèles écartées

Trois premières propositions, U11.2, U11.4 et U11.21, sont écartées après l’échec Git 128 de `status --porcelain --untracked-files=all`. Git indique que les répertoires `.worktrees/parallel-u11.2-8bad5f889b58`, `.worktrees/parallel-u11.4-8bad5f889b58` et `.worktrees/parallel-u11.21-8bad5f889b58` sont introuvables. Le message indique pourtant « Worktree conservé ». L’extrait ne permet pas de déterminer pourquoi ces chemins manquent ni si des données associées subsistent ailleurs.

Les préparations suivantes sont régulièrement écartées pour chevauchement avec des fichiers modifiés depuis leur base. Le journal signale des worktrees conservés et relance plusieurs fois les mêmes lots. Les fichiers concernés sont :

- U11.2 : `src/components/PhotoViewer.tsx`, `tests/viewer-context-menu.test.mjs`.
- U11.4 : `worker/distribution/U11.4.md`, `photo-finder.nsi`, `qualify-installed-runtime.ps1`, `build-windows-installer.ps1`, `prepare-runtime.ps1`, `verify-runtime.ps1` et `get-package-files.ps1`, tous sous `worker/distribution/`.
- U11.21 : `crates/indexer/src/resume.rs`, `crates/indexer/tests/batches.rs` et `crates/indexer/tests/resume.rs`.
- U11.22 : `crates/indexer/src/decode.rs`, `crates/indexer/src/decode/raw.rs` et `crates/indexer/tests/raw.rs`.
- U11.23 : `crates/indexer/src/phash.rs` et `crates/indexer/tests/phash.rs`.

Un avertissement distinct écarte U11.22 dans `.worktrees/parallel-u11.22-019faa874944` car un seul commit directement issu de la base était attendu. Les chevauchements signalent des chemins communs, sans établir à eux seuls l’existence de conflits de contenu. L’extrait ne prouve pas l’intégration ou la perte des propositions écartées.

## Reports et blocages signalés

- **U06.3** est reporté après trois sessions sans nouveau résultat validé dans Git. Rapport cité : `target/plan-unique/20261220-032307-967-35776-U06.md`.
- **U07.3** et **U11.2** sont reportés avec un blocage rattaché à la recette U11.4. Le contrôle détecte Python système et un accès Hyper-V est refusé. Les rapports cités sont `20261220-034535-602-35776-U07.md` et `20261220-050523-945-35776-U11.md`, sous `target/plan-unique/`.
- **U11.4** est reporté. Le journal indique que la recette détecte Python système avant installation et qu’un inventaire Hyper-V hors bac à sable compte zéro VM. La reprise indiquée demande un accès Git en écriture et Windows x64 sans Python système pour qualifier la release et la galerie. Rapport : `target/plan-unique/20261220-051947-578-35776-U11.md`.
- **OBJ-005** est reporté avec un diagnostic à reprendre. Rapport : `target/plan-unique/20261220-044121-170-35776-OBJ-005.md`.
- **U11.21** est reporté après trois sessions sans nouveau résultat validé dans Git. Rapport : `target/plan-unique/20261220-055213-022-35776-U11.md`.

## Points à examiner

Examiner les rapports cités pour préciser les causes des sessions sans résultat et l’état des critères. Vérifier l’existence et le contenu des worktrees signalés avant toute opération sur ceux-ci. Étudier la répétition des préparations écartées pour chevauchement et l’écart entre le message « conservé » et les chemins introuvables. Préparer l’environnement Windows demandé pour la recette U11.4, puis réévaluer les dépendances U07.3 et U11.2.

Ce document repose sur le journal communiqué. Il ne constate aucune opération sur des photographies originales et ne fournit pas de preuve d’intégrité des sources.
