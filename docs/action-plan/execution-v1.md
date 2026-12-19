# Exécution continue du plan V1

## Objectif et sortie attendue

A0 pilote la reprise jusqu’à la validation des fiches du [tableau de bord V1](implementation-plan.md#tableau-de-bord), avec clôture de [DIST-010](implementation-plan.md#dist-010). Chaque `DONE` renvoie à un commit ou à un rapport vérifiable. Les six tâches V2 restent différées jusqu’à une décision explicite de démarrage. [Plan parallèle](implementation-parallele.md) · [Dépendances](dependencies.md) · [Post-mortem du 14 décembre](post-mortem-reprise-v1-2026-12-14.md)

Les dossiers sources et les originaux restent strictement en lecture seule. Utiliser exclusivement des données synthétiques ou des copies dédiées. Toute écriture passe par un espace applicatif distinct ou une destination externe d’identité vérifiée. Le moindre doute sur la cible suspend l’opération concernée. [Règles du dépôt](../../AGENTS.md) · [Contrat fichiers](../requirements/12-interfaces/filesystem-access-contract.md)

## Vérifications au lancement

Depuis la racine du dépôt, relever les références, les worktrees et les tâches ouvertes.

```powershell
git --no-optional-locks status --short --branch
git ls-remote origin refs/heads/main
git worktree list --porcelain
python -X utf8 docs/action-plan/status-v1.py
uv --no-cache python find --offline 3.12
```

## Ordre de reprise

Le [plan d’implémentation parallèle](implementation-parallele.md) donne les voies, les réservations proposées et les points de convergence. Le [tableau de bord](implementation-plan.md#tableau-de-bord) et les [parcours visibles](todo-priorites.md#parcours-visibles) priment sur les notes historiques. INT-014, le décodage HEIC et le cache local sont intégrés. DIST-007 et les audits de redistribution restent en pause.

1. **Poursuivre le parcours Visages et personnes.** Reprendre au prochain critère du [plan unique](plan-action-unique.md) et utiliser les créneaux libres pour les lots indépendants du plan parallèle, dont l’actualisation automatique de l’index.
2. **Valider chaque résultat visible dès qu’il est prêt.** Après OBJ-007, rechercher un tag visuel, le corriger ou le rejeter, puis relancer l’analyse. Après OBJ-008, vérifier la description IA, sa correction et la disparition des anciens termes de recherche dans INT-015.
3. **Vérifier la recherche combinée.** Après satisfaction des prérequis d’INT-004, tester dans la galerie une paraphrase d’un détail de scène avec un tag exact et une personne confirmée. Vérifier le témoin négatif, le redémarrage et la déduplication.

Pendant la phase de recherche enrichie, le mode ciblé permet de traiter les prérequis locaux encore ouverts d’INT-015. Depuis un terminal PowerShell 7 externe, utiliser la commande suivante.

```powershell
pwsh -NoProfile -File .\docs\action-plan\lancer-implementation.ps1 -Minutes 60 -Objectif INT-015
```

Pour limiter la session aux parcours visibles prêts, choisir `-Objectif Visible`. Consulter le [guide du lanceur](lancement-long.md) pour les limites de durée et le format du rapport.

## Boucle de travail et point de reprise

- A0 choisit un lot avec des prérequis `DONE`, donne la base Git, le rôle, les chemins réservés, l’échéance UTC, le budget et la recette. Chaque agent de développement dispose de sa branche et de son worktree. Les fichiers partagés ont un seul propriétaire à la fois. Les limites de la coordination s’appliquent à chaque mission. [Coordination](agent-coordination.md)
- À réception d’un lot, A0 consigne le commit ou le rapport, les commandes et résultats de vérification, les limites et l’effet sur l’intégrité des originaux. Une preuve partielle reste visible en `REVIEW` ou `BLOCKED` selon ce qui manque. Après deux tentatives infructueuses sur un obstacle, consigner sa cause et la condition précise de reprise, puis sélectionner un lot indépendant.
- Après revue et intégration dans l’ordre des dépendances, A0 coche uniquement les tâches satisfaites, met à jour le tableau de bord et la passation, libère la réservation et rejoue `status-v1.py`. En cas d’interruption, reprendre à partir du dernier commit intégré et du registre des worktrees. Le script contrôle le graphe, les cases et le compteur. Le statut des preuves relève de la revue A0.
- Si tous les lots V1 restants dépendent d’un blocage, consigner les tâches affectées, la preuve manquante et la condition qui permettrait de continuer. Garder la V1 ouverte.

## Consigne de lancement

> Reprendre le premier jalon réalisable dans le périmètre choisi. Réserver les chemins et vérifier les preuves. Créer un commit local par jalon validé avec ses tests et sa note de reprise. Si les prérequis manquent, consigner le blocage et passer à une action indépendante du même périmètre. Maintenir les originaux en lecture seule et la V2 différée.

## Historique des reprises précédentes

<details>
<summary>État antérieur aux livraisons de la galerie locale, conservé pour les références de worktrees</summary>

1. Reprendre sous Windows avec accès aux worktrees des lots ouverts. Lors de la reprise, l’écriture des index et des commits DIST-001 et CAT-010 a réussi avec l’approbation du mécanisme d’exécution. En cas de refus sur un autre worktree, préserver les fichiers du lot et continuer les recettes locales possibles.
2. Relever les fichiers modifiés et non suivis des worktrees ci-dessous avant une mise à jour de branche. Utiliser `git --no-optional-locks -C <worktree> status --short --untracked-files=all`. Conserver les changements de coordination dans le plan et le registre tenus par A0 et sélectionner explicitement les chemins du lot lors de sa soumission.
3. Vérifier la chaîne des contrôles pertinents selon le lot. Au 15 décembre, Git, Node 24, Rust 1.90 avec cible MSVC, le SDK Windows, uv et WebView2 sont présents. `uv --no-cache python find --offline 3.12` trouve Python 3.12.9 malgré un refus d’accès dans le cache uv par défaut. Pour les tests du worker, utiliser son verrou uv et un cache accessible au processus si nécessaire. Le sélecteur natif WebView2 a été testé avec un profil isolé. [Démarrage Windows](../../src-tauri/README.md) · [Démarrage du worker](../../worker/README.md)

### État relevé le 15 décembre

Le contrôle du plan affiche **66/164 tâches V1 validées**, trois lots `REVIEW`, deux `BLOCKED` et 93 `TODO`. Le diagnostic de reprise rapporte le build frontend et 22 tests TypeScript, 34 tests Python et 89 tests Rust réussis sur `main`. Il rapporte aussi un passage de 21 tests du worker et, dans CAT-010, 28 tests du catalogue, le formatage et Clippy strict. Ces résultats documentent les régressions contrôlées. La validation de chaque lot dépend de sa recette de production. [Plan](implementation-plan.md)

| Lot et base de reprise | Preuve attendue pour l’intégration |
| --- | --- |
| [DIST-001](implementation-plan.md#dist-001) · `.worktrees/dist-001` · `cf27866` | Le catalogue retrouve la dernière archive valide dans une racine applicative réservée, même après une archive tronquée. Raccorder cette découverte, le catalogue et le profil dans Tauri. Vérifier le déclenchement au démarrage puis à échéance et la relance depuis l’interface avec un catalogue WAL synthétique. La validation de DIST-001 ouvre DIST-002. |
| [UI-010](implementation-plan.md#ui-010) · `.worktrees/ui-010` · `7512656` | Le sélecteur natif WebView2 et la restauration du dossier synthétique et du format après relance sont vérifiés. Raccorder le registre du catalogue, le signalement des décodeurs indisponibles et les consommateurs du quota et du périphérique. INT-001 couvre l’application du périmètre à l’import. |
| [DIST-003](implementation-plan.md#dist-003) · `.worktrees/dist-003` · `202712e` | Raccorder les états réels à l’aperçu et à l’export dans Tauri. Vérifier l’expurgation du diagnostic et la rotation à cinq journaux dans une destination applicative vérifiée. |
| [IDX-002](implementation-plan.md#idx-002) · `.worktrees/idx-002` · `6b99b27` | Vérifier la séparation du partage synthétique et des destinations d’écriture. Raccorder l’inventaire et inscrire le même dossier par UNC et lecteur mappé. Le catalogue doit conserver une seule source et l’import un seul inventaire. |
| [CAT-010](implementation-plan.md#cat-010) · `.worktrees/cat-010` · `7ec0dac` | Le correctif borne la lecture d’une base dérivée existante avant allocation. L’essai synthétique vérifie le refus au-delà de la limite et la conservation du fichier. La clôture attend le raccordement des producteurs IDX-015 et SRC-004, la publication applicative sûre et la vérification de la sauvegarde et de la restauration avec DIST-001 et DIST-002. |

### Ancien ordre de reprise

1. **Extraire les métadonnées et décoder les photos.** SEC-006 est validée sur Windows dans `cd170e9`. Réserver IDX-005 et IDX-006 en coordonnant les fichiers communs. Poursuivre AI-004 en parallèle.
2. **Préparer l’import.** Avancer sur IDX-002 et UI-010 selon les moyens de recette. A0 séquence les accès aux fichiers partagés.
3. **Suivre les [Priorités produit](implementation-plan.md#priorités-produit-du-16-décembre-2026).** Livrer INT-014 après IDX-011, puis INT-015 avec les objets, les scènes et les descriptions d’OBJ-008. Préparer les analyses dès AI-008. Poursuivre la sauvegarde DIST-001 puis DIST-002, les diagnostics DIST-003 et la reconstruction CAT-010 dès que leurs raccordements sont disponibles sans retarder ce parcours.
4. **Mesurer dès les premières publications du pipeline.** Raccorder l’adaptateur du benchmark au pipeline de production dès que celui-ci publie des résultats consultables. Sur 1 000 photos synthétiques ou copies isolées, effectuer trois passages avec catalogue neuf par support SSD et NAS. Retenir la projection la plus lente pour 60 000 photos en 12 heures. Valider formellement QA-003 après QA-002 et INT-012, puis poursuivre les recettes de livraison jusqu’à QA-015 et DIST-010. [Benchmark](../../qa/README.md) · [QA-003](implementation-plan.md#qa-003) · [DIST-010](implementation-plan.md#dist-010)

### Ancienne consigne de lancement

> Pilote en tant qu’A0 la reprise de la V1 de Photo Finder sur Windows. Vérifie le plan et les worktrees, puis applique l’ordre de reprise ci-dessus. Donne la priorité à IDX-005, IDX-006 et AI-004. Livre la recherche locale INT-014 puis la recherche enrichie INT-015 en suivant les priorités produit. Réserve les chemins, le budget et l’échéance de chaque lot. Consigne les preuves et recalcule la file après chaque intégration. Reprends après interruption à partir du registre et du dernier commit intégré. Clôture quand les 164 tâches V1, dont DIST-010, sont validées et intégrées. Si aucun lot indépendant ne peut avancer, consigne les causes et les conditions de reprise. Les originaux restent en lecture seule et la V2 reste différée.

</details>
