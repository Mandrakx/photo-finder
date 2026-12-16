# Piloter le développement

Pour une session de 45 minutes sur l’import, les descriptions, les tags et la recherche, suivre le [TODO parallèle](todo-priorites.md) et lancer `./docs/action-plan/lancer-priorites.ps1` dans PowerShell 7. Ajouter `-Apercu` pour lire la mission avant exécution.

Dans la commande intégrée, le lanceur vise 45 minutes et impose une limite de secours à 50 minutes. Pour 90 minutes, ouvrir un terminal PowerShell indépendant dans le dépôt et exécuter `./docs/action-plan/lancer-priorites.ps1 -TerminalLocal -Minutes 90`. Le commutateur confirme le choix du terminal. Il ne modifie aucune limite de l’hôte. Les journaux de chaque session sont dans `target/priorites/`. [Post-mortem du délai du 17 décembre](post-mortem-timeout-priorites-2026-12-17.md)

Pour reprendre la réalisation jusqu’à la livraison, utiliser la [procédure d’exécution V1](execution-v1.md). Elle couvre les worktrees à récupérer, les vérifications de lancement et la mise à jour du suivi à chaque intégration.

1. Ouvrir le [tableau de bord](implementation-plan.md) et repérer le lot concerné.
2. Vérifier les [prérequis](dependencies.md) puis demander la réservation au coordinateur selon les [règles de travail](agent-coordination.md).
3. Consulter la [matrice de traçabilité](../requirements/traceability-matrix.md) pour relier chaque résultat à ses critères et décisions.
4. Retourner les preuves à A0. Le [rapport documentaire](documentation-review.md) concerne la préparation du projet uniquement.

[Priorités produit](implementation-plan.md#priorités-produit-du-16-décembre-2026) — Commencer par IDX-005, IDX-006 et AI-004 puis livrer INT-014 et INT-015. Les six tâches V2 sont exclues des compteurs de livraison V1.
