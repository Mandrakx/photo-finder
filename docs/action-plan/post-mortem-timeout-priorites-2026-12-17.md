# Post-mortem du 17 décembre 2026 — Interruption de la session de développement

## Cause et impact

La commande intégrée a expiré après **3 604,0285032 secondes**. Le rapport de l’hôte indique `Sandbox(Timeout)`, `timed_out: true` et le code interne 124. Le délai observé est compatible avec un plafond d’environ une heure pour cet appel. Le rapport ne permet pas de généraliser cette limite à tous les terminaux.

Le lanceur avait fixé un objectif de 90 minutes par une consigne écrite. Il attendait la fin d’Edgee de manière synchrone. La clôture devait commencer à la minute 80, soit 20 minutes après la coupure. Il manquait une limite locale plus courte, une trace persistante par exécution et une passation périodique. Le précédent incident de transmission multiligne avait déjà été corrigé. La mission UTF-8 est bien parvenue à Codex.

## Chronologie vérifiée

Heures de Paris, UTC+1. Les sources sont la mission et les horodatages des sessions Codex locales du dépôt, l’historique Git, les worktrees et le rapport de l’hôte.

| Date et heure | Observation |
|---|---|
| 16 décembre, 23 h 14 min 00 s | Début du budget. La mission prévoit la clôture à 0 h 34 et la fin à 0 h 44. |
| 16 décembre, 23 h 14 min 03 s | Codex reçoit la mission de 90 minutes. |
| 16 décembre, 23 h 17 min 50 s | Premier commit observé après `cd170e9`, `85d748f` pour IDX-005. |
| 17 décembre, 0 h 13 | Des travaux INT-014 sont intégrés et des réservations restent ouvertes. |
| 17 décembre, 0 h 14 min 04 s | Fin des traces du coordinateur et deux événements `turn_aborted` dans les sessions associées. La commande remonte des flux vides. |

## État récupéré

Au diagnostic, `git rev-list --count cd170e9..f8b762c` donne 19 commits locaux. Le plan est passé de 66 à 73 tâches validées sur 164. INT-014 est en cours. Les réservations du raccordement, du benchmark et de la recette WebView2 demandent une vérification.

Le worktree `.worktrees/int-014-app` contient quatre fichiers modifiés dans `src-tauri` (`src/frontend_contract.rs`, `src/main.rs`, `src/source_selection.rs` et `tests/qualify-exiftool.ps1`) et un fichier non suivi, `src/gallery.rs`. Conserver ces cinq fichiers. Avant reprise, vérifier les processus actifs, le registre, les changements et les commits des worktrees `int-014-app`, `int-014-benchmark` et `int-014-webview`. Réconcilier les preuves avant de réattribuer une tâche. Les traces disponibles laissent ouverte la validation de bout en bout.

## Correction et critères de vérification

- Viser 45 minutes dans la commande intégrée, arrêter les nouvelles missions à 35 minutes et réserver 10 minutes à la passation. À 50 minutes, arrêter en dernier recours l’arbre de processus lancé. Une interruption forcée peut laisser un travail partiel.
- Réserver les sessions plus longues à un terminal externe dont la durée le permet. La confirmation explicite du mode externe ne prolonge pas le minuteur de la commande intégrée.
- Écrire les flux et l’état au fil de l’eau sous `target/priorites/`, répertoire local ignoré par Git. Garder les journaux sur le poste. Si la ligne de fin manque, examiner les processus et les worktrees avant reprise.
- Donner à chaque jalon testé un commit atomique, consigner le SHA et les contrôles avant le jalon suivant, puis actualiser la passation toutes les dix minutes. Le coordinateur vérifie les commits avant validation.
- Vérifier le refus d’un second lancement, les modes 45 et 90 minutes, la conservation du texte UTF-8, les sorties normale et en erreur, l’arrêt sur échéance courte et la possibilité de reprendre. Une simulation accélérée valide la mécanique. Une prochaine session complète permettra de mesurer la marge réelle.

[Plan et commandes](README.md) · [Lanceur](lancer-priorites.ps1) · [TODO](todo-priorites.md)
