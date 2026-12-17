# Piloter le développement

Pour enchaîner des jalons avec un contexte neuf, lancer depuis un terminal PowerShell 7 externe la commande suivante. [Guide du lanceur long](lancement-long.md) · [TODO parallèle](todo-priorites.md)

```powershell
pwsh -NoProfile -File .\docs\action-plan\lancer-implementation.ps1 -Minutes 60
```

Par défaut, les deux lanceurs suivent les [parcours visibles](todo-priorites.md#parcours-visibles), depuis les miniatures jusqu’à la recherche par contenu. Le mode `-Simulation` affiche la consigne et le budget. Le mode `-VerifierAcces` contrôle les écritures. Ces deux modes sont disponibles hors modèle. Les quatre premiers parcours sont livrés. Pour travailler sur les prérequis des trois parcours IA encore en attente, ajouter `-Objectif INT-015`. [Prochaine action](todo-priorites.md#reprise-après-la-galerie-locale)

Pour une commande intégrée limitée à une heure, `./docs/action-plan/lancer-priorites.ps1` conserve le mode borné de 45 minutes. Les deux lanceurs partagent le même verrou. [Incident de délai](post-mortem-timeout-priorites-2026-12-17.md)

Pour reprendre la réalisation jusqu’à la livraison, utiliser la [procédure d’exécution V1](execution-v1.md). Elle couvre les worktrees à récupérer, les vérifications de lancement et la mise à jour du suivi à chaque intégration.

1. Ouvrir le [tableau de bord](implementation-plan.md) et repérer le lot concerné.
2. Vérifier les [prérequis](dependencies.md) puis demander la réservation au coordinateur selon les [règles de travail](agent-coordination.md).
3. Consulter la [matrice de traçabilité](../requirements/traceability-matrix.md) pour relier chaque résultat à ses critères et décisions.
4. Retourner les preuves à A0. Le [rapport documentaire](documentation-review.md) concerne la préparation du projet uniquement.

[Priorités produit](implementation-plan.md#priorités-produit-du-16-décembre-2026) — Après INT-014, consulter la passation pour les évaluations de modèles et INT-015. Les six tâches V2 sont exclues des compteurs de livraison V1.
