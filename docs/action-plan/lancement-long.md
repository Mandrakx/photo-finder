# Exécuter le plan de Photo Finder par jalons

Depuis la racine du dépôt, ouvrir un terminal PowerShell 7 indépendant pour les sessions longues. La commande de référence prévoit 60 minutes, dont 12 de clôture.

```powershell
pwsh -NoProfile -File .\docs\action-plan\lancer-implementation.ps1 -Minutes 60
```

Sans `-Minutes`, le budget est de 90 minutes. La réserve vaut 20 % du budget arrondis à la minute supérieure, avec un maximum de 15 minutes. Le compteur démarre avant les contrôles d’accès. Une fois la réserve atteinte, le lanceur laisse la session active se terminer et refuse d’en démarrer une autre. Le temps réel peut dépasser l’objectif. Depuis une commande intégrée plafonnée à une heure, préférer le [lanceur borné](lancer-priorites.ps1) de 45 minutes.

## Choisir le périmètre

- `-Objectif Visible` traite les seuls jalons visibles. La simulation affiche les [parcours encore ouverts](todo-priorites.md#parcours-visibles). Chaque session relit les cases et choisit la première action réalisable. Le lanceur court applique la même priorité. Si toutes les actions restantes sont bloquées, conserver la reprise et arrêter. Les licences restent en pause dans tous les modes.
- `-Objectif V1` élargit explicitement le périmètre. A0 traite en priorité l’indexation, les descriptions, les tags et la recherche, puis les autres tâches V1 accessibles selon le [plan](implementation-plan.md). Une tâche en revue ou bloquée exige les preuves indiquées dans la passation.
- `-Objectif INT-015` est le choix par défaut du lanceur long. Chaque nouvelle session lit la file INT-015 et les notes du précédent jalon. INT-014 est livré. La [passation](passation.md) documente les essais de modèles, leurs limites et les branches à examiner.
- Chaque session démarre par un nouveau `edgee launch codex exec` avec GPT-6.2 Astra en effort medium par défaut. Utiliser `-Modele gpt-6.2-sol` pour GPT-6.2 Sol en effort medium. Le texte multiligne passe en UTF-8 par l’entrée standard. `--approve-for-me` conserve le bac à sable de travail et la revue automatique des actions soumises à approbation. Un refus, un quota ou une panne peut écourter la session.

## Vérifier avant une longue exécution

Ces commandes se passent d’appel au modèle. La recette hors ligne initialise un dépôt de test distinct dans les fichiers temporaires.

```powershell
./docs/action-plan/lancer-implementation.ps1 -Minutes 60 -Simulation
./docs/action-plan/lancer-implementation.ps1 -VerifierAcces
./docs/action-plan/test-implementation.ps1
```

La simulation affiche le modèle, les dates UTC et la consigne. Le contrôle d’accès exécute des sondes temporaires dans les dossiers de développement et vérifie l’ouverture en écriture des documents de suivi sans en modifier le contenu. Git vérifie séparément les droits au moment des opérations. Le verrou exclusif est partagé avec `lancer-priorites.ps1`. Le fichier `target/priorites/session.lock` peut subsister après fermeture. Seule l’ouverture exclusive signale une session active.

## Règles de reprise

Une session livre un seul jalon cohérent. A0 peut répartir des volets indépendants entre trois sous-agents dans des worktrees distincts. A0 contrôle les tests, récupère les travaux, libère les intervenants et crée le commit local sur la branche de départ. Le commit contient aussi la case du jalon et ses notes dans le [TODO](todo-priorites.md). Un sous-jalon tel que `OBJ-001-A` permet d’enregistrer une avancée vérifiée en gardant ouverte la tâche parente. Le SHA complet figure dans le rapport produit après le commit.

En mode Visible, un jalon doit correspondre à une case ouverte, inclure du code applicatif et préciser dans le rapport `VISIBLE: geste effectué → résultat observé`. Inscrire la commande ou les étapes de recette dans `TESTS` et dans la note de reprise. Le terminal et le journal récapitulent le résultat. La clôture demande toutes les cases cochées et INT-015 validé dans Git. Les contrôles de rapport sont propres au lanceur long.

Chaque exécution conserve ses fichiers locaux dans `target/priorites/<date-UTC>-<PID>/`. `etat.txt` récapitule la progression, `session-N.md` donne le bilan du jalon, `activite-N.log` et `sortie-N.log` conservent les flux. Le terminal indique toutes les minutes le temps écoulé sur l’ensemble de l’exécution. Le contexte suivant reçoit le dernier identifiant et relit les fichiers du projet.

| Statut | Décision du lanceur |
|---|---|
| JALON_VALIDE | Vérifier le nouveau HEAD, son parent unique, son titre, la case et les quatre champs de reprise dans la TODO commitée et locale. Continuer si la cible reste ouverte et le budget disponible. |
| OBJECTIF_ATTEINT | Vérifier la cible dans le plan commité et terminer avec le code 0. |
| A_REPRENDRE | Arrêt normal avec travail restant, code 0. |
| BLOQUE | Arrêt avec motif et code 2. |

Un rapport incohérent provoque une erreur. Un échec d’Edgee transmet son code. Le contrôle automatique porte sur les preuves écrites et la structure Git. La pertinence des tests et l’unité fonctionnelle du commit relèvent de la revue A0.

Après interruption, comparer `git status --short --branch`, `git worktree list`, `git log -3 --oneline` et le dernier rapport. Préserver les fichiers en cours et relancer la même commande. Si le jalon est commité mais que le rapport manque, vérifier le commit et ses notes avant de poursuivre.

## Qualification LON-001 du 17 décembre 2026

La commande de simulation a réservé 12 minutes sur 60. La recette hors ligne a contrôlé le verrou commun, les codes de retour, les rapports invalides, la fin de budget et les fins de ligne CRLF et LF.

Deux sessions Edgee réelles dans un dépôt synthétique ont produit deux commits successifs, `8af9bba` puis `1be10dd`, sur un exemple UTF-8. Le second contexte a vérifié la note du premier avant de compléter l’exemple. Trois points de progression sont apparus à une minute d’intervalle. Le lanceur a constaté l’objectif atteint et terminé avec le code 0 après 3 minutes et 1 seconde. Ces identifiants de recette appartiennent au dépôt temporaire. La qualification de la recherche enrichie de Photo Finder reste dans le plan produit.
