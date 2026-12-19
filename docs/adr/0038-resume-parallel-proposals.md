# ADR-0038 — Reprendre les propositions lorsque main avance

**Statut** — Retenu pour PLAN-EXEC-REPRISE-VAGUE.

Une vague parallèle peut se terminer pendant qu’une intégration indépendante avance `main`. Les préparations réussies conservent leur base et leurs preuves dans leurs worktrees.

Le lanceur publie chaque proposition dès sa préparation réussie. Il mémorise son commit, sa base, ses chemins réservés, son worktree et son rapport. À la frontière de revue, une avance de `main` déclenche une comparaison des changements depuis la base pour chaque proposition. Le lanceur relit aussi le plan, les prérequis et le registre. Il conserve les propositions compatibles pour A0 et signale les recouvrements et les changements de prérequis avec leur motif.

Un checkout modifié, une opération Git en cours, une réservation active ou une base divergente suspend la revue. Après vérification du checkout, la reprise recontrôle les propositions enregistrées. A0 vérifie de nouveau le checkout, la base, les réservations et les prérequis avant chaque intégration. Les tests applicables et les preuves intégrées dans Git restent nécessaires pour valider un lot.

[ADR-0036 · Pilotage local](0036-local-launcher-control.md) · [ADR-0037 · Préparation parallèle](0037-parallel-launcher-waves.md) · [Spécification du lanceur](../requirements/lanceur-plan-unique.md#préparation-parallèle)
