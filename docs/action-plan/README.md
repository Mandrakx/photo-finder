# Piloter le développement

Pour enchaîner des jalons avec un contexte neuf, lancer depuis un terminal PowerShell 7 externe la commande suivante. [Guide du lanceur long](lancement-long.md) · [TODO parallèle](todo-priorites.md)

```powershell
pwsh -NoProfile -File .\docs\action-plan\lancer-implementation.ps1 -Minutes 60
```

Le lanceur long suit par défaut INT-015 et ses prérequis. Le mode `-Simulation` affiche le planning et le budget. Le mode `-VerifierAcces` contrôle les écritures. [File INT-015](todo-priorites.md#file-de-travail-int-015)

Pour une commande intégrée limitée à une heure, `./docs/action-plan/lancer-priorites.ps1` conserve le mode borné de 45 minutes. Les deux lanceurs partagent le même verrou. [Incident de délai](post-mortem-timeout-priorites-2026-12-17.md)

## Variante Claude Code · exécution par vagues

Le lanceur Claude est une copie adaptée du lanceur long. Chaque contexte neuf de Claude Code lance une vague de quatre sous-agents au plus, un par voie et par worktree. A0 intègre chaque jalon par cherry-pick, un commit par jalon. La boucle enchaîne les vagues jusqu’à la réserve de clôture. Elle s’appuie sur la section [Vagues parallèles](todo-priorites.md#vagues-parallèles) et sur la [revue du 17 décembre](revue-2026-12-17.md).

```powershell
pwsh -NoProfile -File .\docs\action-plan\lancer-implementation-claude.ps1 -Minutes 240
pwsh -NoProfile -File .\docs\action-plan\lancer-implementation-claude.ps1 -Simulation   # mission et commande, sans appel
pwsh -NoProfile -File .\docs\action-plan\test-implementation-claude.ps1                 # recette hors ligne
```

Options : `-Objectif INT-015` restreint le périmètre, `-Agents` vaut 1 à 6, `-Model` et `-Effort` règlent le modèle de A0 et des sous-agents (`claude-sonnet-5-5` et medium par défaut), `-Permissions` vaut auto par défaut, `-Edgee` passe par `edgee launch claude`. Le lanceur refuse de démarrer si la TODO ou le plan ont des changements non commités. Il partage le verrou des lanceurs Codex. Chaque vague écrit `sortie-N.json`, avec le coût et l’identifiant `claude --resume`, et `session-N.md` dans `target/priorites/`. Le rapport déclare tous les commits dans `JALONS:`. Un commit non déclaré, une fusion ou un fichier de notice font échouer le contrôle.

Pour reprendre la réalisation jusqu’à la livraison, utiliser la [procédure d’exécution V1](execution-v1.md). Elle couvre les worktrees à récupérer, les vérifications de lancement et la mise à jour du suivi à chaque intégration.

1. Ouvrir le [tableau de bord](implementation-plan.md) et repérer le lot concerné.
2. Vérifier les [prérequis](dependencies.md) puis demander la réservation au coordinateur selon les [règles de travail](agent-coordination.md).
3. Consulter la [matrice de traçabilité](../requirements/traceability-matrix.md) pour relier chaque résultat à ses critères et décisions.
4. Retourner les preuves à A0. Le [rapport documentaire](documentation-review.md) concerne la préparation du projet uniquement.

[Priorités produit](implementation-plan.md#priorités-produit-du-16-décembre-2026) — Après INT-014, consulter la passation pour les évaluations de modèles et INT-015. Les six tâches V2 sont exclues des compteurs de livraison V1.
