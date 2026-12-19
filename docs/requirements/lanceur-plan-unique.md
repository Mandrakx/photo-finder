# Spécification du lanceur du plan d’action unique

**Périmètre.** Outil de développement de Photo Finder sous Windows. Le lanceur conduit le plan U01 à U12, un lot à la fois, depuis la sélection du prochain résultat jusqu’au rapport de l’agent. Cette spécification décrit la version courante du lanceur ; l’historique Git des scripts cités en donne les révisions. Elle complète les 76 exigences produit. [Plan piloté](../action-plan/plan-action-unique.md) · [Lanceur PowerShell](../action-plan/lancer-plan-unique.ps1)

La section 9 décrit le pilotage ajouté par PLAN-EXEC-PILOTAGE.

## 1. Responsabilités et prérequis

| Acteur | Responsabilité |
|---|---|
| Opérateur | Choisir le checkout de lancement, démarrer, simuler, demander une pause ou reprendre. Lancer depuis le checkout de la branche `main`, où A0 intègre. Fournir PowerShell 7.2+, Git, le client du moteur choisi (Codex avec un accès OpenAI, ou Claude Code avec un accès Anthropic) autorisé au modèle. |
| Lanceur | Lire le plan, sélectionner un lot, préparer la mission, exécuter le moteur d’agent choisi (Codex ou Claude), conserver les flux, mesurer les résultats intégrés et décider de la suite. |
| Agent A0 | Vérifier les prérequis, le budget et les réservations, reprendre le worktree pertinent, implémenter et vérifier le résultat, intégrer localement sur `main`, mettre à jour les preuves et libérer la réservation. |
| Contrôleur de tests | Exécuter la commande native choisie par A0 dans le checkout à vérifier, conserver les preuves et décider si un succès antérieur peut être réutilisé. |

La racine du dépôt est calculée depuis l’emplacement du lanceur. Le plan, le registre et les fiches doivent être disponibles à leurs chemins versionnés. Les tests emploient des données synthétiques ou des copies isolées. Les originaux et leurs dossiers restent en lecture seule, y compris pour les métadonnées et les fichiers annexes. [Règles de contribution](../../AGENTS.md) · [Immutabilité des originaux](11-non-functional/original-files-immutability.md) · [Contrat fichiers](12-interfaces/filesystem-access-contract.md)

## 2. Interface opérateur

Depuis la racine du checkout, dans PowerShell 7 :

```powershell
$lanceur = '.\docs\action-plan\lancer-plan-unique.ps1'
& $lanceur -Simulation
```

| Appel | Effet attendu |
|---|---|
| `& $lanceur` | Démarre au premier jalon ouvert. Une pause déjà enregistrée empêche le départ d’un lot. |
| `& $lanceur -Simulation` | Affiche les jalons ouverts, puis le contexte du lot disponible retenu à partir des prérequis intégrés dans Git. Termine avant le lancement du client, la création des journaux et la prise du verrou. |
| `& $lanceur -Pause` | Depuis une autre console, crée ou réécrit le marqueur persistant `target/plan-unique/pause`, même si le lanceur est arrêté. Une mission déjà engagée termine son exécution. |
| `& $lanceur -Arreter` | Demande l'interruption des processus enfants en cours. Les worktrees et les journaux sont conservés. Le marqueur `target/plan-unique/arret` bloque la reprise jusqu'à son retrait explicite après inspection des travaux. |
| `& $lanceur -Reprendre` | Pour un plan ouvert, prend le verrou, retire le marqueur s’il existe et relit le premier jalon ouvert. Les résultats Git et les rapports précédents servent de point de reprise. |
| `& $lanceur -Effort medium` | Fixe l’effort pour cette exécution. Valeurs admises : `auto` (défaut), `low`, `medium`, `high`. Compatible avec `-Reprendre`. |
| `& $lanceur -Moteur claude` | Choisit le moteur d’agent : `codex` (défaut) ou `claude`. Il s’applique aux préparations parallèles comme à la session A0, et se combine avec `-Reprendre`, `-Parallele`, `-Effort` et `-Modele`. |
| `& $lanceur -Modele <nom>` | Remplace le modèle par défaut du moteur : `gpt-6.2-sol` pour Codex, `claude-sonnet-5-5` (Sonnet 5.5) pour Claude. |
| `& $lanceur -Simulation -RuntimeModeles <chemin>` | Vérifie les modèles du prochain lot lorsqu’il s’agit de U06.2. Le même chemin peut être fourni au démarrage ou à la reprise. |

Simulation, demande de pause et reprise sont des modes distincts. Un plan intégralement coché termine l’appel d’exécution avant la création d’une session. Pendant une exécution, le lanceur détient un accès exclusif à `target/priorites/session.lock`. Une exécution hors de la branche `main` est refusée avant la prise du verrou. Une seconde exécution dans le même checkout échoue à la prise du verrou avec un message qui le signale. Un fichier de verrou déjà présent peut être rouvert après libération. Le marqueur de pause est consulté avant chaque nouvelle mission, y compris une relance. La pause prend donc effet à la frontière du lot. Les compteurs de stagnation, de relance et de diagnostic sont propres à chaque invocation.

À chaque invocation, avant de traiter son mode (`-Etat`, `-Demande`, `-Avis`, `-Pause`, `-Arreter`, `-Simulation` ou exécution), le lanceur affiche un contrôle rapide dans la console. Il signale la branche et l’état du checkout, la disponibilité du moteur choisi, le verrou et les marqueurs pause/arrêt, puis le premier jalon ouvert. La simulation affiche ensuite le lot disponible et, avec `-Parallele`, la vague ou le repli séquentiel proposé. Pour U06.2, il vérifie rapidement la présence des fichiers et la structure du manifeste ; la vérification des empreintes et la sonde Python/OpenCV restent avant la mission. Ces diagnostics n’empêchent pas le mode demandé. L’accès au compte et au modèle distant est vérifié par le client au lancement. Après chaque session réussie, la console annonce séparément chaque critère nouvellement validé dans Git ; si rien n’a été validé, elle le signale aussi.

### Modèles requis pour U06.2

Le lanceur vérifie les modèles en simulation et avant toute mission U06.2. Le runtime local est attendu sous `target/plan-unique/modeles-u06.2/worker-runtime` par défaut. Il contient `python.exe`, les dépendances Python et OpenCV du worker, les poids YuNet (`yunet/model.onnx`) pour la bascule et la paire entraînée suivante.

| Modèle | Fichier de référence dans InsightFace `buffalo_l` | Emplacement dans `worker-runtime` |
|---|---|---|
| SCRFD à cinq repères | `det_10g.onnx` | `scrfd/model.onnx` |
| ArcFace, vecteur de 512 composantes | `w600k_r50.onnx` | `arcface/model.onnx` |

Dans `worker-runtime/modeles-recette.json`, renseigner une entrée `scrfd` et une entrée `arcface`, chacune avec les champs `sha256` (64 chiffres hexadécimaux), `provenance` (source de la version fournie) et `usage` (référence à l’autorisation couvrant la recette). Le lanceur contrôle les champs, compare les empreintes des fichiers, écarte les deux graphes synthétiques connus du dépôt et exécute les workers SCRFD et ArcFace sur une image générée en mémoire. La déclaration d’usage relève de l’opérateur. La recette WebView2 reste à passer avec des copies annotées adaptées aux modèles entraînés. [Point de reprise U06.2](../action-plan/plan-action-unique.md) · [Paquets ONNX InsightFace](https://github.com/deepinsight/insightface/blob/master/server/docs/user-guide.md)

### Préparation parallèle

`-Parallele` est compatible avec l’exécution, `-Reprendre` et `-Simulation`. La simulation lit la [table des lots exécutables](../action-plan/implementation-parallele.md#lots-exécutables-par-le-lanceur) sans créer de branche, worktree ou journal. Elle forme la vague à partir du même premier lot disponible et des mêmes prérequis intégrés dans Git que l’exécution. Sans ce paramètre, la sélection reste séquentielle.

- Le lanceur part du prochain critère disponible. Il retient jusqu’à trois critères déclarés dont les prérequis sont validés, les chemins disjoints et les ressources exclusives distinctes. Il examine d’abord les préparations du jalon sélectionné, puis celles des jalons suivants pour remplir les créneaux, y compris si l’objectif prioritaire est une mission séquentielle. U00 ouvert conserve la priorité exclusive. Les chemins sont comparés sans distinction de casse, y compris les recouvrements parent/enfant. Un critère absent de la table des préparations parallèles forme une frontière séquentielle dans son jalon. Avec moins de deux lots compatibles, A0 traite le lot disponible en séquence.
- Avant une vague réelle, le checkout de départ doit être propre et le registre sans réservation active. Si l’une de ces conditions manque avant la vague, le lanceur affiche le motif et traite le lot disponible en séquence avec les règles de réservation habituelles. Sous le même verrou, le lanceur crée une branche de travail par lot et des worktrees à la même base. Il démarre les préparations Codex en parallèle avec un budget de 30 minutes par préparation. Chaque emplacement de la vague dispose de son répertoire Cargo, `target/parallele-1` à `target/parallele-3`, distinct des préparations simultanées et réutilisé d’une vague à l’autre. Les recettes GPU et celles qui exigent le premier plan Windows restent en intégration. Le journal des sessions enregistre les chemins, la base, l’échéance et les sorties de chaque préparation, puis son code, l’état de son rapport et son statut (`proposition` ou `ecarte`). Chaque préparation ajoute une ligne `phase: preparation` à `mesures.jsonl`.
- Pour proposer un résultat à A0, il faut un rapport exploitable et un worktree propre avec un seul commit, directement issu de la base commune. Le lanceur contrôle les chemins du diff et écarte les changements hors réservation. Il conserve le SHA complet, la base, la réservation, le worktree et le rapport de chaque proposition dans `etat.json`.
- Si `main` avance pendant une vague, le lanceur relit le plan, les prérequis et le registre à la révision courante. Il écarte seulement les propositions devenues incompatibles, notamment lorsque le diff depuis leur base recoupe un chemin réservé. Il conserve les worktrees et transmet à A0 les motifs d’exclusion. Un checkout modifié, une opération Git en cours, une réservation active ou une base qui n’est plus ancêtre de `main` suspend la revue. Après remise en état, `-Reprendre -Parallele` recontrôle et réutilise les propositions enregistrées. Pour une vague terminée par une ancienne version, le lanceur retrouve le commit à partir des mesures de préparation réussies correspondant à l’état précédent. Voir [ADR-0038](../adr/0038-resume-parallel-proposals.md).
- Une seule session A0 reçoit les propositions et les examine dans l’ordre du plan. Elle recontrôle le diff et les recouvrements avec les changements déjà intégrés avant chaque application, puis passe les tests et la recette concernés. Elle seule intègre et coche un résultat. Le lanceur préserve les worktrees et leurs journaux, y compris en cas d’échec. La pause s’applique après la vague et sa revue. Si une invocation s’arrête avant l’intégration, les branches restent disponibles pour revue.
- La console affiche le démarrage et le résultat de chaque préparation. Tant qu’un lot tourne, elle récapitule environ toutes les 30 secondes le temps écoulé depuis le démarrage du lanceur et l’état de chaque lot. Les événements émis par Codex sont lisibles dans les journaux pendant l’exécution.
- Le contrôle rapide de démarrage et l’annonce des critères validés dans la console s’appliquent à tous les modes du lanceur.
- Au démarrage de la session A0, la console affiche le critère, le moteur et le mode de travail. Si `-Parallele` est demandé mais que la session traite un lot seul, le message indique pourquoi.

## 3. Sélection du lot et préparation de la mission

Le fichier de travail peut commencer par U00, suivi d’exactement une ligne de jalon pour chaque identifiant de U01 à U12, dans cet ordre. Le format reconnu commence par `- [ ] **U06 —` pour un jalon ouvert et `- [x] **U06 —` pour un jalon clos. Un ordre invalide, une omission d’un jalon obligatoire ou un doublon interrompt la lecture. Le premier jalon ouvert détermine la section à examiner. U00 est réservé aux corrections prioritaires et passe avant les jalons produit en simulation comme en exécution. La section finit au prochain jalon ou titre de niveau deux.

| Champ du contexte | Source et règle |
|---|---|
| Objectif | Premier critère numéroté ouvert de la section, sous la forme `  - [ ] **U06.1**`. À défaut, ligne du jalon. L’objectif actuel prime sur une ancienne passation. |
| Prérequis | Identifiants de fiches cités explicitement dans le jalon et l’objectif. Pour chaque en-tête correspondant du plan d’implémentation, première ligne « Prérequis — » trouvée parmi les douze lignes suivantes, avant la prochaine fiche. A0 vérifie les dépendances applicables. |
| Révision et preuves | SHA court de `HEAD` et deux dernières lignes de la section commençant par deux espaces, un tiret, un espace et du texte en gras. |
| Réservations | Lignes du registre de travail portant `IN_PROGRESS`, tous jalons confondus. |
| Passation | Dernier rapport non vide du même jalon, par ordre décroissant de nom. Dix dernières lignes, réduites aux 3 000 derniers caractères si nécessaire, avec le nom du rapport en cas de troncature. |

Chaque session doit grouper les modifications, tests et mesures nécessaires à un résultat observable. La mission demande une intégration locale, un rapport bref avec SHA, preuves, limites et point de reprise, et la validation d’un critère avant de le cocher. A0 consulte les sections complémentaires nécessaires et évite les lanceurs imbriqués. Le budget de la tâche relève de la coordination. Le lanceur mesure les tokens et le temps écoulé sans imposer de plafond de tokens ni de durée maximale. [Construction du contexte](../action-plan/contexte-lot.ps1) · [Fiches d’implémentation](../action-plan/implementation-plan.md) · [Registre](../action-plan/agent-coordination.md)

## 4. Exécution du moteur d’agent et choix de l’effort

Le lanceur appelle directement le client du moteur choisi. Il recherche d’abord l’exécutable natif (`codex.exe` ou `claude.exe`). Pour une installation npm, il localise le shim (`codex.cmd` ou `claude.cmd`), puis exécute son point d’entrée (`node_modules/@openai/codex/bin/codex.js` ou `node_modules/@anthropic-ai/claude-code/cli.js`) avec le `node.exe` adjacent ou celui du PATH. Un client introuvable produit une erreur qui le nomme, avant la prise du verrou. Le lanceur ne bascule jamais vers l’autre moteur. Edgee ne participe pas à cette chaîne.

Codex utilise le fournisseur `openai` et écrit lui-même le rapport :

```text
codex exec --json --model gpt-6.2-sol -c model_provider="openai" -c model_reasoning_effort="<effort>" --approve-for-me --cd <racine> --output-last-message <rapport.md> -
```

Claude Code n’a pas d’option équivalente à `--output-last-message`. Le lanceur écrit le rapport avec le texte de l’événement final `result` de stdout. Si cet événement signale une erreur (`is_error`), son texte devient le motif d’échec. Le mode de permission `auto` donne l’autonomie demandée à l’agent, et chaque appel d’outil reste soumis au classifieur de Claude Code.

```text
claude -p --output-format stream-json --verbose --model claude-sonnet-5-5 --effort <effort> --permission-mode auto
```

Les arguments sont transmis séparément. La mission est écrite en UTF-8 sur l’entrée standard puis le flux est fermé. Le processus enfant travaille à la racine du dépôt, ou dans le worktree de sa préparation. Ses sorties standard et d’erreur sont collectées séparément et vidées avant la lecture du rapport. Le lanceur conserve les options pytest héritées et y ajoute `-p no:cacheprovider`. La console affiche le cumul des tâches validées depuis le démarrage du lanceur au départ de la session A0, environ chaque minute pendant l’attente et après chaque session qui intègre des résultats. Les points d’étape de la préparation parallèle affichent également ce cumul. Le temps affiché au départ et pendant les préparations et les sessions A0 est mesuré depuis le démarrage du processus du lanceur, avec des heures cumulées au-delà de 24 heures. Chaque identifiant validé selon la section 5 compte une fois par exécution, y compris les résultats des autres jalons intégrés après une vague.

En mode automatique, une nouvelle exécution commence en `medium`. Une ligne autonome `EFFORT_SUIVANT=low` demande `low` pour le prochain lot du même jalon lorsqu’une modification est bornée et son test connu. Un rapport ordinaire sans cette directive, y compris avec `EFFORT_SUIVANT=medium`, conduit à `medium`. Le passage normal au jalon suivant rétablit `medium`. Un diagnostic documenté peut ouvrir une session en `high` selon les règles ci-dessous. En mode fixe, l’effort choisi s’applique à tous les lots.

## 5. Rapport, erreurs et décision de poursuite

Les marqueurs du rapport sont reconnus sur une ligne autonome. Après la fin du processus et la collecte des flux, le lanceur journalise son code, l’état du rapport et les résultats Git. Il applique les décisions suivantes dans cet ordre.

| Situation | Décision |
|---|---|
| Code de sortie non nul | Lire la dernière erreur structurée reconnue sur stdout, ou à défaut les huit dernières lignes de stderr. Une mention de `429`, `502`, `503`, `504`, `529`, `overloaded`, `connection reset`, `stream disconnected` ou `temporarily unavailable` autorise une seule relance après deux secondes. Au second échec consécutif, ou pour une autre cause, lever une erreur avec les chemins des journaux. |
| Code zéro et rapport absent, vide ou composé d’espaces | Signaler la passation manquante et reporter le lot s’il reste ouvert. Les résultats déjà validés dans Git restent acquis. |
| `BLOCAGE_EXTERNE` | Reporter le lot encore ouvert pour cette exécution et indiquer le rapport. A0 y consigne l’obstacle documenté et la condition de reprise. |
| `DIAGNOSTIC_REQUIS` | A0 documente le test qui échoue, le diff et les hypothèses éliminées. En mode automatique, demander une session `high` sur ce lot puis le reporter au second diagnostic. En mode fixe, reporter le lot dès le premier diagnostic. |
| Prérequis opérationnel de U06.2 indisponible | Reporter U06.2 et publier les modèles ou fichiers attendus. |
| Rapport ordinaire avec un progrès intégré ou passage à un autre lot | Remettre le compteur de stagnation à zéro. |
| Trois sessions ordinaires consécutives sans nouveau résultat intégré sur le même lot | Reporter ce lot pour l’exécution en cours et indiquer le dernier rapport. |

Avant chaque session, le lanceur vérifie les prérequis déclarés dans la [table des lots](../action-plan/implementation-parallele.md) à partir des critères cochés et fiches V1 `DONE` dans Git. Il remonte les dépendances d’un prérequis ouvert jusqu’à une fiche V1 `TODO` ou `REVIEW` ou à un critère du plan dont les prérequis sont satisfaits. Ce travail devient la prochaine mission A0. Des lots déclarés et indépendants peuvent être préparés dans une vague avant cette session. Le lanceur lui donne son propre rapport et indique le lot à débloquer dans la console, la simulation, `-Etat` et les mesures de session. Une fois la validation intégrée dans Git, la sélection reprend au lot qui attendait et recalcule ses prérequis.

Les fiches suspendues ou réservées et les lots reportés pour l’exécution courante sont laissés en attente. Un prérequis inconnu ou une chaîne cyclique laisse aussi son lot dépendant en attente. Le lanceur examine alors les autres branches des dépendances, puis les lots ultérieurs dont les prérequis sont déclarés et satisfaits. Les motifs et les chemins des rapports restent consultables dans `-Etat` et l’historique. Si des tâches restent ouvertes et qu’aucune ne peut avancer, le lanceur sort en état `en_attente`. Une nouvelle invocation réévalue les lots reportés. Un arrêt demandé, une opération Git en cours ou une erreur du moteur bloquant l’exécution garde son traitement distinct.

La sélection du travail lit le checkout courant. **La mesure du progrès lit les documents intégrés dans Git à `HEAD`.** Pour un jalon à critères numérotés, elle compare les critères cochés avant le lot et à la révision observée. Pour un jalon sans critères numérotés, elle compare les actions `Uxx-…` du registre intégrées en `DONE`. Elle ajoute l’identifiant du jalon si sa case est nouvellement cochée dans Git. Cette lecture ne dépend que de l’identifiant, car la sortie de Git est décodée avec la page de code de la console. Une simple affirmation dans le rapport ne suffit pas pour compter une validation. Une erreur de préparation (plan illisible, Git, CLI absent, verrou occupé) peut intervenir avant la création des mesures de session. À la sortie, le lanceur libère les flux et le verrou détenus. Si son nettoyage rencontre un enfant encore actif, il en termine l’arbre de processus.

## 6. Exécution des contrôles et réutilisation des preuves

Le contrôleur s’appelle depuis le checkout à vérifier. A0 choisit le test ciblé pendant la modification, puis la suite applicable à l’intégration et la recette utilisateur explicite, y compris un test ignoré par défaut si le critère l’exige. [Contrôleur PowerShell](../action-plan/controler-lot.ps1)

```powershell
& .\docs\action-plan\controler-lot.ps1 -Phase Integration -Commande cargo -Arguments @('test','--locked','--offline','-p','photo-finder-catalog')
```

| Paramètre | Contrat |
|---|---|
| `-Phase` | Obligatoire. `Cible`, `Integration` ou `Recette`. |
| `-Commande`, `-Arguments` | Exécutable natif obligatoire et tableau d’arguments facultatif, vide par défaut. Le répertoire courant est conservé. |
| `-ContexteStable` | Signature fournie par l’appelant lorsque les dépendances, modèles, entrées externes et conditions de recette sont identifiés. Omettre la signature lorsque ces éléments peuvent varier. |
| `-Rejouer` | Force l’exécution, y compris pour une recette qui exige une répétition. Une preuve existante pour la clé est invalidée avant le rejeu. |

Le contrôleur redirige l’ensemble des sorties vers un journal local. Le code zéro produit un résumé de succès. Un autre code restitue les seize dernières lignes puis lève une erreur avec la phase, la révision et le chemin du journal. Chaque exécution achevée écrit aussi un enregistrement JSON avec révision, répertoire, commande, arguments, contexte, phase, code et chemin du journal.

Une preuve peut être réutilisée uniquement avec un contexte stable explicite, un checkout propre (fichiers non suivis compris), une preuve de succès correspondante et son journal encore présent. La clé SHA-256 couvre l’arbre Git, le répertoire courant, la phase, le chemin et la date de modification de l’exécutable, les arguments ordonnés, le contexte et les variables d’environnement triées par nom. Les fichiers ignorés, poids de modèles ou entrées externes relèvent de la signature fournie. Après succès, le contrôleur recalcule la clé et publie la preuve par renommage si elle reste identique. Un contrôle échoué conserve son diagnostic. Il ne publie aucune preuve de succès.

## 7. Fichiers et interprétation des mesures

Les chemins ci-dessous sont relatifs à la racine du checkout de lancement. Les journaux du contrôleur appartiennent au checkout où le test s’exécute.

| Chemin | Contenu et utilisation |
|---|---|
| `target/priorites/session.lock` | Verrou exclusif détenu pendant l’exécution. |
| `target/plan-unique/pause` | Signal persistant entre deux invocations. |
| `target/plan-unique/<session>.md` | Dernier message de l’agent. L’identifiant de session associe l’horodatage local `yyyyMMdd-HHmmss-fff`, le PID du lanceur et le jalon. |
| `target/plan-unique/<session>.stdout.log` et `.stderr.log` | Événements JSONL du CLI et diagnostics bruts dans deux fichiers du même lot. |
| `target/plan-unique/sessions.log` | Résumé horodaté en UTC : jalon, moteur, modèle, effort, code, état du rapport et chemins associés. |
| `target/plan-unique/mesures.jsonl` | Un objet par tentative arrivée à l’étape de mesure, y compris une tentative qui doit être relancée. |
| `target/plan-unique/controles/` | Journaux `<phase>-<GUID>.log`, métadonnées `.log.json` et preuves réutilisables `<clé>.json`. |

| Champs de `mesures.jsonl` | Signification |
|---|---|
| `session`, `phase`, `jalon`, `objectif` | Identifiant local du lot, phase (`preparation`, `realisation_integration` ou `revue_integration`), jalon sélectionné et texte de l’objectif. |
| `lot`, `statut` | Préparations seulement : critère préparé et statut final du lot. Leur `valides` reste vide ; seule A0 valide. |
| `depart`, `fin`, `valides` | SHA courts initial et final, tableau des identifiants validés selon la section 5. |
| `moteur`, `modele`, `effort`, `code`, `rapport` | Moteur (`codex` ou `claude`) et paramètres effectifs, code du processus et état du rapport parmi `absent`, `vide`, `présent`. |
| `usage` | Somme des usages des événements `turn.completed` reconnus : `input`, `cache`, `sortie`. Pour Claude, l’événement `result` : `input` additionne les entrées, les lectures et les écritures de cache, et `cache` reprend les lectures. Valeur `null` lorsqu’aucun événement exploitable ne fournit l’usage. |

Pour un bilan, additionner `input + sortie` sur les tentatives mesurées. Le cache est inclus dans `input` : les entrées hors cache valent `input - cache`. Compter séparément les tentatives à usage inconnu et les relances. Le montant facturé nécessite d’autres données. Les lignes JSON non reconnues ou illisibles sont ignorées pour cette agrégation et restent consultables dans stdout.

## 8. Critères d’acceptation et couverture

La recette locale s’exécute avec `pwsh -NoProfile -File .\docs\action-plan\test-plan-unique.ps1`. Elle utilise Git, Node.js, un dépôt temporaire et des doublures Codex et Claude. La simulation du dépôt réel permet de relire l’objectif et la passation courants. [Recette automatisée](../action-plan/test-plan-unique.ps1)

La [recette parallèle](../action-plan/test-plan-parallele.ps1) vérifie la simulation, la sélection des lots, le chevauchement effectif des processus de plusieurs jalons, le cumul des résultats intégrés de ces jalons, le repli séquentiel lorsqu’un prérequis manque, le répertoire Cargo par emplacement, le refus d’un commit hors réservation transmis à A0, la mesure des trois préparations et l’intégration en séquence par la doublure A0. Elle simule aussi une avance pendant la vague, un chevauchement limité à un lot et la reprise des commits préparés après une pause.

| Scénario | Résultat observable | Couverture de référence |
|---|---|---|
| Pause avant démarrage, pause entre deux lots et reprise | Aucun départ pendant la pause. La reprise autorise le lot suivant. | Recette automatisée |
| Incident 503, diagnostic puis lot simple | Une relance. Les efforts des quatre tentatives sont `medium, medium, high, low`. | Recette automatisée |
| Rapport manquant, identifiants invalides ou blocage externe | Arrêt avec le motif correspondant. | Recette automatisée |
| Événement d’usage présent ou absent | Cache mesuré pour la tentative renseignée et `usage: null` pour la tentative sans mesure. | Recette automatisée |
| Contrôle inchangé, rejeu, modification du checkout, commande en échec | Réutilisation, exécution forcée, nouvelle exécution sur arbre modifié, restitution du code d’échec. | Recette automatisée |
| Ordre invalide, douze jalons terminés, verrou déjà détenu, branche autre que `main` | Respectivement erreur de plan, sortie sans session, refus d’une deuxième exécution et refus avant le verrou. | Recette automatisée |
| Critère coché seulement dans le checkout, puis intégré | La sélection suit le fichier courant. La mesure de validation suit la révision intégrée. | Recette automatisée |
| Trois lots ordinaires sans résultat intégré, deux diagnostics consécutifs, diagnostic à effort fixe | Arrêt avec le motif propre à chaque cas. | Recette automatisée |
| Moteur Claude : client absent, valeurs par défaut, modèle refusé, arrêt et reprise | Erreur nommant le client, sans appel à Codex. Mission transmise avec `claude-sonnet-5-5` et `medium`. Rapport et usage collectés depuis `result`. Erreur du modèle restituée. Lot interrompu puis repris. | Recette automatisée |
| Vague parallèle avec chaque moteur | Mêmes propositions, rejets, mesures et intégration A0 avec Codex puis Claude. | Recette parallèle |
| Appel réel au fournisseur | Le CLI authentifié peut exécuter le modèle avec l’effort demandé. | Dépend de l’installation et de l’accès de l’opérateur |

## 9. Consultation et pilotage pendant l’exécution

Depuis une autre session Codex ou Claude, l’opérateur peut consulter le lanceur et déposer une demande. Les commandes suivantes s’exécutent depuis la racine du checkout qui a lancé le plan.

```powershell
$lanceur = '.\docs\action-plan\lancer-plan-unique.ps1'
& $lanceur -Etat
& $lanceur -Etat -Json
& $lanceur -Demande chemin-vers-demande.json
& $lanceur -Avis $id -Decision acceptee -Motif 'Conditions vérifiées par A0'
& $lanceur -Arreter
```

Le fichier de priorité contient par exemple `{"type":"priorite","criteres":["U06.9","U06.8"]}`. Pour un ajout, renseigner `type: ajout`, un seul identifiant dans `criteres`, le texte `objectif`, le texte `validation`, le tableau `prerequis` et le booléen `prioritaire`. L’identifiant indique le jalon de rattachement. A0 inscrit l’action et sa recette dans le plan à un moment où aucune vague n’utilise le checkout. La ligne intégrée porte la mention `Demande <identifiant de la demande>`. Pour une préparation parallèle, A0 complète la table du plan parallèle avant l’avis.

A0 désigne le coordinateur du dépôt. Sa session enregistre un avis motivé parmi `acceptee`, `differee` et `refusee` après revue. Le lanceur publie la décision à sa prochaine frontière, dans l’ordre des demandes. Une demande différée ou refusée peut être redéposée. L’ordre du plan détermine l’objectif prioritaire. Les priorités départagent les critères disponibles à l’intérieur de leur jalon, et la vague peut réunir des préparations indépendantes de plusieurs jalons.

L’état courant se trouve dans `target/plan-unique/etat.json`. Le champ `historique` pointe vers les événements de l’exécution. Les dossiers `demandes`, `avis` et `decisions` conservent les échanges, indépendamment de l’exécution. Après un arrêt demandé, inspecter les lots signalés, les worktrees et les opérations Git en cours, puis retirer le marqueur `target/plan-unique/arret` et relancer explicitement avec `-Reprendre`.

### État et diagnostic consultables

- Fournir une commande locale documentée de consultation, en texte lisible et en JSON versionné, utilisable pendant l’exécution et après son arrêt, sans acquérir le verrou exclusif du lanceur ni modifier le dépôt. Codex et Claude l’appellent pour répondre aux questions de l’opérateur.
- Présenter l’identifiant de l’exécution, son état (en cours, pause demandée, en pause, en attente, terminée, arrêtée ou état indéterminé), l’horodatage UTC de la dernière actualisation et la révision Git de référence. Une information périmée ou un processus dont la présence ne peut être vérifiée doit être signalé comme tel ; un ancien état ne doit pas être présenté comme une exécution active certaine.
- Pour chaque lot engagé, présenter son identifiant et son objectif, sa phase (préparation, revue, intégration ou contrôle), son état, sa base, ses chemins réservés, son worktree, son heure de début et son échéance si elle existe. Présenter séparément les résultats intégrés et validés, les lots en attente et les demandes de changement avec leur état. Une préparation terminée ne vaut pas validation.
- Exposer les erreurs et blocages connus avec leur date, lot et phase, motif, tentative ou code de sortie si disponible, décision de poursuite et chemins des journaux et rapports pertinents. Distinguer une erreur transitoire relancée d’un arrêt effectif et une absence de données d’un succès.
- Actualiser l’état aux transitions et pendant les attentes longues, au moins une fois par minute ; conserver les journaux existants et l’historique des événements et décisions. Publier l’état par remplacement atomique afin qu’une lecture concurrente ne voie pas de JSON partiel. Après interruption ou redémarrage, restituer l’état durable et les limites de reconstitution, sans déclarer terminée une action sur la seule foi d’un ancien processus.

### Demandes de priorité et nouvelles actions

- Prévoir une commande locale de dépôt de demande structurée, accessible à Codex, Claude et PowerShell pendant l’exécution. Elle retourne un identifiant unique et un accusé de réception durable ; la consultation permet de retrouver son contenu, sa date, son état et son résultat. Les demandes concurrentes sont conservées sans écrasement et chaque demande est traitée au plus une fois, y compris après redémarrage.
- Une demande de priorité identifie les critères existants non engagés et leur ordre souhaité. Une demande d’ajout décrit un identifiant stable, un objectif observable, son jalon ou rattachement, ses critères de validation, ses prérequis, sa priorité demandée et, si une préparation parallèle est envisagée, ses chemins et ressources. Une demande incomplète ou contradictoire est refusée avec un motif exploitable ; elle ne change pas la file silencieusement.
- Le dépôt ne modifie ni directement le plan versionné ni le checkout principal pendant une vague. Le lanceur prend en compte les demandes à une frontière sûre : après la fin et la revue de la vague engagée, ou entre deux lots séquentiels, avant la sélection suivante. Les lots déjà réservés ou démarrés gardent leur mission et leurs chemins ; une demande qui les vise est refusée ou différée avec une explication précise. La pause garde sa sémantique actuelle.
- A0 examine les demandes dans leur ordre de réception, vérifie leur cohérence avec les dépendances, les réservations, les ressources et les règles du projet, puis les accepte, les diffère ou les refuse en motivant sa décision. Une priorité ne permet pas de contourner un prérequis. Une action nouvelle devient sélectionnable après son inscription par A0 dans les documents versionnés pertinents et, pour une préparation parallèle, dans la table exécutable avec ses chemins et ressources. En cas d’identifiant déjà utilisé ou d’ordre impossible, demander une correction plutôt que déduire une intention.
- Le lanceur choisit ensuite les travaux éligibles selon les priorités acceptées, puis l’ordre du plan pour départager. Les demandes acceptées, leur ordre effectif et leur rattachement au plan doivent survivre à un redémarrage ; les décisions et modifications du plan sont traçables. Un résultat n’est coché qu’après revue et validation, selon les règles existantes.

### Arrêt en cours de travail

- Fournir une commande locale d’arrêt explicite, utilisable depuis une autre console ou une session Codex ou Claude à tout moment. Elle accuse réception immédiatement, y compris pendant une préparation parallèle, une session A0 ou un contrôle. Elle est distincte de la pause, qui attend la fin de la vague et de sa revue.
- Le lanceur détecte rapidement la demande pendant ses attentes, indique l’arrêt en cours et termine les processus enfants et leurs descendants, puis collecte les sorties disponibles, ferme les fichiers et libère son verrou. Il conserve les worktrees, changements, commits, rapports et journaux existants sans marquer les lots interrompus comme validés. Une opération d’intégration interrompue est signalée pour inspection ; aucune suppression ni réinitialisation automatique n’est autorisée.
- Publier un état final indiquant les lots et phases interrompus, les éventuelles erreurs de nettoyage et les informations nécessaires à une reprise manuelle. L’arrêt est persistant jusqu’à une reprise explicite ; celle-ci vérifie les travaux et intégrations interrompus avant toute nouvelle réservation et ne relance pas silencieusement une action déjà intégrée. Si l’arrêt propre échoue, l’état et le diagnostic le signalent.

### Recettes à prévoir

| Scénario | Résultat attendu |
|---|---|
| Consultation pendant une vague de trois préparations, puis pendant la revue | Les trois lots, leurs phases et chemins sont visibles ; aucun n’est présenté comme validé avant intégration. |
| Erreur transitoire suivie d’une relance, puis erreur bloquante | Chaque événement, sa décision et ses journaux sont consultables ; le statut final reflète l’arrêt. |
| Demande de priorité pendant une vague | Accusé immédiat ; lots engagés inchangés ; décision et ordre suivant visibles après la frontière de revue. |
| Nouvelle action valide, puis action incomplète ou identifiant existant | La première est examinée et inscrite avant sélection ; les autres sont refusées avec motif, sans changer le plan. |
| Priorité incompatible avec un prérequis ou demande visant un lot engagé | La dépendance est respectée ; le refus ou report et son motif sont consultables. |
| Deux demandes simultanées, interruption pendant traitement et reprise | Aucune demande perdue ni appliquée deux fois ; état et décisions reconstitués, sans doublon d’action. |
| Consultation pendant publication et après arrêt brutal | JSON toujours lisible ; actualisation datée et état périmé ou indéterminé signalé. |
| Consultation depuis Codex et Claude, et commande PowerShell directe | Les mêmes données structurées et décisions sont accessibles sans dépendance au fournisseur. |
| Arrêt pendant une préparation parallèle, une session A0 et un contrôle | Accusé immédiat, fin des enfants et du lanceur, verrou libéré, travaux et journaux conservés, lots interrompus non validés et état de reprise consultable. |
| Arrêt pendant une intégration, puis reprise | L’intégration inachevée est signalée ; aucune réinitialisation ou reprise automatique susceptible d’écraser le travail. |

## Évolution réalisée : choix du moteur d’agent

Exigence réalisée : voir les sections 2 (paramètres `-Moteur` et `-Modele`), 4 (exécution), 7 (champ `moteur`) et 8 (recettes).

- L’opérateur peut sélectionner Codex ou Claude par un argument de ligne de commande. Le lanceur exécute les missions avec le moteur choisi, en séquentiel comme en parallèle, y compris pour la revue A0, et conserve les mêmes fonctions de suivi, de pause, d’arrêt et de reprise.
- Sans choix explicite de modèle ou d’effort, utiliser `gpt-6.2-sol` avec l’effort `medium` pour Codex et Sonnet 5.5 avec l’effort `medium` pour Claude. Le moteur, le modèle et l’effort effectivement utilisés sont visibles dans les journaux. Si le client ou le modèle choisi est indisponible, afficher une erreur explicite sans basculer silencieusement vers l’autre moteur.
- Vérifier les deux choix avec des clients de test : transmission de la mission, valeurs par défaut, collecte du rapport et des erreurs, arrêt et reprise. Vérifier également qu’un moteur indisponible produit un diagnostic exploitable.
