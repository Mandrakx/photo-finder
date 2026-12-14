# Post-mortem de la reprise V1 du 14 décembre 2026

**Bilan de la reprise.** La V1 est restée à **48 tâches validées et intégrées sur 161**. Trois lots ont passé leurs contrôles locaux et le volet Sources et formats a progressé. La création des commits a été bloquée par les permissions de la session sur les métadonnées Git. La demande d’exécution hors sandbox a échoué avant le lancement de la commande. [Plan d’implémentation](implementation-plan.md)

## Déroulement et impact

1. Les quatre worktrees sont partis de `5af7b18`. Cette base contenait déjà `d652918`, le premier volet UI-010 permettant de sélectionner des dossiers et des formats pour la session.
2. Les contrôles locaux ont produit des résultats pour ANN-005, AI-006 et GEO-002. UI-010 a ajouté des préférences en mémoire côté Rust. Le lancement de la recette native du sélecteur WebView2 a été bloqué au stade de l’approbation.
3. Git a renvoyé `Permission denied` en tentant de créer des fichiers `index.lock` sous `.git/worktrees/`. Le profil d’exécution autorisait les modifications dans les worktrees et gardait `.git` en lecture seule. La demande d’exécution hors sandbox a renvoyé `approval request failed`. Les journaux ne donnent pas de motif plus précis pour cet échec.
4. Au diagnostic, les quatre branches de travail, `main` et la référence locale `origin/main` pointaient toujours vers `5af7b18`. Les changements étaient conservés dans les worktrees, avec des fichiers non suivis. Aucun `index.lock` résiduel n’a été observé. La reprise n’a produit aucun commit intégré ni poussé sur `main`.

## État des travaux à la clôture

| Tâche | Preuve locale rapportée | Suite nécessaire |
| --- | --- | --- |
| ANN-005 | Les modifications se limitent aux champs choisis et un conflit sur la dernière fiche annule le lot. 25 tests Rust, 5 tests Python et Clippy strict. | Soumettre le code à A0. Réconcilier la réservation `IN_PROGRESS` du worktree ANN-005 et le statut `REVIEW` inscrit dans celui de coordination. |
| AI-006 | Le registre renseigne la version, la provenance, la licence et l’empreinte de YuNet et SFace. 5 tests Rust et Clippy strict, avec rejet d’un poids synthétique altéré à taille constante. | Soumettre le registre, le code et les preuves à A0. |
| GEO-002 | Un extrait synthétique GeoNames reste consultable après réouverture, avec sa version et son attribution. 2 tests Rust et Clippy strict. | Soumettre le module à A0 et prévoir son exécution en CI. La matrice Rust actuelle omet `geo`. |
| UI-010 | Les formats, le quota du cache et le périphérique préféré sont conservés en mémoire par Rust. Build React/TypeScript, 10 tests Rust Tauri et Clippy strict rapportés. | Valider le sélecteur natif WebView2, la persistance des sources et des choix après redémarrage, la disponibilité des décodeurs et l’utilisation effective du quota et du périphérique par leurs moteurs. INT-001 prend en charge l’application du périmètre à l’import. |
| SEC-006 | Le test d’échange Rust–Python lance le worker avec les droits du parent. Les essais Hyper-V, Docker et WSL2 n’ont pas établi le confinement du lanceur de production. | Démontrer le confinement avec des sources synthétiques inscriptibles. AI-004, IDX-005 et IDX-006 restent bloquées par ce prérequis. |

[Plan des tâches](implementation-plan.md) · [Passation](passation.md) · [Matrice CI](../../.github/workflows/ci.yml)

Les essais rapportés ont utilisé des données synthétiques. Aucune modification d’une photographie originale n’a été signalée. La protection des sources par le worker de production reste à démontrer au titre de SEC-006. [Exigence d’immutabilité](../requirements/11-non-functional/original-files-immutability.md) · [Contrat fichiers](../requirements/12-interfaces/filesystem-access-contract.md)

## Actions de reprise et de prévention

Les responsables sont proposés selon les rôles du [registre de coordination](agent-coordination.md). Les réservations restent à confirmer par A0.

| Responsable | Action | Critère de clôture |
| --- | --- | --- |
| A0 | Vérifier le chemin d’approbation et d’écriture Git au début de la prochaine reprise, sur un worktree de tâche autorisé. Préserver les changements locaux existants. | Un premier commit de tâche est créé, ou le blocage est consigné avant de lancer les autres chantiers. |
| A0 avec A9, A3 et A7 | Inventorier les fichiers modifiés et non suivis d’ANN-005, AI-006 et GEO-002. Soumettre des commits distincts à la revue et centraliser le plan et le registre chez A0. | Chaque lot est traçable et revu. A0 inscrit uniquement les tâches validées et intégrées dans le compteur. |
| A0 et A7 | Raccorder `crates/geo` aux contrôles Rust du workflow. | La CI exécute le formatage, Clippy et les tests verrouillés de `geo`. |
| A8 | Terminer UI-010 et exécuter la recette sur un poste Windows avec WebView2, un profil applicatif de test et des sources synthétiques. | Le sélecteur natif fonctionne. Après redémarrage, les choix sont restaurés, les décodeurs indisponibles sont signalés et les moteurs appliquent les réglages. |
| A12 | Tester le lanceur de production du worker avec un flux ou un dérivé autorisé et des sources synthétiques inscriptibles. | Le worker traite l’entrée autorisée. Les mutations des sources sont refusées et le contrôle avant/après confirme la préservation des fichiers. |

## Consommation de la session

Le journal de la session principale totalise 114 488 tokens d’entrée hors cache et 12 158 tokens de sortie, soit les 126 646 affichés. Il comptabilise aussi 3 202 176 tokens d’entrée servis depuis le cache. Ces valeurs mesurent la consommation de contexte. Les erreurs Git et d’approbation documentent le point d’arrêt de la livraison.
