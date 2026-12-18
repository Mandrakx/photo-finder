# Recherche visuelle et description des photos · Plan d’action

**Deuxième priorité produit après les visages** · 18 décembre 2026 · PLAN-VISUEL

[Plan général](implementation-plan.md) · [File active](todo-priorites.md#vagues-parallèles) · [Dépendances](dependencies.md) · [Coordination](agent-coordination.md) · [Mesures RTX 3090](../../qa/README.md)

**Premier résultat attendu.** Dans la galerie, saisir « plage au coucher du soleil » et retrouver une photo qui ne porte ni légende ni mot-clé. Ensuite, pouvoir rechercher « Sophie avec un chien au bord d’un lac de montagne en été 2022 », retirer la période et imposer le filtre « chien ».

| Décision | Conséquence pour la livraison |
|---|---|
| [ADR-0029 · Inférence persistante](../adr/0029-persistent-visual-inference.md) | Garder les modèles chargés et servir les requêtes CPU pendant l’analyse GPU. |
| [ADR-0030 · Recherche hybride](../adr/0030-hybrid-photo-search.md) | Livrer la recherche sémantique avant la fin de la classification. Mesurer le calcul exact avant d’envisager HNSW. |
| [ADR-0031 · Tags et descriptions](../adr/0031-visual-tags-captions.md) | Publier des catégories validées et une phrase standard en V1. Réserver les modèles génératifs aux enrichissements sélectifs. |

## Règles d’exécution

Commencer après la recette du premier [parcours Personnes](plan-visages.md), jusqu’à FAC-007 inclus. La clôture d’INT-005 dépend d’INT-004, qui dépend elle-même d’INT-015. Attendre la clôture d’INT-005 pour démarrer la recherche visuelle bloquerait les deux parcours.

Suivre les jalons ci-dessous dans l’ordre. Leurs identifiants VIS servent au suivi de ce scénario, hors compteur des fiches V1. Respecter les prérequis du plan général pour chaque fiche complète. Les premières intégrations ponctuelles s’appuient sur INT-014 et restent partielles jusqu’aux recettes complètes. A0 réserve les chemins, coordonne les évolutions de contrat, puis consigne commit, tests, mesures et limites avant de cocher chaque résultat. Pour les rapports des lanceurs, employer l’identifiant de la fiche du plan général ou de son sous-jalon et référencer le numéro VIS dans la preuve. Une seule qualification GPU à la fois.

Toutes les étapes respectent [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md). Les originaux et leurs dossiers sont en lecture seule. Les écritures applicatives vont dans le profil. Pour chaque recette, utiliser des données synthétiques ou copies isolées et comparer noms, tailles, dates, empreintes et liste des fichiers avant et après.

## P0 · Terminer le premier parcours Personnes

- [ ] **VIS-00 · A5 et A0 — Valider le point de départ.** Après [FAC-006](implementation-plan.md#fac-006) et [FAC-007](implementation-plan.md#fac-007), nommer deux personnes sur la même photo, retrouver d’autres vues, vérifier un rejet, le regroupement des inconnus et la persistance après redémarrage. Utiliser uniquement les identités confirmées dans les filtres. Rejouer cette recette à chaque changement du worker partagé.

## P1 · Livrer la recherche par description

- [ ] **VIS-01 · A3 et A0 — Réutiliser les sessions.** Après VIS-00, raccorder l’ordonnanceur et la reprise AI-009/010 à `src-tauri/src/worker.rs`, `worker/core`, `worker/semantic` et `worker/objects`. Réutiliser la [planification AI-011](implementation-plan.md#ai-011) du parcours Personnes et tester une suspension en fin de créneau suivie d’une reprise. Négocier l’envoi successif des aperçus, sélectionner DirectML pour les images et le CPU pour le texte. Tester les modes discret, équilibré et intensif. **Sortie** — Sur plusieurs images, observer un seul chargement par modèle résident, vérifier le retour CPU ou l’indisponibilité explicite, une recherche en cours de travail, la saturation et la reprise après interruption.
- [ ] **VIS-02 · A3, A1 et A0 — Indexer le fonds et les nouveaux imports.** Après VIS-01, réutiliser [SRC-002](implementation-plan.md#src-002), CAT-007/008 et les aperçus d’INT-014. Écrire le vecteur SigLIP et l’état de traitement par révision. Donner priorité à la photo ouverte. Afficher progression, erreurs et reprise. **Sortie** — Interrompre, reprendre, changer une copie, rejeter une réponse périmée et vérifier que seules les analyses nécessaires repartent. Mesurer les premières phases de QA-003.
- [ ] **VIS-03 · A4 et A1 — Rechercher sur CPU.** Après VIS-02, terminer [SRC-003](implementation-plan.md#src-003) et [SRC-004](implementation-plan.md#src-004), puis SRC-005 et SRC-012. Raccorder le texte français au catalogue et à la matrice compatible dans `crates/search` et `crates/catalog`. **Sortie** — Comparer identifiants, scores et ordre à une référence exhaustive, reconstruire l’index, tester versions incompatibles, recherche par exemple hors connexion et égalités. Chronométrer séparément encodage et classement sur 60 000 vecteurs.
- [ ] **VIS-04 · A8 et A0 — Retrouver la première photo sans tag.** Après VIS-03, brancher la recherche sémantique dans la galerie d’INT-014 avec les contrôles de recherche existants. **Sortie** — Dans WebView2, retrouver la plage au crépuscule parmi les dix premiers avec une plage de jour et une montagne au crépuscule comme témoins. Ouvrir la fiche, revenir aux résultats, recommencer après redémarrage. Vérifier la recherche FTS5 pendant le chargement du modèle.

## P1 · Identifier les sujets et croiser les critères

- [ ] **VIS-05 · A6 — Hiérarchiser les objets.** Après VIS-04, réutiliser les régions et les 80 classes de [OBJ-003](implementation-plan.md#obj-003) et OBJ-004. Comparer les règles d’importance sur petits sujets, occultations, groupes et objets décentrés. **Sortie** — Deux chiens donnent deux zones et une seule catégorie candidate. Une analyse vide, une erreur et une attente sont distinguées. Conserver cette étape comme préparation d’OBJ-006.
- [ ] **VIS-06 · A6 et A10 — Qualifier les scènes.** Après VIS-05, reprendre [OBJ-005](implementation-plan.md#obj-005) avec les huit scènes historiques, ville, forêt, campagne, forêt tropicale et lac. Préparer calibration et validation indépendantes par scène, avec témoins et combinaisons. Comparer les formulations et figer les seuils avant validation. **Sortie** — Publier les classes validées avec leur bilan, vérifier « forêt + montagne », « ville + montagne », « jungle » et une abstention. Vérifier qu’aucun lieu GPS ou nom de ville n’est déduit. Étendre ensuite le vocabulaire par familles mesurées.
- [ ] **VIS-07 · A6, A1 et A8 — Publier les tags corrigibles.** Après VIS-06 et les prérequis d’[OBJ-006](implementation-plan.md#obj-006), réaliser OBJ-006 puis OBJ-007 et la recette INT-015-OBJETS. **Sortie** — Afficher provenance et régions, cliquer sur un tag, distinguer filtre exact et descendants, rejeter une suggestion et corriger une autre. Vérifier après réanalyse que les décisions et mots-clés personnels persistent et que l’index suit la fiche.
- [ ] **VIS-08 · A4 et A0 — Croiser les critères.** Après VIS-07, combiner les parseurs SRC-007/008/009, FTS5 et les vecteurs dans [SRC-010](implementation-plan.md#src-010) puis SRC-011. **Sortie** — Sur catalogue de test, « Marie et Paul avec un chien en Bretagne durant l’été 2022 » impose les deux personnes, la région et les dates du 1er juin inclus au 1er septembre exclu. « Chien » reste visuel jusqu’au choix du filtre. Tester homonyme, retrait de période, absence de vecteur, pertinence expliquée et pagination stable.
- [ ] **VIS-09 · A6, A1 et A0 — Produire la description française.** Après VIS-08, exploiter les catégories actives dans [OBJ-008](implementation-plan.md#obj-008), puis livrer INT-015-PHRASE et [INT-015](implementation-plan.md#int-015). **Sortie** — Retrouver la phrase par FTS5, vérifier une abstention et une correction persistante. Rejouer « ete sable » avec le filtre « plage » sur la sortie contrôlée du plan général. Exclure le témoin qui mentionne seulement « plage » dans sa phrase. Vérifier le retrait des termes obsolètes et une seule fiche par résultat.
- [ ] **VIS-10 · A0 et A8 — Intégrer le parcours complet.** Après VIS-09, terminer les prérequis restants d’INT-001/002/003, de la géographie GPS et d’[INT-004](implementation-plan.md#int-004). Raccorder ensuite INT-005 et INT-006 avec leurs prérequis. **Sortie** — Rejouer la requête de Sophie dans l’application avec des copies annotées, un homonyme et des témoins hors période. Vérifier le changement des filtres, la disponibilité hors ligne, l’import incrémental et le retour depuis la visionneuse.
- [ ] **VIS-11 · A10 et A0 — Qualifier la livraison.** Après VIS-10, poursuivre les mesures intermédiaires et la recette de pertinence QA-006. Pour la validation complète de QA-003, réunir QA-002 et INT-012. Pour QA-004, réunir QA-003 et SEC-013. Terminer ensuite QA-005 et QA-011. **Sortie** — Joindre les mesures du tableau ci-dessous, les cas manqués et les réglages retenus. Corriger le facteur limitant mesuré, puis rejouer les cas concernés.

## Critères de recette

Les seuils qualitatifs et le palier de 5 photos/s sont des objectifs de pilotage proposés. Les [exigences de performance V1](../requirements/11-non-functional/performance.md) et le [protocole QA](../../qa/README.md) régissent la validation complète.

| Mesure | Cible et méthode |
|---|---|
| Recherche à chaud | Au moins 100 requêtes représentatives par catégorie, avec puis sans indexation. P95 jusqu’au premier affichage inférieur à 100 ms pour FTS5, 150 ms pour une personne ou une zone, 500 ms pour la recherche sémantique sur 60 000 photos. Mesurer le démarrage à froid séparément. |
| Pertinence | Sur des requêtes françaises inédites ayant une réponse, viser au moins 90 % avec une photo pertinente dans les dix premières. Comparer FTS5 seul, vecteurs seuls et fusion. Tester séparément les requêtes sans réponse et exiger le respect de tous les filtres. |
| Tags | Viser 90 % de précision des tags publiés et 75 % de rappel des constituants principaux annotés. Publier effectifs par catégorie, erreurs, abstentions et résultats globaux. Séparer les variantes d’une même scène du jeu de validation si la scène a servi à la calibration. |
| Descriptions | Mesurer couverture, français utilisable, inventions, omissions et durée. Vérifier que le gabarit n’ajoute aucun fait aux catégories retenues. Contrôler corrections et rejets après réanalyse et migration. |
| Indexation complète | Environ 1 000 copies représentatives, trois catalogues neufs par support, de la lecture à la publication, visages compris. Retenir la projection la plus lente pour 60 000 photos en 12 h, puis mesurer sur 60 000. Distinguer SSD, NAS, HDD si utilisé, JPEG et RAW. Palier à 5 photos/s et cible de 10 à 40 JPEG/s sur SSD. |
| Charge soutenue | Mesurer le coût par phase, la fluidité de la galerie, la RAM, la VRAM, les températures disponibles et le retour au repos. Comparer 1 000, 60 000 et 500 000 entrées, en identifiant les simulations. |

## P2 · Enrichissements après validation du socle

- [ ] **VIS-12 · A6 — Analyser les détails.** Après VIS-11, comparer l’image seule à deux ou trois régions réencodées sur les petits sujets manqués. Mesurer gain de pertinence, nouvelles erreurs, taille de l’index et surcoût avant activation.
- [ ] **VIS-13 · A6 et A3 — Décrire sur demande.** Après VIS-11, comparer Qwen2.5-VL-3B au gabarit sur les mêmes copies. Évaluer les relations et actions, les hallucinations, la latence et la mémoire sous charge. Activer uniquement avec un gain de fidélité démontré et le respect du budget. Tester ensuite les favoris et les scènes ambiguës en tâche de fond.
- [ ] **VIS-14 · A6 et A10 — Personnaliser les catégories.** Après VIS-11 et une quantité suffisante de corrections, comparer un classificateur local sur vecteurs aux seuils initiaux. Conserver un jeu indépendant, mesurer le gain par classe et prévoir le retour à la version précédente. Les décisions manuelles restent prioritaires.
