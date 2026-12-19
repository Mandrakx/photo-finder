# Piloter le développement

Le [plan d’action unique](plan-action-unique.md#état-au-19-décembre-2026) donne l’état actuel, le prochain critère et les principales fonctionnalités restantes. Pour afficher le prochain lot sans lancer de session, exécuter `pwsh -NoProfile -File .\docs\action-plan\lancer-plan-unique.ps1 -Simulation` depuis la racine.

Le [plan d’implémentation parallèle](implementation-parallele.md) répartit toutes les fiches V1 ouvertes, propose trois voies de démarrage et indique où leurs travaux se rejoignent. Le [rapport de couverture](revue-couverture-exigences.md) relie les exigences, les recettes et les lots réellement lus par le lanceur.

```powershell
pwsh -NoProfile -File .\docs\action-plan\lancer-plan-unique.ps1 -Parallele -Simulation
pwsh -NoProfile -File .\docs\action-plan\lancer-plan-unique.ps1 -Parallele
```

Le mode parallèle prépare jusqu’à trois lots compatibles en worktrees isolés et peut remplir la vague avec des lots indépendants des jalons suivants. Le checkout de départ doit être propre pour une vague réelle. Une seule session A0 revoit et intègre les propositions. La commande de pause reste `-Pause` et la reprise parallèle utilise `-Parallele -Reprendre`.

## Plans spécialisés

Le [plan du menu contextuel de la visionneuse](plan-menu-contextuel-visionneuse.md) détaille les travaux ouverts pour les favoris, les albums et l’identification sur la photo active.

Le [plan d’association rapide et en masse des visages](plan-association-rapide-visages.md) détaille la refonte ergonomique de l’écran Personnes (sélection par balayage/lasso, barre flottante, rail latéral drag & drop et grille « À vérifier »).

## Lanceurs spécialisés

La série `lancer-tous-les-plans.ps1` enchaîne les lanceurs historiques. Les vagues de la table ci-dessus sont exécutées par `lancer-plan-unique.ps1 -Parallele`.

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
