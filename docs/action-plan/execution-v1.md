# Exécution continue du plan V1

## Objectif et sortie attendue

A0 pilote la reprise jusqu’à **164 tâches V1 validées et intégrées**, avec clôture de [DIST-010](implementation-plan.md#dist-010). Chaque `DONE` renvoie à un commit ou à un rapport vérifiable. Les six tâches V2 restent différées jusqu’à une décision explicite de démarrage. [Plan](implementation-plan.md) · [Dépendances](dependencies.md) · [Post-mortem du 14 décembre](post-mortem-reprise-v1-2026-12-14.md)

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

Le [tableau de bord](implementation-plan.md#tableau-de-bord) et les [parcours visibles](todo-priorites.md#parcours-visibles) priment sur les notes historiques. Au 17 décembre 2026, 76 tâches V1 sur 164 sont validées. INT-014, le décodage HEIC et le cache local sont intégrés. DIST-007 et les audits de redistribution restent en pause.

1. **Préparer les tags automatiques.** Reprendre OBJ-001 et SRC-001 en revue sur Windows. Suivre les [deux chaînes de dépendances](todo-priorites.md#reprise-après-la-galerie-locale) jusqu’à OBJ-007. En parallèle, reprendre OBJ-008 si une piste améliore la qualité et le débit des descriptions.
2. **Valider chaque résultat visible dès qu’il est prêt.** Après OBJ-007, rechercher un objet, le corriger ou le rejeter, puis relancer l’analyse. Après OBJ-008, vérifier une description, sa correction et la disparition des anciens termes de recherche.
3. **Vérifier la recherche combinée.** Une fois tous les prérequis d’INT-015 acquis, tester « ete sable » avec le filtre exact « plage », un témoin négatif et un redémarrage. Vérifier la persistance des corrections et la présence d’une seule fiche par photo.

Le mode ciblé permet de traiter les prérequis locaux encore ouverts. Depuis un terminal PowerShell 7 externe, utiliser la commande suivante.

```powershell
pwsh -NoProfile -File .\docs\action-plan\lancer-implementation.ps1 -Minutes 60 -Objectif INT-015
```

Pour limiter la session aux parcours visibles prêts, choisir `-Objectif Visible`. Consulter le [guide du lanceur](lancement-long.md) pour les limites de durée et le format du rapport.

## Boucle de travail et point de reprise

- A0 choisit un lot avec des prérequis `DONE`, donne la base Git, le rôle, les chemins réservés, l’échéance UTC, le budget et la recette. Chaque agent de développement dispose de sa branche et de son worktree. Les fichiers partagés ont un seul propriétaire à la fois. Les limites de la coordination s’appliquent à chaque mission. [Coordination](agent-coordination.md)
- À réception d’un lot, A0 consigne le commit ou le rapport, les commandes et résultats de vérification, les limites et l’effet sur l’intégrité des originaux. Une preuve partielle reste visible en `REVIEW` ou `BLOCKED` selon ce qui manque. Après deux tentatives infructueuses sur un obstacle, consigner sa cause et la condition précise de reprise, puis sélectionner un lot indépendant.
- Après revue et intégration dans l’ordre des dépendances, A0 coche uniquement les tâches satisfaites, met à jour le tableau de bord et la passation, libère la réservation et rejoue `status-v1.py`. En cas d’interruption, reprendre à partir du dernier commit intégré et du registre des worktrees. Le script contrôle le graphe, les cases et le compteur. Le statut des preuves relève de la revue A0.
- Si les 164 tâches ne sont pas validées et que tous les lots restants dépendent d’un blocage, consigner les tâches affectées, la preuve manquante et la condition qui permettrait de continuer. Garder la V1 ouverte.

## Consigne de lancement

> Reprendre le premier jalon réalisable dans le périmètre choisi. Réserver les chemins et vérifier les preuves. Créer un commit local par jalon validé avec ses tests et sa note de reprise. Si les prérequis manquent, consigner le blocage et passer à une action indépendante du même périmètre. Maintenir les originaux en lecture seule et la V2 différée.

## Historique des reprises précédentes

<details>
<summary>État antérieur aux livraisons de la galerie locale, conservé pour les références de worktrees</summary>

1. Exécuter la reprise dans un environnement Windows qui accède aux quatre worktrees locaux et permet les opérations Git autorisées. Le commit et le push de `7bad9bb` sur `main` ont réussi. Confirmer l’écriture dans `.git` sur le premier commit de lot, avec l’approbation du mécanisme d’exécution si nécessaire. Sur `Permission denied` suivi d’un échec d’approbation, préserver les fichiers, consigner l’opération et reprendre cette intégration uniquement après rétablissement de son autorisation.
2. Relever les fichiers modifiés et non suivis des worktrees ci-dessous avant une mise à jour de branche. Utiliser `git --no-optional-locks -C <worktree> status --short --untracked-files=all`. Conserver les changements de coordination dans le plan et le registre tenus par A0 et sélectionner explicitement les chemins du lot lors de sa soumission.
3. Vérifier la chaîne des contrôles pertinents selon le lot. Au 15 décembre, Git, Node 24, Rust 1.90 avec cible MSVC, le SDK Windows, uv et WebView2 sont présents. `uv --no-cache python find --offline 3.12` trouve Python 3.12.9 malgré un refus d’accès dans le cache uv par défaut. Pour les tests du worker, utiliser son verrou uv et un cache accessible au processus si nécessaire. La présence de WebView2 est confirmée. La recette native du sélecteur reste à exécuter. [Démarrage Windows](../../src-tauri/README.md) · [Démarrage du worker](../../worker/README.md)

| Worktree | État au dernier passage |
| --- | --- |
| `.worktrees/ann-005` | Intégré avec `6d9cdb7`. Les deux fichiers de suivi locaux contiennent une réservation antérieure et sont conservés dans le worktree. |
| `.worktrees/ai-006` | Intégré avec `5cf953d`. |
| `.worktrees/geo-002` | Intégré avec `d4814b3` et la CI `030f81a`. |
| `.worktrees/ui-010` | `7512656` contient les préférences persistantes testées sur un profil isolé. Les fichiers de suivi locaux sont conservés. Le sélecteur WebView2 et les consommateurs des réglages restent à qualifier. |
| `.worktrees/sec-006` | `ec811c9` contient le refus de lancement sans confinement et la sonde LPAC. Les essais du lanceur de production restent ouverts. |

### Ancien ordre de reprise

1. **Relire le dernier état des lots.** ANN-005, AI-006, GEO-002, IDX-010, SEC-010 et UI-007 ont été vérifiés et intégrés. Recalculer les lots éligibles avec le script de statut.
2. **Traiter SEC-006 et UI-010 dès qu’une preuve devient réalisable.** Pour SEC-006, tester le lanceur Windows de production avec un flux ou un dérivé autorisé, puis vérifier sur des sources synthétiques inscriptibles que les mutations sont refusées. Ce prérequis retient directement AI-004, IDX-005, IDX-006 et SEC-014. Pour UI-010, vérifier le sélecteur WebView2, la restauration après redémarrage, la disponibilité des décodeurs et l’application réelle des préférences. INT-001 prend ensuite en charge le périmètre d’import lorsque ses autres prérequis sont validés.
3. **Avancer sur les tâches éligibles quand un blocage persiste.** Au point de départ, DIST-001, DIST-003 et SEC-010 sont des P0 disponibles. ANN-006, IDX-002, IDX-010, SRC-006, UI-007 et UI-009 sont aussi éligibles par leurs prérequis. A0 vérifie les chemins et les moyens de recette avant de réserver une tâche. Pour CAT-010, suivre les points de reprise existants sur les producteurs, la publication applicative et la sauvegarde. [CAT-010](implementation-plan.md#cat-010)
4. **Poursuivre jusqu’aux preuves de livraison.** À chaque intégration, recalculer la file d’après le plan. Exécuter le benchmark anticipé dès que le pipeline de production publie ses résultats au catalogue. Valider QA-003 avec ses prérequis formels, puis les autres recettes, les contrôles de distribution et DIST-010. [Benchmark](../../qa/README.md) · [QA-003](implementation-plan.md#qa-003)

### Ancienne consigne de lancement

> Pilote en tant qu’A0 la finalisation des 161 tâches V1 de Photo Finder sur ce poste Windows. Commence par lire le plan à jour, la coordination et cette procédure, puis relève les worktrees et exécute le contrôle de statut. Récupère les trois lots à revoir, attaque SEC-006 et UI-010 selon les moyens de recette disponibles et poursuis les tâches indépendantes. Respecte les réservations, les budgets et les échéances par lot. Après chaque intégration, consigne les preuves et recalcule les tâches disponibles. Reprends après interruption à partir du registre et du dernier commit intégré. Clôture quand les 161 tâches V1, y compris DIST-010, sont validées et intégrées. Si aucun lot indépendant ne peut avancer, restitue la cause et les conditions de reprise. Applique strictement la lecture seule des originaux et laisse la V2 différée.

</details>
