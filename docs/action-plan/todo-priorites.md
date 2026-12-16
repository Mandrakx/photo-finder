# TODO parallèle — De l’import à la recherche par contenu

A0 pilote une session de développement sur Windows. Exécuter les tâches, tester et intégrer les résultats validés. La première livraison visée est **INT-014**, une recherche utilisable dès l’import. Continuer vers **INT-015** tant que le temps et les prérequis le permettent. L’état réel se lit dans le [plan](implementation-plan.md) et le [registre](agent-coordination.md). Les cases ci-dessous servent à reprendre les sous-étapes. Seul A0 les coche après revue.

## Lancement et reprise

Depuis PowerShell 7 dans le dépôt, exécuter `./docs/action-plan/lancer-priorites.ps1`. Le script utilise Edgee et Codex avec GPT-6.2 Astra, effort medium, et la revue automatique des autorisations. L’option `-Apercu` affiche la mission. La même commande reprend à partir des preuves locales après une interruption. Une seule session A0 à la fois.

Le budget par défaut de 45 minutes réserve les 10 dernières à la clôture. Le lanceur interrompt son processus et ses descendants après 5 minutes supplémentaires. Les horaires des phases ci-dessous illustrent une session de 90 minutes dans un terminal PowerShell externe. Pour une session courte, suivre les dépendances et respecter en priorité les échéances UTC données par le lanceur. Les tests, les approbations, les ressources et les quotas peuvent modifier la durée réelle. Arrêter plus tôt si INT-015 est validée ou si toutes les tâches utiles sont bloquées. Éviter les attentes artificielles. Limiter le périmètre à ces priorités et travailler localement.

## Commits atomiques et reprise

- Découper chaque tâche en jalons vérifiables avant de déléguer. Dès qu’un jalon passe ses contrôles, créer un commit local portant l’identifiant de la tâche et l’effet obtenu. Inclure ensemble le changement et ses tests. Isoler les changements indépendants, même pour une même tâche.
- Dans le worktree concerné, vérifier `git status --short`, sélectionner explicitement les chemins ou les portions du jalon, puis relire `git diff --cached` et exécuter `git diff --cached --check`. Préserver les modifications et l’index des autres contributeurs. Éviter les ajouts globaux.
- Avant le jalon suivant, relever `git show -1 --stat --oneline` et inscrire dans la passation le SHA, la branche, les tests et la suite. A0 vérifie le contenu et l’intégration sur la branche cible, enregistre le SHA intégré s’il diffère et coche uniquement après revue. Si le commit échoue, garder le travail en attente et documenter le motif.
- Toutes les dix minutes, consigner aussi les travaux incomplets et les fichiers à reprendre. Après une coupure, comparer ces notes à Git et aux réservations avant toute réattribution. Ne jamais intégrer automatiquement un worktree interrompu.

## Préparation par A0 · minutes 0 à 5

- [x] Lire [AGENTS.md](../../AGENTS.md), les [règles de coordination](agent-coordination.md), les [dépendances](dependencies.md) et les exigences et ADR des tâches retenues. Vérifier `git status --short --branch`, `git worktree list --porcelain` et `python -X utf8 docs/action-plan/status-v1.py`. Comparer les réservations actives, les commits et les preuves avant de relancer une tâche.
- [x] Préserver les modifications existantes. A0 consulte le plan du répertoire principal, y compris les mises à jour locales absentes des worktrees. Transmettre à chaque agent ses critères à jour. Réutiliser la branche de sa tâche si elle existe. À défaut, créer `task/<id>` dans `.worktrees/<id>` depuis le commit intégré, en minuscules. Aucun worktree dans une photothèque.
- [x] A0 lance explicitement jusqu’à trois sous-agents simultanés, un par tâche et par worktree, avec le même modèle et le même effort. Si la délégation est indisponible, traiter les tâches prêtes dans l’ordre du premier parcours. Inscrire avant lancement les chemins, la base Git, le budget et la fin UTC. M vaut 6 minutes et 6 000 tokens, L 10 minutes et 10 000 tokens, revue 4 minutes et 5 000 tokens. Contrôler les échéances au moins chaque minute. Aucun agent ne sous-délègue.
- [x] A0 garde la main sur les manifestes, verrous, migrations, contrats, points d’entrée et le suivi. Décider les signatures et enregistrer les modules nécessaires avant les travaux concurrents. Si deux tâches exigent le même fichier, réserver les modifications successivement. Préparer les dépendances disponibles localement et les jeux synthétiques. Réserver le GPU à une seule évaluation à la fois.

## Première répartition · minutes 5 à 25

| Agent et tâche | Fichiers à réserver dans son worktree | Résultat pour la revue |
|---|---|---|
| A2 · IDX-005 · M | `crates/indexer/src/metadata.rs`, `crates/indexer/tests/metadata.rs` | Métadonnées normalisées et provenance |
| Deuxième agent A2 · IDX-006 · M | `crates/indexer/src/decode.rs`, `crates/indexer/tests/decode.rs` | Aperçus orientés et erreurs par fichier |
| A3 · AI-004 · L | `src-tauri/src/worker/`, tests de transport Rust et `worker/core/stdio.py` | Requêtes et réponses corrélées sous LPAC |

Les chemins proposés pour les nouveaux modules sont à confirmer contre le code. Le confinement de SEC-006 a été validé dans `cd170e9`. Réutiliser le lanceur. Chaque outil externe reçoit uniquement un flux autorisé ou une copie applicative isolée. Vérifier la disponibilité et le confinement d’ExifTool avant son usage. Si le binaire manque, tester la normalisation sur des sorties synthétiques et consigner la recette encore à faire.

- [x] **IDX-005** — Lire EXIF, IPTC et XMP. Conserver date, décalage disponible, date de secours signalée, appareil, objectif, exposition, orientation, GPS et mots-clés. Vérifier absence de GPS, accents, valeurs illisibles et doublons de mots-clés. Un champ invalide laisse les autres consultables.
- [x] **IDX-006** — Décoder JPEG, PNG, WebP et TIFF depuis une lecture autorisée. Borner les allocations, appliquer l’orientation une fois et vérifier dimensions et pixels sur des images asymétriques. Traiter un fichier tronqué entre deux images valides.
- [x] **AI-004** — Confirmer la négociation V1, corréler les identifiants simultanés, borner les trames à 64 Kio et gérer annulation, rupture, délai et réponse périmée. Rejouer les tests de protocole et la qualification Windows. Vérifier qu’aucun chemin original ne transite.

## Première recherche · minutes 25 à 55

Recalculer la file après chaque intégration. Commencer une tâche prête aussitôt qu’un créneau et ses fichiers se libèrent. Les périodes proposées peuvent se chevaucher.

- [x] **A2 · IDX-011** après IDX-005, IDX-010 et CAT-008. Réserver l’indexeur incrémental et ses tests. Publier par lots, distinguer création, modification et déplacement. Préserver les annotations et la distinction entre copies. Au second passage identique, mesurer zéro nouveau décodage ou calcul IA. Interrompre un lot et reprendre au dernier lot validé.
- [x] **A3 · AI-008** après AI-004, AI-006 et AI-007. Réserver les lots dans `worker/core/`. Tester lot vide, lot partiel, élément en échec et ordre des résultats. Vérifier le lien entre fiche, révision, modèle et sortie.
- [ ] **A0 · INT-014** dès validation d’IDX-011 et IDX-006, avec SRC-006, ANN-002, UI-008 et UI-006. Réserver les raccordements Tauri, le catalogue et la galerie. Sélectionner une source locale vérifiée, alimenter les fiches par lots, interroger FTS5 et filtrer par mot-clé exact. Garder la galerie utilisable pendant l’import.
- [ ] **Recette INT-014** — Importer une image synthétique avec un appareil connu et le mot-clé IPTC « Été ». Retrouver la fiche par nom, appareil et saisie « ete ». Ouvrir la fiche, redémarrer puis répéter. Vérifier la saisie vide, la ponctuation, la pagination et l’absence de doublons. Raccorder le benchmark précoce dès que les résultats sont consultables, selon [QA-003](implementation-plan.md#qa-003).

## Enrichissement en parallèle · dès AI-008, objectif minutes 35 à 80

Trois files indépendantes partagent les places libérées. Leurs tâches restent soumises aux prérequis du plan. A0 réserve un seul auteur pour chaque registre de modèles et chaque zone partagée.

- [ ] **A6 · objets** — OBJ-001 avec QA-001, évaluer RT-DETR sur corpus annoté et vérifier licence, précision, mémoire et débit. Après adoption, OBJ-002 détecte plusieurs objets, puis OBJ-003 conserve régions et scores avec CAT-007. OBJ-004 traduit les catégories dès OBJ-001 si les fichiers sont libres. Réserver `worker/objects/` et `crates/objects/`.
- [ ] **A4 puis A6 · scènes** — SRC-001 avec QA-001, évaluer SigLIP 2. SRC-002 avec CAT-007 encode par révision. OBJ-005 classe les scènes. Séparer les fichiers de classification de ceux du détecteur. Réserver `worker/semantic/` et les tests associés.
- [ ] **A6 · descriptions** — OBJ-008 avec CAT-007 et QA-001. Évaluer une phrase française par photo selon [ADR-0025](../adr/0025-local-captions.md). Mesurer omissions, inventions, coût, mémoire et licence. Conserver provenance et version. Une panne laisse les autres champs consultables. Réserver un module de description dédié.
- [x] **A3 · disponibilité** — Dès qu’une place se libère, AI-009 sert la recherche entre deux lots. AI-010 avec CAT-008 réduit le lot après saturation GPU et suspend après échecs bornés. Tester la reprise sans double publication. Ces deux tâches peuvent avancer pendant l’attente de poids ou du GPU.
- [ ] **A6 · OBJ-006 puis OBJ-007** après OBJ-003, OBJ-004 et OBJ-005. Fusionner les libellés français admissibles par photo, dédupliquer sans perdre les régions et conserver les rejets et corrections au changement de modèle.
- [ ] **A0 · INT-015** après INT-014, OBJ-007, OBJ-008, AI-009, AI-010 et SEC-007. Publier les textes et tags actifs dans la même transaction que la fiche. Écarter les anciennes révisions. Vérifier la recherche « ete sable » avec le filtre exact « plage » et un témoin qui mentionne seulement « plage » dans sa description. Corriger la phrase et rejeter le tag, réanalyser puis vérifier les résultats et les annotations personnelles.

## Contrôles et passation · après chaque lot et pendant les 10 dernières minutes

- [ ] Lancer les contrôles du périmètre modifié depuis son worktree. Pour Rust, utiliser `cargo fmt --manifest-path crates/indexer/Cargo.toml --check`, `cargo test --locked --manifest-path crates/indexer/Cargo.toml` et `cargo clippy --locked --manifest-path crates/indexer/Cargo.toml --all-targets -- -D warnings`. Adapter le manifeste au catalogue ou à Tauri. Pour le worker, suivre [la recette Windows et les tests Python](../../worker/README.md). Pour la galerie, exécuter `npm run build` et les tests TypeScript associés de la CI.
- [ ] Employer des données synthétiques ou copies isolées. Comparer noms, empreintes, dates de modification et droits, contrôler les tentatives d’écriture sur les sources. Bloquer toute destination incertaine. Consigner chaque commande, résultat, limite et commit. Une preuve partielle reste en revue ou bloquée.
- [ ] A0 examine les différences, intègre localement les commits validés un par un et vérifie les régressions. Actualiser le plan, les preuves, le registre, les compteurs et les cases de ce document. Rejouer `python -X utf8 docs/action-plan/status-v1.py` et `git diff --check`. Conserver les changements tiers.
- [ ] Après deux essais infructueux sur un obstacle, consigner le motif et la condition de reprise, libérer la réservation et choisir une autre tâche prête. En cas de refus d’autorisation, respecter la décision et poursuivre le travail permis. Ne jamais valider un lot sur expiration.
- [ ] À l’heure de clôture, terminer les revues en cours et réserver le temps restant à la passation. Consigner dans [passation.md](passation.md) les branches, worktrees, preuves, tâches partielles et prochaines commandes. Rendre un bilan court avec le parcours réellement utilisable et les blocages restants.
