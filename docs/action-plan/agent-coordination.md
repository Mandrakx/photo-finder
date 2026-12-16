# Coordination des agents

[Plan à cocher](implementation-plan.md) · [Ordre des tâches](dependencies.md) · [Règles permanentes](../../AGENTS.md)

## Réservation

A0 est le coordinateur. Au maximum trois sous-agents simultanés en plus de lui. Les rôles A1 à A12 désignent des responsabilités réutilisables. Le premier groupe peut répartir ARCH-001, ARCH-003 et SEC-001 entre trois personnes, sous la responsabilité de A0 pour ARCH et A12 pour SEC. Réserver séparément le squelette Tauri et le répertoire Python.

A0 choisit une tâche TODO dont les prérequis sont DONE. Il renseigne le registre ci-dessous, passe le statut à IN_PROGRESS dans le plan et communique le commit de départ. Le registre est vide au départ. Utiliser une branche `task/<id-minuscule>` et un worktree distinct pour chaque agent actif. Ne jamais placer ces espaces dans une source photo.

| Tâche | Agent | Base Git | Chemins réservés | Échéance UTC | Budget tokens | État |
|---|---|---|---|---|---:|---|
| ARCH-001 | A0 | `d46669f` | `src-tauri/`, `.gitignore`, plan et registre | 2026-12-13 16:46 | 6 000 | DONE · libérée |
| ARCH-002 | A0 | `6cb9e72` | `src/`, manifestes npm et frontend, `src-tauri/`, `.gitignore`, plan et registre | 2026-12-13 16:55 | 6 000 | DONE · libérée |
| ARCH-003 | A0 | `fb315d8` | `worker/`, plan et registre | 2026-12-13 17:06 | 6 000 | DONE · libérée |
| ARCH-004 | A0 | `6e8ce29` | `docs/architecture/`, `docs/README.md`, plan et registre | 2026-12-13 17:14 | 6 000 | DONE · libérée |
| SEC-001 | A0 (rôle A12) | `1364e50` | `filesystem-access-contract.md`, plan et registre | 2026-12-13 17:16 | 6 000 | DONE · libérée |
| ARCH-005 | A0 | `670a403` | `contracts/`, plan et registre | 2026-12-13 17:24 | 6 000 | DONE · libérée |
| SEC-002 | A0 (rôle A12) | `7172c8a` | `crates/source-access/`, plan et registre | 2026-12-13 17:30 | 6 000 | DONE · libérée |
| ARCH-010 | A0 | `7574d00` | `docs/architecture/local-storage.md`, `docs/README.md`, plan et registre | 2026-12-13 17:33 | 6 000 | DONE · libérée |
| SEC-003 | A0 (rôle A12) | `57772ae` | `crates/source-access/`, plan et registre | 2026-12-13 17:35 | 6 000 | DONE · libérée |
| SEC-004 | A0 (rôle A12) | `3e181ba` | `crates/source-access/`, plan et registre | 2026-12-13 17:45 | 6 000 | DONE · libérée |
| ARCH-009 | A0 | `c76bbd6` | `contracts/`, `src-tauri/`, contrat d’erreurs, plan et registre | 2026-12-13 17:49 | 6 000 | DONE · libérée |
| ARCH-007 | A0 | `a1b9821` | `contracts/`, `worker/core/`, `worker/README.md`, `src-tauri/tests/`, contrat Rust/Python, plan et registre | 2026-12-13 18:10 | 6 000 | DONE · libérée |
| SEC-005 | A0 (rôle A12) | `5e09b23` | `crates/source-access/`, plan et registre | 2026-12-13 18:34 | 10 000 | DONE · libérée |
| CAT-001 | A0 (rôle A1) | `eebcf18` | `crates/catalog/`, plan et registre | 2026-12-13 18:57 | 6 000 | DONE · libérée |
| CAT-002 | A0 (rôle A1) | `c403cac` | `crates/catalog/`, `crates/source-access/src/root_registry.rs`, plan et registre | 2026-12-13 19:04 | 6 000 | DONE · libérée |
| CAT-003 | A0 (rôle A1) | `cb9c124` | `crates/catalog/`, plan et registre | 2026-12-13 19:20 | 6 000 | DONE · libérée |
| SEC-006 | A0 (A12) | `ce5d728` | `crates/source-access/`, `docs/adr/`, plan et registre | 2026-12-13 19:44:59 | 6 000 | BLOCKED · libérée |
| CAT-004 | A0 (A1) | `dbb0d40` | `crates/catalog/`, plan et registre | 2026-12-13 19:51:09 | 10 000 | DONE · libérée |
| CAT-005 | A0 (A1) | `ac4bd91` | `crates/catalog/`, plan et registre | 2026-12-13 20:03:32 | 6 000 | DONE · libérée |
| ARCH-006 | A0 | `f6155fe` | `contracts/v1/frontend*`, exemples frontend, `src/frontend-contract.ts`, `src-tauri/src/frontend_contract.rs`, `src-tauri/src/lib.rs`, tests et contrat frontend | 2026-12-13 20:08:46 | 6 000 | DONE · libérée |
| ARCH-008 | A0 | `f6155fe` | `contracts/v1/indexing*`, exemples indexing, `src/indexing-progress.ts`, tests Rust progression autonomes et contrat progression | 2026-12-13 20:08:46 | 6 000 | DONE · libérée |
| CAT-006 | A0 | `f6155fe` | `crates/catalog/`, exigence recherche textuelle | 2026-12-13 20:08:46 | 6 000 | DONE · libérée |
| ARCH-012 | A0 | `f6155fe` | `.github/workflows/ci.yml`, plan et registre | 2026-12-13 20:08:46 | 6 000 | DONE · libérée |
| ARCH-011 | A0 | `f0c5a66` | contrats, jeux de données fictifs et tests associés | 2026-12-13 20:43:34 | 10 000 | DONE · libérée |
| CAT-007 | A0 | `f0c5a66` | crates/catalog et contrat de versionnement | 2026-12-13 20:39:34 | 6 000 | DONE · libérée |
| AI-001 | A0 | `f0c5a66` | worker, verrou et documentation IA | 2026-12-13 20:39:34 | 6 000 | DONE · libérée |
| CAT-008 | A0 | `2c58bfa` | crates/catalog et contrats de traitements | 2026-12-13 20:45:24 | 6 000 | DONE · libérée |
| QA-001 | A0 | `2c58bfa` | qa, corpus et tests de référence | 2026-12-13 20:45:24 | 6 000 | DONE · libérée |
| AI-002 | A0 | `2c58bfa` | worker/core, tests du diagnostic et documentation worker | 2026-12-13 20:49:24 | 10 000 | DONE · libérée |
| UI-001 | A0 (A8) | `2c58bfa` | `src/components/`, `src/main.tsx` | 2026-12-13 20:54:22 | 6 000 | DONE · libérée |
| IDX-001 | A0 | `01d2c80` | crates/indexer, crates/source-access et dépôt de sources du catalogue | 2026-12-13 20:57:38 | 6 000 | DONE · libérée |
| UI-002 | A0 | `01d2c80` | src/index.css, src/components, src/main.tsx et index.html | 2026-12-13 20:57:39 | 6 000 | DONE · libérée |
| AI-003 | A0 | `01d2c80` | worker/core, worker/tests et README worker | 2026-12-13 20:57:39 | 6 000 | DONE · libérée |
| IDX-003 | A0 | `34ae4ba` | crates/indexer et parcours source-access | 2026-12-13 21:04:47 | 6 000 | DONE · libérée |
| UI-003 | A0 | `34ae4ba` | src/main.tsx, navigation, composants et styles associés | 2026-12-13 21:04:47 | 6 000 | DONE · libérée |
| SRC-007 | A0 | `34ae4ba` | crates/search et contrat de dates | 2026-12-13 21:04:47 | 6 000 | DONE · libérée |
| ANN-001 | A0 (A9) | `34ae4ba` | `crates/catalog` | 2026-12-13 21:07:28 | 6 000 | DONE · libérée |
| IDX-004 | A0 | `504456d` | crates/indexer et classification source-access | 2026-12-13 21:20:08 | 6 000 | DONE · libérée |
| UI-004 | A0 | `504456d` | src, composants de galerie et tests dédiés | 2026-12-13 21:24:08 | 10 000 | DONE · libérée |
| AI-005 | A0 | `504456d` | src-tauri, modèles et cache applicatif | 2026-12-13 21:20:08 | 6 000 | DONE · libérée |
| ANN-002 | A0 | `504456d` | crates/catalog et API des annotations | 2026-12-13 21:20:08 | 6 000 | DONE · libérée |
| SRC-008 | A0 | `86383e5` | crates/search et contrat de reconnaissance des personnes | 2026-12-13 21:37:42 | 6 000 | DONE · libérée |
| UI-005 | A0 | `86383e5` | src, visionneuse et tests dédiés | 2026-12-13 21:37:42 | 6 000 | DONE · libérée |
| AI-007 | A0 | `86383e5` | worker/core, worker/tests et README worker | 2026-12-13 21:37:42 | 6 000 | DONE · libérée |
| ANN-003 | A0 | `86383e5` | crates/catalog et API des préférences | 2026-12-13 21:37:42 | 6 000 | DONE · libérée |
| AI-006 | A3 | `ad87714` | `crates/models/`, registre des modèles, tests et exigence IA | 2026-12-13 21:50:30 | 6 000 | TODO · libérée à échéance |
| SRC-009 | A4 | `ad87714` | `crates/search/`, exigence recherche géographique | 2026-12-13 21:50:30 | 6 000 | DONE · libérée |
| ANN-004 | A9 | `ad87714` | `crates/catalog/`, exigence albums | 2026-12-13 21:50:30 | 6 000 | DONE · libérée |
| UI-006 | A0 (A8) | `ad87714` | `src/`, tests UI et exigence visionneuse | 2026-12-13 21:50:30 | 6 000 | DONE · libérée |
| CAT-010 | A0 (A1) | ba3f127 | crates/catalog/, registre et plan | 2026-12-14 06:49:00 | 6 000 | BLOCKED · contrôle du lecteur livré, réservation libérée |
| CAT-009 | A0 (A1) | 7e67cac | crates/catalog/, registre et plan | 2026-12-14 06:37:00 | 6 000 | DONE · libérée |
| UI-010 | A0 (A8) | `e1d8060` | `src/`, `src-tauri/`, preuves du volet Sources et formats | 2026-12-13 23:53:00 | 10 000 | TODO · volet de session livré, réservation libérée |
| UI-010 | A0 (A8) | `5af7b18` | `src/`, `src-tauri/`, recette native du sélecteur | 2026-12-14 07:00 | 6 000 | BLOCKED · préférences en mémoire conservées localement, réservation libérée |
| ANN-005 | A9 | `5af7b18` | `crates/catalog/` | 2026-12-14 07:03 | 10 000 | REVIEW · contrôles locaux, commit en attente, réservation libérée |
| AI-006 | A3 | `5af7b18` | `crates/models/`, REQ-AI-003 | 2026-12-14 07:01 | 6 000 | REVIEW · contrôles locaux, commit en attente, réservation libérée |
| GEO-002 | A7 | `5af7b18` | `crates/geo/`, REQ-GEO-002 | 2026-12-14 07:04 | 6 000 | REVIEW · contrôles locaux, commit en attente, réservation libérée |
| ANN-005 | A0 (A9) | `5af7b18` | `.worktrees/ann-005/crates/catalog/` | 2026-12-14 23:24:30 | 5 000 | DONE · libérée · `6d9cdb7` |
| AI-006 | A0 (A3) | `5af7b18` | `.worktrees/ai-006/crates/models/`, REQ-AI-003 | 2026-12-14 23:26:00 | 5 000 | DONE · libérée · `5cf953d` |
| GEO-002 | A0 (A7) | `5af7b18` | `.worktrees/geo-002/crates/geo/`, REQ-GEO-002, matrice Rust CI | 2026-12-14 23:26:00 | 5 000 | DONE · libérée · `d4814b3` et `030f81a` |
| IDX-010 | A0 (A2) | `030f81a` | `crates/indexer/`, `crates/source-access/src/original.rs`, `crates/catalog/src/repository.rs` et tests associés | 2026-12-14 23:36:00 | 10 000 | DONE · libérée · `9f147b3` |
| SEC-010 | A0 (A12) | `9f147b3` | `crates/catalog/`, REQ-CAT-002 | 2026-12-14 23:39:00 | 10 000 | DONE · libérée · `47e54e9` |
| UI-007 | A0 (A8) | `47e54e9` | `src/`, tests frontend et matrice CI des tests TypeScript | 2026-12-14 23:38:00 | 6 000 | DONE · libérée · `099ffcb` |
| SEC-009 | A0 (A12) | `91f0e14` | Revue de `src-tauri/`, `src/`, `crates/indexer/` et `crates/catalog/`, suivi A0 | 2026-12-14 23:42:00 | 5 000 | DONE · libérée · audit de la surface existante |
| DIST-001 | A0 (A11) | `91f0e14` | `crates/catalog/`, REQ-ADM-001 et preuve de sauvegarde | 2026-12-14 23:44:30 | 6 000 | REVIEW · socle `febe3e4` testé, réservation libérée |
| UI-009 | A0 (A8) | `91f0e14` | `src/`, tests frontend, matrice CI TypeScript et écoute des événements dans `src-tauri/tauri.conf.json` | 2026-12-14 23:47:30 | 6 000 | DONE · libérée · `6fe6cc3` |
| UI-008 | A0 (A8) | `6fe6cc3` | `src/` et tests frontend | 2026-12-14 23:53:30 | 6 000 | DONE · libérée · `8d74215` |
| SRC-006 | A0 (A4, coordination A1) | `8d74215` | `crates/catalog/`, REQ-SRC-003 | 2026-12-14 23:57:00 | 6 000 | DONE · libérée · `8b163f0` |
| GEO-003 | A0 (A7) | `eb41074` | `crates/geo/`, REQ-GEO-002 | 2026-12-15 00:03:00 | 6 000 | DONE · libérée · `da6ea76` |
| GEO-004 | A0 (A7) | `da6ea76` | `crates/geo/`, REQ-GEO-002 | 2026-12-15 00:06:30 | 6 000 | DONE · libérée · `bdcd0b1` |
| ANN-006 | A0 (A9, coordination A1 et A8) | `bdcd0b1` | `crates/catalog/`, visionneuse et tests associés, REQ-ANN-001 | 2026-12-15 00:10:30 | 6 000 | DONE · libérée · `59fd96a` |
| ANN-007 | A0 (A9, coordination A1 et A4) | `59fd96a` | `crates/catalog/`, suivi A0 et correction d’indexation des exclusions personnelles de SRC-006 | 2026-12-15 00:17:45 | 10 000 | DONE · libérée · `0a44d04` |
| SEC-007 | A0 (A12) | `0a44d04` | Revue des écritures d’annotation et des preuves sur source synthétique | 2026-12-15 00:16:00 | 5 000 | DONE · libérée · audit de `0a44d04` |
| ANN-008 | A0 (A9, coordination A1 et A12) | `0a44d04` | `crates/catalog/`, REQ-ANN-006 | 2026-12-15 00:18:00 | 6 000 | DONE · libérée · `6810f3d` |
| SEC-008 | A0 (A12) | `6810f3d` | Revue des destinations et contrôles Windows sur fichiers synthétiques | 2026-12-15 00:19:00 | 5 000 | DONE · libérée · audit de `6810f3d` |
| DIST-003 | A0 (A11) | `6810f3d` | `crates/admin/`, tests et exigences de diagnostic | 2026-12-15 00:25:00 | 10 000 | REVIEW · socle `202712e` testé, réservation libérée |
| IDX-002 | A0 (A2 et A12) | `6810f3d` | `crates/source-access/`, REQ-IDX-007 | 2026-12-15 00:25:00 | 6 000 | REVIEW · inspection `6b99b27` testée, réservation libérée |
| QA-001 | A0 (A10) | `0d4ac51` | `qa/reference_corpus.py`, `qa/test_reference_corpus.py` | 2026-12-15 00:33:30 | 6 000 | DONE · libérée · horodatage ZIP déterministe dans `c037318` |

Les lignes de réservation conservent l’historique des reprises. Le statut courant est celui du [plan](implementation-plan.md). Un lot en `REVIEW` avec un commit en attente doit être repris dans son worktree avant la revue d’intégration. Les preuves et états du plan partagé sont tenus par A0.

| Rôle | Mission | Périmètre de référence |
|---|---|---|
| A0 | Fondations et contrats | `racine, contracts/ et CI` |
| A12 | Protection des originaux | `crates/source-access/` |
| A1 | Catalogue | `crates/catalog/` |
| A2 | Indexation | `crates/indexer/` |
| A3 | Infrastructure IA | `worker/core/` |
| A8 | Interface | `src/` |
| A4 | Recherche | `crates/search/ et worker/semantic/` |
| A5 | Visages | `crates/faces/ et worker/faces/` |
| A6 | Objets et scènes | `crates/objects/ et worker/objects/` |
| A7 | Géographie | `crates/geo/` |
| A9 | Annotations | `crates/annotations/` |
| A0 | Intégration | `src-tauri/ et raccordements dans src/` |
| A10 | Validation | `qa/` |
| A11 | Sauvegarde et distribution | `crates/admin/ et packaging/` |

A0 réserve aussi les fichiers partagés tels que manifestes, verrous, contrats, migrations communes et fichiers de navigation. Un seul auteur par fichier. Si deux tâches touchent la même zone, les séquencer ou fournir une interface fictive. A1 reste responsable des migrations. A7 reprend la géographie en V2 uniquement sur demande.

## Limites d’exécution

- Avant chaque lancement, fournir une heure de fin absolue UTC et un nombre maximal de tokens. Par défaut pour une tâche M, demander 6 000 tokens et 6 minutes. Pour une tâche L, 10 000 tokens et 10 minutes. Pour une revue, 5 000 tokens et 4 minutes.
- Fixer les plafonds via l’outil quand il le permet. Sans compteur ou limite native de tokens, ces budgets sont indicatifs. Réduire les lectures au périmètre utile et restituer tôt. A0 vérifie les échéances au plus toutes les 60 secondes et interrompt les agents encore actifs à la limite.
- Pas de sous-délégation, de relance automatique ou de passage spontané à une autre tâche. Après deux tentatives infructueuses sur un obstacle, rendre un bilan BLOCKED. Une expiration ne vaut jamais validation.
- Une revue de cohérence ne modifie aucun fichier. Les corrections reviennent au propriétaire de la tâche.

## Modèle de mission

> Tu prends uniquement {ID} en tant que {rôle}. Pars de {commit} dans {worktree}. Tes fichiers sont {chemins}. Consulte AGENTS.md, le résultat attendu, les critères et les ADR liés. Les originaux sont intouchables. Utilise des données fictives ou copies dédiées. Respecte {budget} tokens maximum et termine avant {heure UTC}. Deux essais par obstacle, aucune délégation. Retourne le statut, les changements, les vérifications disponibles, les risques et les blocages. Ne coche pas le plan partagé.

## Revue et intégration

1. L’agent soumet son travail avec l’ID dans les commits et transmet les preuves. A0 passe la tâche à REVIEW ou inscrit BLOCKED avec le motif et la condition de reprise.
2. A0 contrôle le résultat attendu, les critères pertinents, les effets sur les sources, les liens et les contrats. Une tâche expérimentale doit aussi consigner la conclusion dans l’ADR concerné. Si la solution est écartée, documenter son remplacement avant de débloquer les consommateurs.
3. Intégrer dans l’ordre des dépendances. A0 seul inscrit DONE, coche la case et renseigne le commit ou rapport dans le plan. Reporter les critères satisfaits dans les fiches et actualiser les compteurs. Une tâche rouverte est décochée, ses dépendants sont réexaminés.
4. Libérer la réservation et signaler les tâches désormais disponibles. Pour toute modification des prérequis, mettre à jour le graphe, les niveaux et la matrice. Une livraison est bloquée si la sécurité des originaux ou une exigence impérative reste sans preuve.
