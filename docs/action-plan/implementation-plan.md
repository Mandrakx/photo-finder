# Photo Finder • Plan d’implémentation

[Plan d’action unique](plan-action-unique.md#état-au-19-décembre-2026) · [Travail en parallèle](implementation-parallele.md) · [Coordination](agent-coordination.md) · [Dépendances](dependencies.md) · [Matrice](../requirements/traceability-matrix.md) · [ADR](../adr/README.md) · [Passation](passation.md) · [Exécution V1](execution-v1.md)

**Règle permanente** — [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) et [ADR-0020](../adr/0020-original-files-immutability.md) s’appliquent à chaque tâche. Les originaux et leurs dossiers restent strictement en lecture seule. La sécurité se limite à cet invariant ([ADR-0027](../adr/0027-proportionate-security.md)). N’ajouter aucun contrôle, confinement ni scénario d’attaque au-delà.

**Confidentialité et benchmark précoce** — [REQ-NFR-003](../requirements/11-non-functional/privacy.md) et [ADR-0001](../adr/0001-local-first.md) s’appliquent à chaque tâche. La photothèque réelle et tous ses dérivés restent sur le poste et le NAS. Exécuter le [benchmark sans interface](../../qa/README.md) dès que le pipeline d’indexation V1 publie ses résultats au catalogue, avant de développer la galerie complète. Le passage précoce de [QA-003](#qa-003) utilise l’adaptateur local sans attendre la recette de l’interface.

## Priorité à l’usage local · 17 décembre 2026

**Vérification des licences en pause sur décision de l’utilisateur.** Jusqu’à demande explicite, suspendre DIST-007 et tout travail de vérification des licences, d’attribution et de redistribution dans les autres lots. Les notes anciennes sur les notices sont archivées. Conserver les pièces acquises et les contrôles automatiques existants. La validation locale porte sur la qualité, le débit, la mémoire et le fonctionnement confiné. Réserver la revue de redistribution à une future décision de distribution. Une utilisation locale incertaine reste en attente.

## Priorité absolue · Visages et personnes

En parallèle du premier affichage, réaliser [AI-011](#ai-011) pour permettre de limiter les analyses lourdes aux périodes de faible utilisation, à des créneaux choisis ou aux deux. [ADR-0034](../adr/0034-background-scheduling.md) s’applique à tous les lots de calcul intensif.

Le [plan d’action Visages et personnes](plan-visages.md) détaille les tâches à cocher, les responsabilités et le scénario de réception. Appliquer [ADR-0032](../adr/0032-face-identities.md) pour les identifications et [ADR-0033](../adr/0033-face-matching.md) pour le rapprochement local.

Les recettes U01 à U05 ont vérifié l’affichage des cadres, le nommage, les propositions dans d’autres photos et le regroupement des inconnus. La reprise U06 porte sur l’encodage ArcFace depuis l’import et le rattrapage, puis sur la qualification du changement de moteur et les modes de réanalyse. Le [plan d’action unique](plan-action-unique.md#p1--relier-objets-descriptions-et-recherche-en-français) fixe l’ordre d’exécution. Les fiches ci-dessous portent les critères de clôture V1.

Suivre la [file Visages et personnes](todo-priorites.md#visages-et-personnes). Le [flux de reconnaissance et ses règles de publication](../adr/0008-face-recognition.md#flux-du-premier-parcours-personnes) précisent le rôle du catalogue, du worker et de la revue humaine.

**Revue du 18 décembre.** Livrer d’abord « je nomme un visage et je retrouve ses autres photos ». FAC-012 permet de nommer une zone dès la détection. FAC-005 devient indépendant du moteur sémantique SRC-004. FAC-006 livre le rapprochement avant le regroupement global. Évaluer la qualité dès FAC-001 et FAC-003, puis la vérifier dans l’application avec QA-007. Les [mesures CPU et critères proposés](../adr/0028-face-retrieval.md) orientent ces essais. La qualification des modèles reste ouverte.

## Deuxième priorité · Recherche visuelle sur RTX 3090

Après U06, suivre les jalons U07 à U10 et le [plan de recherche visuelle](recherche-visuelle.md). Livrer la proximité texte–image, enrichir les tags avec les objets et scènes, puis raccorder le module IA de description de scène et la recherche hybride. La [décision ADR-0035](../adr/0035-scene-descriptions-in-search.md) place le module IA dans [OBJ-008](#obj-008) en V1. La phrase issue des tags sert de repli.

[ADR-0029 · Exécution Windows](../adr/0029-persistent-visual-inference.md) · [ADR-0030 · Recherche hybride](../adr/0030-hybrid-photo-search.md) · [ADR-0031 · Tags et descriptions](../adr/0031-visual-tags-captions.md)

## Exécution parallèle · revue antérieure du 17 décembre 2026

La [revue](revue-2026-12-17.md) constate que la boucle « un jalon par contexte » a produit 63 sous-jalons de SRC-001 et d’OBJ-001 sans aucune décision d’adoption. Les tâches d’évaluation reçoivent désormais un **critère de sortie**. L’exécution passe par **vagues de quatre voies parallèles**, un commit par jalon, intégrés par cherry-pick. [Vagues et critères](todo-priorites.md#vagues-parallèles) · [Lanceur Claude](lancer-implementation-claude.ps1)

| Ordre | Action | Débloque |
|---|---|---|
| 0 | Décider OBJ-001 et SRC-001 selon leurs critères. Les preuves commitées les remplissent. | OBJ-002, OBJ-004, SRC-002, SRC-003, puis toute la chaîne des tags |
| 1 | Quatre voies : objets et scènes, descriptions (deux vagues au plus), import, catalogue et exploitation | INT-015-OBJETS, INT-001, DIST-002, DIST-006 |
| 2 | A0 raccorde dans Tauri les lots techniquement prouvés : DIST-001, DIST-003, UI-010, IDX-002, puis CAT-010 | Sortie de 5 tâches REVIEW ou BLOCKED |
| 3 | INT-015 selon la décision D1 sur OBJ-008, puis la suite V1 dans l’ordre de `status-v1.py` | Parcours phare, puis INT-002 à INT-013 |

**Suivi des décisions.** ADR-0031 avait résolu D1 avec le gabarit. La décision actuelle sur le module IA et son repli figure dans ADR-0035. D2 reste ouverte pour les changements de suivi antérieurs et le retrait des worktrees déjà fusionnés.

## Recettes de la galerie locale · LON-003

La [liste des parcours LON-003](todo-priorites.md#parcours-visibles) compte quatre validations sur sept. Les trois parcours restants concernent la recherche enrichie [INT-015](#int-015). Le [plan d’action unique](plan-action-unique.md#état-au-19-décembre-2026) donne l’ordre de reprise et les principaux travaux au-delà de cette liste. Seule une action reproduite dans l’application permet de cocher un parcours.

| Parcours | Résultat et preuve |
|---|---|
| Import, grille et visionneuse | [INT-014](#int-014), `109730f`, `fa224bb`. Import par lots, recherche par nom, appareil ou mot-clé importé, ouverture et retour à la sélection. |
| HEIC et cache local | [IDX-007](#idx-007) et [IDX-009](#idx-009), `bbc52f0`, `b063a00`, `0a50050`. Après redémarrage, 394 miniatures affichées sur 394 copies, dont 384 HEIC. Cache de 8,81 Mio de JPEG, quota réglable. |
| Annotations personnelles | `139a455`, `59bf94b`. Les ajouts et corrections mettent à jour le plein texte et les filtres par mot-clé. La recette vérifie la persistance et la séparation des données importées. |

Le décodage HEIC dépend de libheif et HEVC sur le poste testé. La recette hors ligne couvre une source devenue indisponible pendant la session. Le démarrage avec un volume absent reste à qualifier. Les RAW restent dans [IDX-008](#idx-008). Les intégrations complètes INT-002 et INT-008 restent ouvertes. Les sous-jalons d’interface sont suivis séparément du compteur V1.

La file de travail détaille l’ordre des jalons, les preuves réutilisables et les critères de passage à l’interface. [File INT-015](todo-priorites.md#file-de-travail-int-015)

## Historique de la reprise du 17 décembre 2026

À cette date, **80 tâches V1 sur 160** étaient intégrées sur `main`. Pour la reprise actuelle, suivre la [file Visages et personnes](todo-priorites.md#visages-et-personnes) et le [registre des réservations](agent-coordination.md#réservation).

| Travaux ouverts | Statut | Condition de reprise |
|---|---|---|
| [OBJ-001](#obj-001) | REVIEW · objets | Vague 0 : décider selon le critère de sortie de la fiche. Les mesures complémentaires ne sont plus requises. |
| [SRC-001](#src-001) | REVIEW · scènes | Vague 0 : décider selon le critère de sortie de la fiche. |
| [OBJ-008](#obj-008) | BLOCKED · descriptions | Un candidat par vague, deux vagues au plus, puis décision D1. Avancer sur les tags sans attendre les phrases. |
| [UI-010](#ui-010) | BLOCKED · sélecteur WebView2 et relance vérifiés sur `task/ui-010` | Raccorder les décodeurs, les consommateurs des réglages et le registre du catalogue. |
| [CAT-010](#cat-010) | BLOCKED · lecture bornée vérifiée sur `task/cat-010` | Raccorder la reconstruction et vérifier la publication de la base dérivée et la sauvegarde. |
| [DIST-001](#dist-001) | REVIEW · archive, échéance et reprise testées sur `task/dist-001` | Raccorder le catalogue applicatif, les réglages, le déclenchement et la relance dans Tauri. |
| [DIST-003](#dist-003) | REVIEW · diagnostic expurgé et segment borné testés | Raccorder les états réels et démontrer la rotation de cinq journaux sur des fichiers applicatifs identifiés. |
| [IDX-002](#idx-002) | REVIEW · identité UNC et lecteur mappé comparées sous Windows | Raccorder l’inventaire et l’inscription au catalogue après preuve de séparation entre sources réseau et destinations. |

Le commit `7bad9bb` a confirmé l’écriture Git et le push du post-mortem sur `main`. La reprise longue doit vérifier ces opérations sur son propre environnement et ses worktrees. [Post-mortem du 14 décembre](post-mortem-reprise-v1-2026-12-14.md)

| Livré sur `main` | État vérifié |
|---|---|
| ARCH-001 et ARCH-002 · `920ff7d`, `153e352` | La fenêtre Tauri affiche l’écran React embarqué et reçoit la réponse de Rust. [Démarrage Windows](../../src-tauri/README.md) |
| ARCH-003 · `6e8ce29` | Le worker Python 3.12 démarre dans un environnement recréé avec le verrou uv. [Démarrage du worker](../../worker/README.md) |
| ARCH-004 et ARCH-005 · `1364e50`, `6f1a431` | Le graphe des modules est acyclique. Le schéma des entités et son exemple synthétique sont validés. [Modules](../architecture/modules.md) · [Contrats](../../contracts/README.md) |
| SEC-001 · `670a403` | Le contrat de lecture seule est validé. Les protections exécutables et leurs essais restent à réaliser dans les tâches SEC suivantes. [Contrat fichiers](../requirements/12-interfaces/filesystem-access-contract.md) |
| SEC-002 | `SourceRef` et `WritableRoot` sont opaques et incompatibles. [Preuve SEC-002](#sec-002) |
| ARCH-010 | Les données applicatives ont des emplacements locaux réservés et chaque écriture exige une preuve d’isolation. [Stockage local](../architecture/local-storage.md) |
| SEC-003 | Le flux d’un original est ouvert en lecture seule et ses métadonnées proviennent du même handle. [Preuve SEC-003](#sec-003) |
| SEC-004 | Les destinations et inscriptions de sources passent par un contrôle préalable sans écriture. [Preuve SEC-004](#sec-004) |
| ARCH-009 | Le registre des erreurs fixe les messages français et les conditions de reprise. `health_check` l’utilise. [Preuve ARCH-009](#arch-009) |
| ARCH-007 | Un test Rust échange avec le worker Python sur les flux standard et corrèle les réponses et erreurs. [Preuve ARCH-007](#arch-007) |
| SEC-005 | La sécurité des ouvertures et de la création exclusive est vérifiée sous Windows sur un volume NTFS synthétique. [Preuve SEC-005](#sec-005) |
| CAT-001 | Le schéma SQLite sépare les emplacements et les fiches logiques, et mutualise les analyses par contenu. [Preuve CAT-001](#cat-001) |
| CAT-002 | Les migrations SQLite sont versionnées et transactionnelles. Un catalogue existant est sauvegardé avant sa migration. [Preuve CAT-002](#cat-002) |
| CAT-003 | Deux connexions WAL sur un catalogue synthétique vérifient l’isolation des lectures pendant un import et la reprise après annulation. [Preuve CAT-003](#cat-003) |
| CAT-004 | Les dépôts SQLite publient les lots atomiquement et paginent les fiches par identifiant. [Preuve CAT-004](#cat-004) |
| CAT-005 | Un déplacement reconnu conserve la fiche et ses annotations sans fusionner les copies. [Preuve CAT-005](#cat-005) |
| ARCH-006 et ARCH-008 | Contrats V1 testés sur des exemples partagés. [Commandes](#arch-006) · [Progression](#arch-008) |
| CAT-006 | L’index FTS5 du catalogue suit les éditions et les annulations de transaction. [Preuve CAT-006](#cat-006) |
| ARCH-012 | Les contrôles Windows sont exécutés en parallèle par GitHub Actions. [Preuve ARCH-012](#arch-012) |
| ARCH-011 | Le corpus de contrats couvre les homonymes, le GPS absent et le NAS indisponible. [Preuve ARCH-011](#arch-011) |
| CAT-007 | Les résultats d’inférence sont publiés par version de modèle avec contrôle de la révision du fichier. [Preuve CAT-007](#cat-007) |
| AI-001 | L’environnement d’inférence CPU est vérifié sous Windows et la variante CUDA dispose d’un verrou dédié. [Preuve AI-001](#ai-001) |
| CAT-008 | Les travaux reprennent au dernier lot validé après réouverture du catalogue. [Preuve CAT-008](#cat-008) |
| AI-002 | Le diagnostic PyTorch mesure la VRAM et les précisions utilisables sur la RTX 3090 réelle. [Preuve AI-002](#ai-002) |
| QA-001 | Trois PNG synthétiques et un manifeste fournissent le corpus de référence. [Preuve QA-001](#qa-001) |
| UI-001 | Les premiers contrôles partagés exposent le focus, les erreurs et l’indisponibilité. [Preuve UI-001](#ui-001) |
| IDX-001 | Les sources locales s’inscrivent une seule fois après comparaison des identités du volume. [Preuve IDX-001](#idx-001) |
| UI-002 | Les couleurs, le focus et les états des contrôles sont définis par le thème sombre. [Preuve UI-002](#ui-002) |
| AI-003 | Le worker valide les demandes et isole les échecs par élément avec un backend d’essai. [Preuve AI-003](#ai-003) |
| IDX-003 | Le parcours récursif évite les jonctions et continue après un dossier inaccessible. [Preuve IDX-003](#idx-003) |
| UI-003 | Les onze rubriques disposent d’une navigation clavier et conservent leur contexte. [Preuve UI-003](#ui-003) |
| SRC-007 | Les dates et périodes françaises produisent des filtres éditables. [Preuve SRC-007](#src-007) |
| ANN-001 | Les titres et descriptions manuels persistent indépendamment des données importées. [Preuve ANN-001](#ann-001) |
| IDX-004 | L’indexeur présélectionne les formats compatibles en lecture seule. [Preuve IDX-004](#idx-004) |
| UI-004 | La galerie virtualise même 500 000 entrées synthétiques. [Preuve UI-004](#ui-004) |
| AI-005 | Les acquisitions de modèles partielles restent inactives et le cache fonctionne hors ligne. [Preuve AI-005](#ai-005) |
| ANN-002 | Les mots-clés personnels sont dédupliqués et mis à jour dans FTS5. [Preuve ANN-002](#ann-002) |
| SRC-008 | Les personnes citées sont résolues localement avec confirmation des homonymes. [Preuve SRC-008](#src-008) |
| UI-005 | La visionneuse propose le zoom, le plein écran et la miniature hors ligne. [Preuve UI-005](#ui-005) |
| AI-007 | Le pool VRAM protège les modèles utilisés et décharge les modèles inactifs. [Preuve AI-007](#ai-007) |
| ANN-003 | Les notes et favoris sont indépendants et filtrables. [Preuve ANN-003](#ann-003) |
| SRC-009 | Le parseur conserve le texte résiduel et propose région et pays pour les localités homonymes. [Preuve SRC-009](#src-009) |
| ANN-004 | Les albums conservent les fiches et les annotations quand on retire une association ou un album. [Preuve ANN-004](#ann-004) |
| UI-006 | Le panneau de la visionneuse indique la provenance des valeurs et les champs absents. [Preuve UI-006](#ui-006) |

<a id="priorités-produit-du-16-décembre-2026"></a>

### Parcours de référence et dépendances produit

**Objectif fonctionnel** — Importer un dossier local, ouvrir une fiche puis retrouver la même photo par ses métadonnées, sa description automatique ou ses mots-clés. CAT-006 et SRC-006 fournissent déjà le plein texte. Les jalons suivants détaillent la fiche enrichie dans le [scénario de recherche visuelle](recherche-visuelle.md).

1. **Préserver l’import local validé.** Rejouer [INT-014](#int-014) en cas de modification du catalogue, de l’index ou des images. Vérifier la réindexation sans doublon et la conservation des annotations.
2. **Produire des tags corrigibles.** Après OBJ-001, avancer sur OBJ-002 puis OBJ-003 et traduire les catégories avec OBJ-004 en parallèle. Après SRC-001, réaliser SRC-002 et OBJ-005 pour les scènes. Réunir les libellés dans OBJ-006, conserver les corrections dans OBJ-007.
3. **Décrire la scène et la publier.** Qualifier puis raccorder le module IA local avec [OBJ-008](#obj-008). Publier tags et descriptions actives et les rendre recherchables dans [INT-015](#int-015).
4. **Rechercher en langue naturelle avec les filtres.** Raccorder dans [INT-004](#int-004) les tags exacts, les personnes confirmées, le plein texte, le rapprochement avec la description et la proximité avec l’image. Afficher une seule occurrence par fiche même si plusieurs sources correspondent.

**Parcours de référence** — Utiliser des copies isolées annotées et des témoins sans correspondance. Une photo nommée « IMG_42.jpg » porte le mot-clé IPTC « Été ». La retrouver avec « ete » avant analyse. Après analyse, vérifier sur une sortie contrôlée « Un chien court sur le sable » et les tags « chien » et « plage ». La requête « ete sable » avec le filtre « plage » doit retrouver cette seule fiche. Un témoin qui mentionne « plage » uniquement dans sa description doit être exclu par le filtre. Corriger la phrase, rejeter le tag « plage », relancer et vérifier la disparition des anciennes correspondances et la conservation des ajouts manuels. Tester aussi le modèle réel sur le corpus annoté.

**Index par photo** — Relier les champs à l’identifiant stable de la fiche. Conserver les données techniques structurées, les textes importés, les saisies humaines et les analyses versionnées séparément. Refuser les résultats d’une révision périmée. Deux copies peuvent partager une analyse et garder leurs corrections propres. Mesurer le coût des descriptions avec [QA-003](#qa-003) dès les premières publications. Comparer les sources avant et après chaque parcours et contrôler les tentatives d’écriture.

Avant de commencer, vérifier `git status --short --branch`, actualiser `main` en avance rapide si nécessaire, puis réserver une tâche et ses chemins dans un worktree dédié. Après chaque tâche validée, consigner la preuve, mettre à jour le compteur, intégrer le commit identifié et pousser `main`. Les essais utilisent exclusivement des données synthétiques ou des copies dédiées. Le benchmark précoce [QA-003](#qa-003) couvre les métadonnées sur SSD. La mesure du pipeline complet reste ouverte.

### Repères pour l’interface

Garder les dossiers et collections accessibles à gauche, la grille au centre et les détails de la sélection à droite. Placer les filtres de consultation au-dessus de la grille, près de la recherche. Les mots-clés, notes et dates servent à retrouver les fiches dans le catalogue. Le volet « Sources et formats » définit, lui, le périmètre des prochains imports. Cette direction reprend la navigation de photothèque de Picasa et les filtres locaux de LiveGallery. [LiveGallery](https://livegalleryapp.com/features/)

Depuis la photo sélectionnée dans la galerie, le panneau de détails propose « Analyser la photo ». La visionneuse donne accès à la même action. L’analyse locale compare les visages détectés aux références nommées manuellement et marque les associations automatiques comme « À vérifier ». Dans la vue Personnes, on peut sélectionner les photos associées pour valider ou corriger les visages concernés. La fiche affiche les mots-clés des objets et scènes principaux et permet d’ajouter des mots-clés personnels. [Personnes](#int-005) · [Objets et mots-clés](#int-006)

## Tableau de bord

| Lot | Responsable | Fait / total | Progression |
|---|---|---:|---:|
| [Fondations et contrats](#lot-arch) | A0 | 12 / 12 | 100 % |
| [Protection des originaux](#lot-sec) | A12 | 10 / 12 | 83 % |
| [Catalogue](#lot-cat) | A1 | 9 / 10 | 90 % |
| [Indexation](#lot-idx) | A2 | 9 / 16 | 56 % |
| [Infrastructure IA](#lot-ai) | A3 | 10 / 11 | 91 % |
| [Interface](#lot-ui) | A8 | 9 / 10 | 90 % |
| [Recherche](#lot-src) | A4 | 5 / 12 | 42 % |
| [Visages](#lot-fac) | A5 | 7 / 13 | 54 % |
| [Objets et scènes](#lot-obj) | A6 | 4 / 8 | 50 % |
| [Géographie](#lot-geo) | A7 | 4 / 10 | 40 % |
| [Annotations](#lot-ann) | A9 | 8 / 8 | 100 % |
| [Intégration](#lot-int) | A0 | 1 / 15 | 7 % |
| [Validation](#lot-qa) | A10 | 1 / 14 | 7 % |
| [Sauvegarde et distribution](#lot-dist) | A11 | 0 / 10 | 0 % |
| [Localisation visuelle différée](#lot-v2-geo) | A7 | 0 / 6 | 0 % |
| **V1 uniquement** | A0 | **92 / 161** | **57 %** |
| **V2 différée** | A7 | **0 / 6** | **0 %** |

Cocher après revue du résultat et des critères liés. A0 renseigne la preuve (commit ou rapport) et recalcule chaque compteur sur les seules tâches DONE. Les prérequis sont cumulatifs. Le chemin du lot indique la zone de travail prévue, pas un dossier déjà créé. P0 désigne un prérequis ou un contrôle bloquant, P1 le reste de la V1, P2 la V2. M et L indiquent une charge relative moyenne ou forte.

<a id="lot-arch"></a>

## Fondations et contrats

A0 · `racine, contracts/ et CI` · [Tableau de bord](#tableau-de-bord)

### ARCH-001

- [x] **Initialiser Rust et Tauri 2** · A0 · P0 · M · DONE
  - Prérequis — Aucun
  - Références — [REQ-PRD-001](../requirements/00-product/product-vision.md), [REQ-API-001](../requirements/12-interfaces/frontend-backend-contract.md) · [ADR-0002](../adr/0002-rust-tauri-react.md)
  - Résultat attendu — La fenêtre Windows démarre et invoque une commande Rust locale.
  - Preuve — Commit `920ff7d`. Compilation Windows hors ligne avec `cargo build --offline --locked --manifest-path src-tauri/Cargo.toml` (Rust 1.90, Tauri 2.12.4). Windows UI Automation a observé « Le moteur local répond. » dans la fenêtre WebView2 après l’appel `health_check`. La commande n’accède à aucune source photo.

### ARCH-002

- [x] **Configurer React, TypeScript et Tailwind CSS** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-001](#arch-001)
  - Références — [REQ-UI-001](../requirements/08-user-interface/application-layout.md) · [ADR-0002](../adr/0002-rust-tauri-react.md)
  - Résultat attendu — Le premier écran typé s’affiche dans Tauri sans ressource distante.
  - Preuve — Commit `153e352`. `npm run build` valide TypeScript et produit le JavaScript et le CSS locaux dans `dist/`. Compilation Rust hors ligne avec le verrou Cargo. Windows UI Automation a observé « Le moteur local répond. » sur l’écran React embarqué dans WebView2.

### ARCH-003

- [x] **Initialiser Python avec uv** · A0 · P0 · M · DONE
  - Prérequis — Aucun
  - Références — [REQ-AI-001](../requirements/09-ai-engine/inference-pipeline.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md)
  - Résultat attendu — Le verrou de dépendances permet de recréer le processus IA dans un environnement vierge.
  - Preuve — Sous Windows, `uv --offline sync --locked` dans `worker/` a créé un environnement vierge avec CPython 3.12.9. Le démarrage par `uv --offline run --locked python -m core --check` a renvoyé le code 0. Un test par sous-processus a vérifié que la sortie standard restait vide et que le diagnostic arrivait sur le flux d’erreur. Le démarrage ne reçoit aucun chemin de source.

### ARCH-004

- [x] **Délimiter les modules et leurs responsabilités** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-001](#arch-001), [ARCH-003](#arch-003)
  - Références — [REQ-PRD-002](../requirements/00-product/scope-v1.md), [REQ-API-001](../requirements/12-interfaces/frontend-backend-contract.md) · [ADR-0002](../adr/0002-rust-tauri-react.md), [ADR-0029](../adr/0029-persistent-visual-inference.md)
  - Résultat attendu — Le graphe des modules est acyclique et chaque interface a un propriétaire.
  - Preuve — [Modules et interfaces de la V1](../architecture/modules.md). Le tri topologique a vérifié les 16 modules et 29 dépendances, avec un propriétaire unique par nœud. Les liens relatifs ont été vérifiés. La revue a confirmé que les interfaces React et Python ne transportent aucun chemin original et que les écritures passent par des destinations validées.

### ARCH-005

- [x] **Définir les entités partagées** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-004](#arch-004)
  - Références — [REQ-CAT-001](../requirements/02-catalog/data-model.md), [REQ-API-001](../requirements/12-interfaces/frontend-backend-contract.md) · [ADR-0005](../adr/0005-sqlite-catalog.md), [ADR-0016](../adr/0016-model-versioning.md)
  - Résultat attendu — Photo, fichier, analyse et correction ont des identifiants distincts et des exemples sérialisés.
  - Preuve — [Schéma et exemple V1](../../contracts/README.md) validés avec JSON Schema 2020-12. Contrôle des références de deux fichiers et deux photos partageant un contenu et une analyse, avec des corrections distinctes. Les cas d’identifiant absent, de version inconnue et de chemin dans un fichier ont été rejetés. Toutes les données d’exemple sont synthétiques.

### ARCH-006

- [x] **Spécifier les commandes de l’interface** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-005](#arch-005)
  - Références — [REQ-API-001](../requirements/12-interfaces/frontend-backend-contract.md), [REQ-API-004](../requirements/12-interfaces/search-contract.md) · [ADR-0002](../adr/0002-rust-tauri-react.md), [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Le client TypeScript et Rust acceptent les mêmes exemples paginés et rejettent une version inconnue.
  - Preuve — Les mêmes [exemples paginés](../../contracts/v1/examples/frontend-search.json) passent dans les décodeurs Rust et TypeScript. Les tests refusent une version inconnue et les réponses mal corrélées. Le [contrat des commandes](../requirements/12-interfaces/frontend-backend-contract.md) décrit les huit appels.

### ARCH-007

- [x] **Spécifier le dialogue Rust et Python** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-005](#arch-005)
  - Références — [REQ-API-002](../requirements/12-interfaces/rust-python-contract.md) · [ADR-0004](../adr/0004-interprocess-communication.md)
  - Résultat attendu — Une demande, sa réponse et une erreur sont corrélées par identifiant sur les flux standard.
  - Preuve — [Schéma du worker V1](../../contracts/v1/worker.schema.json) et [test Rust/Python](../../src-tauri/tests/qualify-worker.ps1). Sous Windows avec CPython 3.12.9, le test Rust reçoit sur le même flux une réponse `hello`, `VERSION_MISMATCH` et `INVALID_REQUEST` avec les identifiants attendus. Le schéma refuse les chemins transmis comme références, et les essais de cadrage confirment les refus UTF-8, les limites de taille et les diagnostics expurgés. Les tests utilisent des requêtes synthétiques. AI-003 et AI-004 réaliseront l’inférence et le raccordement au moteur.

### ARCH-008

- [x] **Définir les événements de progression** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-005](#arch-005)
  - Références — [REQ-API-003](../requirements/12-interfaces/indexing-events.md), [REQ-UI-007](../requirements/08-user-interface/indexing-dashboard.md) · [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Un consommateur distingue progression, pause, reprise et fin de deux travaux simultanés.
  - Preuve — Le [schéma V1](../../contracts/v1/indexing-progress.schema.json), les exemples et quatre tests Node vérifient deux travaux entrelacés, la pause, la reprise, la fin et la récupération après un saut de séquence.

### ARCH-009

- [x] **Unifier les erreurs** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-005](#arch-005)
  - Références — [REQ-API-005](../requirements/12-interfaces/error-handling.md), [REQ-ADM-003](../requirements/10-administration/logging.md) · [ADR-0004](../adr/0004-interprocess-communication.md), [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Chaque code indique si la reprise est possible et dispose d’un message français sans chemin privé.
  - Preuve — [Registre des erreurs V1](../../contracts/v1/error-codes.json) et [schéma](../../contracts/v1/error.schema.json). Les huit codes ont passé la validation JSON Schema 2020-12. `cargo test --offline --locked --manifest-path src-tauri/Cargo.toml` a validé trois tests sous Windows, dont l’erreur de version de `health_check` et l’expurgation d’un diagnostic synthétique avec un chemin UNC, un nom et des coordonnées. Les identifiants de corrélation sont générés par Rust. La journalisation reste suivie dans DIST-003.

### ARCH-010

- [x] **Définir la configuration et les chemins** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-004](#arch-004), [SEC-001](#sec-001)
  - Références — [REQ-API-006](../requirements/12-interfaces/filesystem-access-contract.md), [REQ-ADM-005](../requirements/10-administration/installation.md) · [ADR-0001](../adr/0001-local-first.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Le catalogue, les modèles, les journaux et les caches disposent de racines locales distinctes des sources.
  - Preuve — [Configuration et stockage local](../architecture/local-storage.md). Revue de la résolution `app_local_data_dir()` dans Tauri 2.12.4 et de la configuration versionnée. Contrôle des sept emplacements et des liens relatifs sur des chemins locaux et UNC fictifs. La validation des identités réelles et le raccordement des opérations d’écriture relèvent de SEC-004 et SEC-005.

### ARCH-011

- [x] **Fournir des données fictives aux agents** · A0 · P0 · L · DONE
  - Prérequis — [ARCH-006](#arch-006), [ARCH-007](#arch-007), [ARCH-008](#arch-008), [ARCH-009](#arch-009)
  - Références — [REQ-PRD-004](../requirements/00-product/user-stories.md), [REQ-API-001](../requirements/12-interfaces/frontend-backend-contract.md) · [ADR-0004](../adr/0004-interprocess-communication.md)
  - Résultat attendu — Les exemples couvrent une personne ambiguë, une photo sans GPS et un NAS absent, sans dépendance au GPU.
  - Preuve — Le [corpus synthétique](../../contracts/v1/examples/agent-corpus.json) couvre les homonymes, le GPS absent, le NAS indisponible avec miniature en cache et le démarrage du worker sans GPU. Les tests Node, le test Python et les quatre schémas V1 valident ces scénarios.

### ARCH-012

- [x] **Configurer l’intégration continue** · A0 · P0 · M · DONE
  - Prérequis — [ARCH-002](#arch-002), [ARCH-003](#arch-003)
  - Références — [REQ-NFR-005](../requirements/11-non-functional/reliability.md) · [ADR-0002](../adr/0002-rust-tauri-react.md), [ADR-0019](../adr/0019-windows-distribution.md)
  - Résultat attendu — Une branche Windows défectueuse est signalée par les contrôles de typage, compilation et format.
  - Preuve — Le contrôle des branches et des PR exécute en parallèle les tests Windows des crates Rust, de Tauri et de Python. Les commandes de formatage, lint, compilation, tests TypeScript et protocole Rust/Python passent sur GitHub Actions. [Exécution Windows](https://github.com/Mandrakx/photo-finder/actions/runs/49159806428).

<a id="lot-sec"></a>

## Protection des originaux

A12 · `crates/source-access/` · [Tableau de bord](#tableau-de-bord)

### SEC-001

- [x] **Formaliser le contrat de lecture seule** · A12 · P0 · M · DONE
  - Prérequis — Aucun
  - Références — [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md), [REQ-API-006](../requirements/12-interfaces/filesystem-access-contract.md) · [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Le contrat interdit toute mutation des originaux, y compris via sous-processus, et prévoit un refus si le chemin est incertain.
  - Preuve — Revue du [contrat fichiers](../requirements/12-interfaces/filesystem-access-contract.md) avec REQ-SEC-001, REQ-API-005 et ADR-0020. Le texte définit les opérations permises, le confinement des sous-processus et `UNSAFE_DESTINATION` avant toute création si l’identité ou l’isolation reste incertaine. L’implémentation et les essais d’intégrité relèvent des tâches SEC suivantes.

### SEC-002

- [x] **Séparer les types source et destination** · A12 · P0 · M · DONE
  - Prérequis — [SEC-001](#sec-001), [ARCH-004](#arch-004)
  - Références — [REQ-API-006](../requirements/12-interfaces/filesystem-access-contract.md), [REQ-NFR-004](../requirements/11-non-functional/security.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Une fonction d’écriture ne peut recevoir un chemin source ou une chaîne brute.
  - Preuve — [Crate `source-access`](../../crates/source-access/src/lib.rs). Sous Windows, `cargo test --locked --offline --manifest-path crates/source-access/Cargo.toml` a validé cinq rejets à la compilation (construction externe des deux types, `SourceRef`, `&str` et `&Path` comme destination) et le refus d’écriture à l’exécution sur une autorisation fabriquée pour l’essai. Aucun fichier photo n’a servi au test. SEC-003 et SEC-004 fourniront les opérations de lecture et de validation des destinations.

### SEC-003

- [x] **Ouvrir les originaux en lecture seule** · A12 · P0 · M · DONE
  - Prérequis — [SEC-002](#sec-002)
  - Références — [REQ-API-006](../requirements/12-interfaces/filesystem-access-contract.md), [REQ-NFR-004](../requirements/11-non-functional/security.md), [REQ-IDX-003](../requirements/01-indexing/filesystem-scanning.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Le module n’expose que lecture et inspection, sans accès d’écriture, suppression ni modification d’attributs.
  - Preuve — [Module d’ouverture](../../crates/source-access/src/original.rs). Sous Windows, `cargo test --locked --offline --manifest-path crates/source-access/Cargo.toml` a validé 5 tests unitaires et 6 tests de compilation négatifs. Le test de lecture vérifie les octets, la date de modification et les permissions d’une image synthétique avant et après ouverture. L’ouverture refuse les dossiers et les points de réanalyse en bout de chemin. Les préfixes UNC et verbatim restent réservés au contrôle d’identité de SEC-005. La validation des parents, des lecteurs mappés et des alias relève également de SEC-005.

### SEC-004

- [x] **Valider les destinations d’écriture** · A12 · P0 · M · DONE
  - Prérequis — [SEC-002](#sec-002), [ARCH-010](#arch-010)
  - Références — [REQ-API-006](../requirements/12-interfaces/filesystem-access-contract.md), [REQ-NFR-004](../requirements/11-non-functional/security.md), [REQ-IDX-008](../requirements/01-indexing/thumbnail-generation.md), [REQ-IDX-001](../requirements/01-indexing/source-management.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md), [REQ-ADM-001](../requirements/10-administration/backup.md) · [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Les racines imbriquées, sorties relatives, répertoires sources et destinations non résolues sont refusés avant création.
  - Preuve — [Contrôle des destinations](../../crates/source-access/src/destination.rs). Sous Windows, `cargo test --locked --offline --manifest-path crates/source-access/Cargo.toml` a validé 10 tests unitaires et 6 tests de compilation négatifs. Les essais vérifient le refus des recouvrements dans les deux sens, des noms non simples, des cibles existantes et des racines non résolues. Une proposition séparée peut passer ce contrôle sans produire de fichier ni délivrer de `WritableRoot`. La preuve d’identité par handles et la création restent du ressort de SEC-005.

### SEC-005

- [x] **Bloquer liens, jonctions et alias réseau** · A12 · P0 · L · DONE
  - Prérequis — [SEC-003](#sec-003), [SEC-004](#sec-004)
  - Références — [REQ-API-006](../requirements/12-interfaces/filesystem-access-contract.md), [REQ-NFR-004](../requirements/11-non-functional/security.md), [REQ-IDX-003](../requirements/01-indexing/filesystem-scanning.md), [REQ-IDX-001](../requirements/01-indexing/source-management.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — La validation par identité et handles couvre liens physiques, UNC, lecteurs mappés et substitution entre contrôle et écriture. En cas de doute, l’opération échoue.
  - Preuve — [Registre des racines](../../crates/source-access/src/root_registry.rs) et [ouverture Windows relative à un handle](../../crates/source-access/src/windows_access.rs), consolidés à partir de `ecc403c` et `086b3de`. Le registre compare les identifiants de volume et de répertoire, conserve les handles de la destination et des sources pendant l’écriture et exige un nom libre. Sur `5e09b23`, deux [tests de régression](../../crates/source-access/tests/read_guard.rs) ont montré que la lecture suivait une jonction parente et acceptait un fichier à liens physiques multiples. Après consolidation, les deux accès sont refusés et la lecture d’un fichier ordinaire reste fonctionnelle. Sous Windows sur NTFS, `cargo test --locked --offline --manifest-path crates/source-access/Cargo.toml` a validé 15 tests d’exécution et 7 tests de compilation négatifs avec des données synthétiques. Le module refuse les chemins UNC, les volumes distants mappés et les autres identités non démontrées. La prise en charge SMB et les essais sur partage réel relèvent d’IDX-002 et SEC-013.

### SEC-006

- [x] **Isoler les outils externes et l’IA** · A12 · P0 · M · DONE
  - Prérequis — [SEC-005](#sec-005), [ARCH-007](#arch-007)
  - Références — [REQ-API-002](../requirements/12-interfaces/rust-python-contract.md), [REQ-API-006](../requirements/12-interfaces/filesystem-access-contract.md), [REQ-NFR-004](../requirements/11-non-functional/security.md), [REQ-IDX-005](../requirements/01-indexing/metadata-extraction.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md), [ADR-0020](../adr/0020-original-files-immutability.md), [ADR-0024](../adr/0024-windows-worker-confinement.md)
  - Résultat attendu — Les processus reçoivent des flux ou copies temporaires confinés au cache, jamais un droit de mutation des sources.
  - Preuve — `cd170e9` sur main. [Recette Windows](../../src-tauri/tests/qualify-worker.ps1) validée deux fois avec CPython 3.12.9. Le lanceur vérifie le jeton LPAC avant exécution. Le worker négocie le protocole et la sonde traite le flux autorisé. Les lectures, ouvertures en écriture et énumérations de la source synthétique sont refusées. Noms, empreintes, dates de modification et droits sont préservés. Sept tests Rust et Clippy strict réussis.

### SEC-007

- [x] **Confiner les annotations au catalogue** · A12 · P0 · L · DONE
  - Prérequis — [ANN-001](#ann-001), [ANN-002](#ann-002), [ANN-006](#ann-006)
  - Références — [REQ-ANN-001](../requirements/07-annotations/manual-annotations.md), [REQ-GEO-005](../requirements/06-geolocation/manual-geolocation.md), [REQ-ANN-002](../requirements/07-annotations/tags.md), [REQ-FAC-005](../requirements/04-face-recognition/manual-corrections.md), [REQ-OBJ-003](../requirements/05-object-recognition/automatic-tagging.md), [REQ-ANN-005](../requirements/07-annotations/batch-editing.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Toute correction persiste en base, aucun fichier annexe n’apparaît dans les sources.
  - Preuve — Audit A0 sur `0a44d04`. Les corrections, dates, mots-clés, préférences, zones et associations passent par les connexions SQLite. Le test combiné écrit uniquement dans le catalogue et vérifie octets, dates, permissions et liste de fichiers sur une source synthétique inscriptible. Les modules qui ajouteront d’autres corrections restent soumis au même invariant. SEC-011 contrôle les parcours intégrés.

### SEC-008

- [x] **Protéger les exports** · A12 · P0 · M · DONE
  - Prérequis — [ANN-008](#ann-008)
  - Références — [REQ-ANN-006](../requirements/07-annotations/annotation-export.md), [REQ-API-006](../requirements/12-interfaces/filesystem-access-contract.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Un export échoue avant écriture vers un alias source ou un fichier existant et réussit dans une destination distincte.
  - Preuve — Audit A0 sur `6810f3d`. 25 tests d’accès source et le test d’export catalogue rejoués. La validation refuse les jonctions, recouvrements et identités incertaines. Chaque export crée exclusivement un fichier par le handle épinglé, refuse un nom occupé et préserve le contenu, les dates, les permissions et la liste des fichiers synthétiques.

### SEC-009

- [x] **Empêcher toute suppression des doublons** · A12 · P0 · M · DONE
  - Prérequis — [IDX-010](#idx-010), [ARCH-006](#arch-006)
  - Références — [REQ-IDX-006](../requirements/01-indexing/duplicate-detection.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0011](../adr/0011-incremental-indexing.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Ni commande Tauri ni action de galerie ne peut effacer ou déplacer une copie physique.
  - Preuve — Audit A0 sur `91f0e14`. Le gestionnaire Tauri expose la vérification moteur et la sélection de sources, sans plugin d’accès aux fichiers ni capacité de mutation des originaux. Les actions de galerie et visionneuse sont des opérations de consultation. Le retrait d’une source agit sur la liste locale de sélection et les opérations sur les fiches touchent SQLite. Trois tests indexeur et le test catalogue des copies distinctes rejoués. INT-010 doit refaire le contrôle sur le parcours Doublons raccordé.

### SEC-010

- [x] **Séparer retrait du catalogue et suppression** · A12 · P0 · L · DONE
  - Prérequis — [CAT-005](#cat-005), [CAT-004](#cat-004), [SEC-005](#sec-005)
  - Références — [REQ-CAT-002](../requirements/02-catalog/photo-lifecycle.md), [REQ-IDX-001](../requirements/01-indexing/source-management.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md), [REQ-ANN-004](../requirements/07-annotations/albums.md), [REQ-ADM-002](../requirements/10-administration/restore.md) · [ADR-0005](../adr/0005-sqlite-catalog.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Retirer un élément masque sa référence sans toucher au fichier ni aux copies restantes.
  - Preuve — `47e54e9`. 27 tests Rust, cinq tests de schéma, format et Clippy strict validés. Une exclusion persistante masque la fiche dans la galerie, la recherche, les albums et les doublons après réouverture et mise à jour. La réintégration rend les annotations d’origine. Octets, dates, permissions et liste des fichiers synthétiques contrôlés. Le pipeline d’import peut consulter l’exclusion par source et clé d’emplacement.

### SEC-011

- [ ] **Vérifier l’intégrité des originaux dans la CI** · A12 · P0 · M · TODO
  - Prérequis — [INT-003](#int-003), [INT-008](#int-008), [QA-001](#qa-001), [ARCH-012](#arch-012)
  - Références — [REQ-CAT-004](../requirements/02-catalog/data-integrity.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Sur un dossier de copies, le manifeste (noms, tailles, dates de modification, empreintes) est identique avant et après import, analyse et correction, et aucun fichier n’est ajouté. Le test tourne dans la CI Windows. Reprend SEC-012 et SEC-015 ([ADR-0027](../adr/0027-proportionate-security.md)).
  - Preuve — À renseigner.

### SEC-013

- [ ] **Valider une source SMB en lecture seule** · A12 · P0 · M · TODO
  - Prérequis — [INT-001](#int-001), [QA-009](#qa-009)
  - Références — [REQ-IDX-007](../requirements/01-indexing/network-storage.md), [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [ADR-0012](../adr/0012-network-storage.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — L’import et la consultation fonctionnent sur un partage NAS monté en lecture seule.
  - Preuve — À renseigner.

<a id="lot-cat"></a>

## Catalogue

A1 · `crates/catalog/` · [Tableau de bord](#tableau-de-bord)

### CAT-001

- [x] **Concevoir le schéma SQLite** · A1 · P0 · M · DONE
  - Prérequis — [ARCH-005](#arch-005)
  - Références — [REQ-CAT-001](../requirements/02-catalog/data-model.md) · [ADR-0005](../adr/0005-sqlite-catalog.md)
  - Résultat attendu — Le schéma représente plusieurs emplacements pour un contenu, avec personnes, lieux et annotations reliés.
  - Preuve — [Schéma SQLite](../../crates/catalog/migrations/0001_initial.sql) et [description des relations](../../crates/catalog/README.md). Cinq essais SQLite en mémoire ont chargé l’exemple synthétique d’ARCH-005 et vérifié la mutualisation d’une analyse, la conservation de corrections indépendantes, la provenance des métadonnées, les relations de personnes et de lieux, les clés étrangères et le changement de révision. Aucun fichier photo n’a servi aux essais. Le versionnement et l’ouverture de la base applicative relèvent des tâches CAT suivantes.

### CAT-002

- [x] **Versionner les migrations** · A1 · P0 · M · DONE
  - Prérequis — [CAT-001](#cat-001), [ARCH-010](#arch-010), [SEC-005](#sec-005)
  - Références — [REQ-CAT-003](../requirements/02-catalog/database-migrations.md) · [ADR-0005](../adr/0005-sqlite-catalog.md), [ADR-0017](../adr/0017-backup-and-recovery.md)
  - Résultat attendu — Une base neuve et une version antérieure migrent sans perte, un échec annule la transaction.
  - Preuve — [Moteur de migration](../../crates/catalog/src/migrations.rs). `cargo test --locked --offline --manifest-path crates/catalog/Cargo.toml` a validé quatre tests sous Windows, dont l’équivalence d’un catalogue neuf et de la base CAT-001 migrée, la réouverture de la sauvegarde v0 avec ses données, l’annulation après échec SQL et le refus d’une version plus récente ou d’un document étranger. La sauvegarde créée exclusivement passe par `WritableRoot` et est synchronisée avant la migration. Aucun original n’a été utilisé.

### CAT-003

- [x] **Configurer WAL, index et transactions** · A1 · P0 · M · DONE
  - Prérequis — [CAT-002](#cat-002)
  - Références — [REQ-CAT-004](../requirements/02-catalog/data-integrity.md) · [ADR-0005](../adr/0005-sqlite-catalog.md)
  - Résultat attendu — Une recherche concurrente voit un état cohérent pendant un import.
  - Preuve — [Connexions SQLite](../../crates/catalog/src/connections.rs) et [migration v2](../../crates/catalog/migrations/0002_catalog_indexes.sql). Sur un catalogue synthétique sous Windows, deux connexions WAL vérifient qu’un import en cours reste invisible, qu’un lecteur conserve son instantané pendant une validation concurrente et qu’une nouvelle lecture voit l’état validé. Les essais vérifient aussi l’annulation sur contrainte, le refus des écritures côté lecteur, la migration v1 → v2 avec sauvegarde et l’utilisation de l’index de recherche par contenu. L’ouverture du catalogue persistant par l’application exige encore la validation de la base et de ses fichiers auxiliaires. Aucun original n’a été utilisé.

### CAT-004

- [x] **Implémenter les dépôts de données** · A1 · P0 · L · DONE
  - Prérequis — [CAT-003](#cat-003), [ARCH-009](#arch-009)
  - Références — [REQ-CAT-001](../requirements/02-catalog/data-model.md), [REQ-CAT-004](../requirements/02-catalog/data-integrity.md) · [ADR-0005](../adr/0005-sqlite-catalog.md)
  - Résultat attendu — Les écritures groupées sont atomiques et les lectures paginées ont un ordre stable.
  - Preuve — Tests Rust `repository_pages_and_keeps_each_provenance_distinct` et `repository_rolls_back_a_failed_batch_and_preserves_a_file_revision` sur catalogues synthétiques Windows. Ils vérifient le curseur stable, le partage des analyses, la séparation des corrections et l’annulation du lot après une violation de clé étrangère. [Dépôts SQLite](../../crates/catalog/README.md#dépôts-de-données)

### CAT-005

- [x] **Conserver les identifiants des photos** · A1 · P0 · M · DONE
  - Prérequis — [CAT-004](#cat-004)
  - Références — [REQ-CAT-002](../requirements/02-catalog/photo-lifecycle.md), [REQ-CAT-001](../requirements/02-catalog/data-model.md) · [ADR-0005](../adr/0005-sqlite-catalog.md), [ADR-0011](../adr/0011-incremental-indexing.md)
  - Résultat attendu — Une source déplacée puis reconnue retrouve ses annotations sans fusionner deux copies distinctes.
  - Preuve — `CatalogChange::MoveFile` et `CatalogReader::files_by_content` ([dépôts](../../crates/catalog/src/repository.rs)). Test Rust `moved_file_keeps_its_photo_and_never_merges_copies` sur catalogue synthétique Windows : deux copies d’un même contenu restent deux fiches. Le déplacement garde `file_id`, fiche et corrections. Les essais couvrent un emplacement de départ périmé, une révision ou un contenu différent et une destination occupée. Plusieurs candidats par contenu relèvent de l’indexeur (IDX-011), qui ne doit rien réaffecter sans lever l’ambiguïté. Aucun original n’a été utilisé.

### CAT-006

- [x] **Créer l’index FTS5** · A1 · P0 · M · DONE
  - Prérequis — [CAT-004](#cat-004)
  - Références — [REQ-SRC-003](../requirements/03-search/full-text-search.md) · [ADR-0005](../adr/0005-sqlite-catalog.md)
  - Résultat attendu — Créer, renommer puis retirer un mot-clé met à jour immédiatement les résultats.
  - Preuve — La [migration FTS5 v3](../../crates/catalog/migrations/0003_annotation_fts.sql) initialise l’index depuis un catalogue existant. Les tests couvrent la création, le renommage, le retrait, les accents et l’annulation de transaction. SRC-006 étend la recherche aux autres champs et à la galerie.

### CAT-007

- [x] **Versionner les analyses** · A1 · P0 · M · DONE
  - Prérequis — [CAT-004](#cat-004)
  - Références — [REQ-AI-004](../requirements/09-ai-engine/model-upgrades.md), [REQ-CAT-001](../requirements/02-catalog/data-model.md) · [ADR-0016](../adr/0016-model-versioning.md)
  - Résultat attendu — Une analyse périmée peut être recalculée sans écraser une validation manuelle.
  - Preuve — Le dépôt lit la version exacte du modèle et vérifie la révision du fichier avant de publier le résultat. Deux tests synthétiques vérifient le refus des résultats tardifs, la répétition idempotente et la conservation des corrections. [Dépôts SQLite](../../crates/catalog/README.md#dépôts-de-données)

### CAT-008

- [x] **Persister les traitements** · A1 · P0 · M · DONE
  - Prérequis — [CAT-004](#cat-004), [ARCH-008](#arch-008)
  - Références — [REQ-AI-001](../requirements/09-ai-engine/inference-pipeline.md), [REQ-NFR-005](../requirements/11-non-functional/reliability.md), [REQ-CAT-004](../requirements/02-catalog/data-integrity.md) · [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Un redémarrage récupère les travaux interrompus sans doubler les résultats.
  - Preuve — La [migration SQLite v4](../../crates/catalog/migrations/0004_background_jobs.sql) persiste les travaux. Après réouverture d’un fichier SQLite synthétique, les tests retrouvent le dernier lot validé, sans doublon. Résultats, avancement et suivi sont atomiques. Les pauses et attentes de source sont préservées.

### CAT-009

- [x] **Isoler les bases dérivées du catalogue** · A1 · P1 · M · DONE
  - Prérequis — [CAT-002](#cat-002)
  - Références — [REQ-CAT-005](../requirements/02-catalog/derived-databases.md) · [ADR-0022](../adr/0022-derived-databases.md), [ADR-0005](../adr/0005-sqlite-catalog.md)
  - Résultat attendu — Un fichier par fonction (empreintes perceptuelles, index sérialisés) vit dans le stockage applicatif, séparé du catalogue de référence. Aucune décision humaine n’y est stockée seule. Les liens passent par des identifiants stables.
  - Preuve — Commit `c7a5bb6`. Le moteur peut créer deux fichiers SQLite distincts sous une racine validée. Les empreintes référencent le contenu et les membres des index référencent leur entité et sa révision. Sur données synthétiques, le test Rust vérifie les schémas, le refus de remplacement et la conservation du catalogue octet pour octet. Les 21 tests Rust et les 5 tests Python du catalogue passent. La reconstruction relève de CAT-010.

### CAT-010

- [ ] **Versionner, refuser et reconstruire une base dérivée** · A1 · P1 · M · BLOCKED
  - Prérequis — [CAT-009](#cat-009)
  - Références — [REQ-CAT-005](../requirements/02-catalog/derived-databases.md), [REQ-CAT-003](../requirements/02-catalog/database-migrations.md) · [ADR-0022](../adr/0022-derived-databases.md), [ADR-0015](../adr/0015-background-jobs.md), [ADR-0017](../adr/0017-backup-and-recovery.md)
  - Résultat attendu — Chaque base dérivée porte version de schéma et version minimale requise. Un schéma plus récent est refusé sans écriture avec un message explicite. Une base absente ou illisible se reconstruit en tâche de fond sans toucher au catalogue. La sauvegarde exclut ces bases.
  - Preuve partielle — Commit `fd79535`. Le catalogue vérifie les versions et le schéma dans la transaction de lecture remise au consommateur. Les essais synthétiques couvrent les deux versions trop récentes, le mauvais type de base et un fichier tronqué, avec comparaison des octets. Les 24 tests Rust et les 5 tests Python passent, ainsi que Clippy.
  - Reprise locale — `cf6721f` et `7ec0dac` sur `task/cat-010`. La reconstruction d’une base absente publie sous un nom libre. Le correctif borne la lecture d’une base existante avant allocation. L’essai synthétique vérifie le refus au-delà de la limite et la préservation des octets. Les 28 tests du catalogue, les 25 contrôles d’accès source, le formatage et Clippy strict sur le catalogue passent.
  - Reprise — Raccorder le recalcul aux producteurs IDX-015 et SRC-004 et publier la base reconstruite avec remplacement sécurisé du fichier applicatif endommagé. Le stockage actuel permet uniquement la création exclusive. Vérifier la sauvegarde et la restauration avec DIST-001 et DIST-002.

<a id="lot-idx"></a>

## Indexation

A2 · `crates/indexer/` · [Tableau de bord](#tableau-de-bord)

### IDX-001

- [x] **Enregistrer les sources locales** · A2 · P1 · M · DONE
  - Prérequis — [SEC-005](#sec-005), [CAT-004](#cat-004)
  - Références — [REQ-IDX-001](../requirements/01-indexing/source-management.md), [REQ-UI-008](../requirements/08-user-interface/settings.md) · [ADR-0011](../adr/0011-incremental-indexing.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Un dossier autorisé est enregistré une seule fois, sans créer de fichier dans ce dossier.
  - Preuve — Le dépôt [inscrit les sources locales par identité réelle](../../crates/catalog/README.md) et réutilise le même identifiant lors d’une seconde inscription. Les essais Windows refusent les racines qui se recouvrent, les identités incertaines et les chemins UNC. Après un échec SQLite, le registre et les dossiers témoins sont intacts.

### IDX-002

- [ ] **Accepter SMB et UNC** · A2 · P1 · M · REVIEW
  - Prérequis — [IDX-001](#idx-001)
  - Références — [REQ-IDX-007](../requirements/01-indexing/network-storage.md), [REQ-UI-008](../requirements/08-user-interface/settings.md), [REQ-NFR-007](../requirements/11-non-functional/resource-consumption.md), [REQ-IDX-001](../requirements/01-indexing/source-management.md) · [ADR-0012](../adr/0012-network-storage.md)
  - Résultat attendu — Un chemin UNC et son lecteur mappé ne produisent pas deux imports.
  - Preuve partielle — `6b99b27` sur `task/idx-002`. 27 contrôles d’accès source et Clippy strict validés. Un mappage de test temporaire et son chemin UNC ont produit la même identité SMB Windows par handles de lecture sur un dossier synthétique. Le mappage a été retiré. Reste à prouver la séparation avec les destinations avant d’activer l’inscription et de vérifier une seule entrée dans le catalogue.

### IDX-003

- [x] **Parcourir les dossiers récursivement** · A2 · P1 · M · DONE
  - Prérequis — [IDX-001](#idx-001)
  - Références — [REQ-IDX-003](../requirements/01-indexing/filesystem-scanning.md) · [ADR-0011](../adr/0011-incremental-indexing.md)
  - Résultat attendu — Un cycle de jonctions ne boucle pas et un accès refusé n’interrompt pas le reste du parcours.
  - Preuve — L’inventaire par handles part d’une racine inscrite et continue après une jonction ou un dossier inaccessible. Les essais Windows vérifient 800 fichiers parcourus sans doublon et préservent les contenus et attributs synthétiques. [Parcours](../../crates/source-access/src/inventory.rs)

### IDX-004

- [x] **Sélectionner les formats compatibles** · A2 · P1 · M · DONE
  - Prérequis — [IDX-003](#idx-003)
  - Références — [REQ-IDX-002](../requirements/01-indexing/supported-formats.md), [REQ-IDX-003](../requirements/01-indexing/filesystem-scanning.md) · [ADR-0011](../adr/0011-incremental-indexing.md)
  - Résultat attendu — Les extensions en majuscules sont reconnues et les contenus incompatibles sont signalés.
  - Preuve — L’[indexeur](../../crates/indexer/README.md) vérifie les extensions sans distinction de casse et lit au plus 4 Kio par handle contrôlé. Les tests Windows couvrent les variantes de formats, les contenus incompatibles et les fichiers temporaires ou exclus. La validation complète des RAW et le décodage relèvent des décodeurs.

### IDX-005

- [x] **Extraire EXIF, IPTC et XMP** · A2 · P0 · M · DONE
  - Prérequis — [IDX-004](#idx-004), [SEC-006](#sec-006)
  - Références — [REQ-IDX-005](../requirements/01-indexing/metadata-extraction.md), [REQ-GEO-001](../requirements/06-geolocation/gps-extraction.md) · [ADR-0011](../adr/0011-incremental-indexing.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Extraire avec ExifTool sur copie isolée les dates et leur provenance, le décalage disponible, l’appareil, l’objectif, les réglages, l’orientation, le GPS et les mots-clés. Préserver les champs lisibles si une valeur manque ou est invalide.
  - Preuve — `8986aef` pour la normalisation et `e016c7d` pour l’extraction. Le JPEG synthétique lu en flux donne l’appareil EXIF « Appareil », « Été » en IPTC et « Voyage » en XMP avec ExifTool 13.69 et Strawberry Perl 5.40.5.1. La recette vérifie date de secours, révision, refus d’accès à la source, noms, SHA, dates et ACL. Le packaging du runtime près de l’exécutable reste nécessaire.

### IDX-006

- [x] **Décoder JPEG, PNG, WebP et TIFF** · A2 · P0 · M · DONE
  - Prérequis — [IDX-004](#idx-004), [SEC-006](#sec-006)
  - Références — [REQ-IDX-002](../requirements/01-indexing/supported-formats.md) · [ADR-0013](../adr/0013-thumbnail-cache.md)
  - Résultat attendu — Les quatre formats donnent un aperçu orienté et un fichier tronqué produit une erreur isolée.
  - Preuve — `e9151d8` intègre le décodeur de `514bfcc`. Les tests comparent chaque pixel de quatre images asymétriques orientées et traitent le fichier valide après un JPEG tronqué. Les TIFF surdimensionnés sont refusés. Les 12 tests de l’indexeur combiné, le formatage et Clippy strict passent sur Windows. Accès par `open_original`, contenu, noms, dates et permissions des fixtures synthétiques contrôlés.

### IDX-007

- [x] **Décoder HEIC** · A2 · P1 · M · DONE
  - Prérequis — [IDX-006](#idx-006)
  - Références — [REQ-IDX-002](../requirements/01-indexing/supported-formats.md) · [ADR-0013](../adr/0013-thumbnail-cache.md)
  - Résultat attendu — libheif extrait l’image principale et signale un codec absent.
  - Preuve — Windows x64, libheif 1.19.8 avec HEVC fournie par GIMP 3. Les 21 tests de l’indexeur passent, dont la mire HEIC synthétique, les deux tailles de rendu, le refus d’un fichier invalide et d’une empreinte périmée. Quatre copies HEIC isolées ont produit un aperçu de 1 600 × 977 et trois miniatures de 240 × 320. Disponibilité signalée dans Paramètres. [Recette](../../src-tauri/README.md#affichage-heic-local).
  - Recette IDX-007-PANO et IDX-009 — Sur 394 copies locales isolées, le premier passage a affiché 393 miniatures. Un panorama de 14 002 × 3 858 dépassait le budget de copie du plan RVB complet. La réduction dans libheif avant copie produit une miniature de 320 × 88 et un aperçu de 1 600 × 441. Après correction et redémarrage, la grille WebView2 a chargé les 394 miniatures en parcourant sept pages, dont 384 HEIC, six JPEG, deux PNG et deux WebP. Les paramètres indiquent 394 entrées pour 8,81 Mio de JPEG. Les douze premières tuiles étaient disponibles 1,55 s après lancement avec le cache déjà alimenté. Mesure ponctuelle sur ce poste.

### IDX-008

- [ ] **Lire les aperçus RAW et intégrer LibRaw** · A2 · P1 · M · TODO
  - Prérequis — [IDX-006](#idx-006)
  - Références — [REQ-IDX-002](../requirements/01-indexing/supported-formats.md) · [ADR-0013](../adr/0013-thumbnail-cache.md)
  - Résultat attendu — Une miniature intégrée exploitable est privilégiée, sinon le décodage est tenté et le modèle non pris en charge est signalé.
  - Revue A0 U11.22 — `8fb71ad` intégré en `32f4a62` (`crates/indexer/src/decode/raw.rs`, `crates/indexer/tests/raw.rs`). Un champ JPEG TIFF incomplet déclenche le repli. Si le décodeur est indisponible, le décodage, la miniature et l’aperçu signalent `InvalidImage`. La recette confirme la priorité à l’aperçu intégré exploitable et `Unsupported` pour un RAW sans aperçu ni déclaration endommagée. Sur main, 68 tests indexeur, 13 essais RAW/décodage, 4 essais du repli et la recette HEIC native réussissent. Journaux dans `target/plan-unique/controles` (`Integration-7d506e28-1d61-4750-bf5c-86d472230b09.log`, `Recette-131498fa-ec5e-47b6-97df-38de092789f6.log`, `Recette-806ad68c-2721-4030-a544-0a667cadbaa6.log`, `Recette-6660e1bb-7689-4f55-829b-15f323173e2c.log`). Reprendre le raccordement LibRaw avec la réservation des dépendances partagées au registre, puis qualifier le repli natif, l’orientation et le diagnostic par fichier dans WebView2 sur des copies isolées. Données synthétiques, worktree conservé et réservation de revue libérée.
  - Revue A0 U11.22 — `01234a2` intégré en `5abc81f`, puis correctif de recette `02c6324` intégré en `c9f81b1` (`crates/indexer/src/decode/raw.rs`, `crates/indexer/tests/raw.rs`). Un IFD déjà visité ne masque plus le grand aperçu. La miniature de la mire atteint 320 × 160. Le repli simulé et le diagnostic `Unsupported` sont validés. Le premier passage a détecté une collision d’horodatage entre dossiers de recette. Après ajout d’un compteur et validation ciblée dans le worktree, la suite sur `main` passe (66 tests indexeur, 12 essais RAW/décodage, 3 essais de repli simulé et 1 essai HEIC natif ignoré par défaut). Journaux dans `target/plan-unique/controles` (`Integration-b9dd1d33-521e-45f7-bfac-21b7d32fca8e.log`, `Recette-4405fd37-ab31-4287-a811-e01dca7b1985.log`, `Recette-712044f9-85ee-4c46-94d3-33e06e08c983.log`, `Recette-906a4107-a15d-405e-8d0b-a193830a7e48.log`). Le registre précise les dépendances partagées à réserver pour raccorder LibRaw. Qualifier ensuite le repli natif, l’orientation et le diagnostic par fichier dans WebView2 sur des copies isolées. Données synthétiques, aucun original utilisé, worktree conservé et réservation de revue libérée.
  - Revue A0 U11.22 — `9f526a7` intégré en `8e23727` (`crates/indexer/src/decode/raw.rs`, `crates/indexer/tests/raw.rs`). Le grand aperçu JPEG est choisi pour les pointeurs SubIFD de type LONG et IFD. La recette vérifie le repli simulé et le retour `Unsupported` au décodage, à la génération de la miniature et au rendu de l’aperçu. Sur `main`, 65 tests indexeur, 11 essais RAW/décodage, 3 essais du repli simulé et la recette HEIC native réussissent. Journaux dans `target/plan-unique/controles` (`Integration-72b4503a-21ef-48de-97b5-6ae3cf0f9f6c.log`, `Recette-24674a0a-2157-4a2c-ab73-da32e1bd014b.log`, `Recette-d5fa0af2-4be4-4cc0-99e9-8f47dc49b9ce.log`, `Recette-5f627668-8cf3-48d9-a05a-4330df0f1b9f.log`). Reprendre en réservant les manifestes, le verrou Cargo et la distribution Windows pour le raccordement de LibRaw, puis qualifier le repli natif, le rendu orienté et le diagnostic par fichier dans WebView2 sur des copies isolées. Données synthétiques, worktree conservé et réservation de revue libérée.
  - Revue A0 U11.22 — `1088386` intégré en `4c001c5` (`crates/indexer/src/decode/raw.rs`, `crates/indexer/tests/raw.rs`). Une longueur JPEG déclarée au-delà du fichier déclenche le repli. Si le décodeur est indisponible, la troncature est signalée pour le décodage et la miniature. 62 tests indexeur, 11 essais RAW/décodage, 3 essais de repli simulé et le HEIC ignoré par défaut réussis (`Integration-eb59c638-cdc0-4792-8ee0-7bb23a994648.log`, `Recette-5be60267-ea7a-45b8-bb9d-4e2081c3077e.log`, `Recette-6120bfce-fd25-4edc-9b60-1ca2f57cd25d.log`, `Recette-fb520c95-a967-437c-82e9-f62bfc3ca33e.log`). Raccorder LibRaw puis vérifier rendu, orientation et diagnostic dans WebView2 sur des copies isolées. Intégrité de la source synthétique vérifiée.
  - Revue A0 U11.22 — `91c53ed` intégré en `f38e305` (`crates/indexer/src/decode/raw.rs`, `crates/indexer/tests/raw.rs`). 65 tests indexeur, 11 essais RAW/décodage, 3 essais du repli simulé et la recette HEIC ignorée par défaut réussis. Une déclaration JPEG qui pointe hors fichier déclenche le repli et produit un diagnostic si le décodeur est indisponible. Raccorder les dépendances partagées de LibRaw, puis qualifier rendu, orientation et diagnostic sous WebView2. Journaux dans `target/plan-unique/controles` (`Integration-54d4b251-ae8e-4a5b-ac66-708af5edac00.log`, `Recette-ac1a4cca-6de4-4524-a2ac-01fff1557165.log`, `Recette-945202a9-3f6a-4392-a667-15d6eefe6832.log`, `Recette-58da6b06-d255-4180-a85a-f0ccc0c5839f.log`). Données synthétiques, aucun original utilisé, worktree conservé et réservation libérée.
  - Revue A0 U11.22 — `7dcf5a3` intégré en `653b326`. Un aperçu JPEG RAW incomplet est signalé si le décodeur RAW est indisponible. 60 tests indexeur, 11 tests ciblés RAW/décodage et HEIC ignoré par défaut rejoué avec succès (`Integration-9ae392e8-c590-4880-b3dd-16ec744b5a61.log`, `Recette-21cc7125-6759-4451-8a12-1e5ff266724d.log`, `Recette-521c9320-4ffe-4167-b1dd-c072fc8bd89c.log`). La recette couvre l’aperçu prioritaire, le repli simulé, le format indisponible et le rendu aux deux tailles. Reprendre par le raccordement des dépendances LibRaw, puis qualifier le décodage natif, l’orientation et le signalement sous WebView2 sur copies représentatives. Données synthétiques, worktree conservé et réservation libérée.
  - Preuve — À renseigner.
  - Revue A0 — `3da93dc` intégré en `aab6f97`. L’aperçu est sélectionné selon ses dimensions. Le repli est exercé avec un décodeur simulé et un aperçu trop petit reste utilisable lorsque le décodeur est indisponible. Suite indexeur de 56 succès, recette RAW/décodage de 13 succès et HEIC ignoré par défaut rejoué avec succès (`Integration-e36db905-505d-456b-be8a-1c397b499fd6.log`, `Recette-78ec0d2a-d445-41e6-9279-92d2fba74e69.log`, `Recette-835f58f0-3e59-4ef6-a9fa-f79282f2385c.log`, `Recette-0f05957d-9dc2-460e-9ded-50db8f2084e6.log`). Réserver les dépendances partagées pour raccorder LibRaw, puis qualifier orientation, rendu et signalement sous WebView2 avec des copies représentatives. Intégrité de la source synthétique vérifiée, worktree conservé et réservation libérée.

### IDX-009

- [x] **Mettre en cache les miniatures** · A2 · P1 · L · DONE
  - Prérequis — [IDX-005](#idx-005), [IDX-006](#idx-006), [IDX-007](#idx-007)
  - Références — [REQ-IDX-008](../requirements/01-indexing/thumbnail-generation.md), [REQ-NFR-007](../requirements/11-non-functional/resource-consumption.md) · [ADR-0013](../adr/0013-thumbnail-cache.md)
  - Résultat attendu — Un aperçu est réutilisé hors ligne, invalidé si le contenu change et évincé selon le quota.
  - Découpage — La persistance des JPEG générés est commune à tous les décodeurs. Le raccordement RAW reste à faire dans IDX-008 et reste requis pour INT-001 et QA-002.
  - Preuve — [Cache local](../../src-tauri/README.md#miniatures-persistantes) testé sous Windows. Les tests couvrent les accès simultanés, la reprise après redémarrage, la révision du contenu, la corruption, le quota, l’éviction et le refus d’une cible occupée. La recette WebView2 int014ecc41dab8a3d466d9fa29497ff53d056 contrôle 61 tuiles sur deux passages et garde les deux miniatures valides sous verrou. La sonde de l’arbre 576ee25781ec45fa613d3aef9291150797160551 ne relève aucune tentative de mutation de la source synthétique.

### IDX-010

- [x] **Détecter les doublons exacts** · A2 · P1 · L · DONE
  - Prérequis — [IDX-004](#idx-004), [CAT-005](#cat-005)
  - Références — [REQ-IDX-006](../requirements/01-indexing/duplicate-detection.md) · [ADR-0011](../adr/0011-incremental-indexing.md)
  - Résultat attendu — Deux fichiers de même taille mais de contenus distincts restent séparés après calcul BLAKE3.
  - Preuve — `9f147b3`. Trois tests indexeur, 26 tests catalogue, 25 tests d’accès source et cinq tests de schéma sous Rust 1.90 et Python. Lecture complète sur handle en lecture seule, rejet des lectures interrompues, préservation des fiches et des chemins et vérification des octets, dates et permissions des sources synthétiques. Le parcours de consultation relève d’INT-010.

### IDX-011

- [x] **Indexer les changements** · A2 · P0 · L · DONE
  - Prérequis — [IDX-005](#idx-005), [IDX-010](#idx-010), [CAT-008](#cat-008)
  - Références — [REQ-IDX-004](../requirements/01-indexing/incremental-indexing.md), [REQ-CAT-002](../requirements/02-catalog/photo-lifecycle.md) · [ADR-0011](../adr/0011-incremental-indexing.md)
  - Résultat attendu — Un second parcours inchangé ne relance aucune analyse, les déplacements conservent les références.
  - Preuve — `c32f9ad`. Sur 36 fichiers synthétiques, une interruption à la 35e extraction laisse 32 fiches validées en une transaction. La reprise en traite quatre, le troisième passage zéro. Quatre essais couvrent transactions, déplacements et copies distinctes. Les 16 tests indexeur, 31 tests catalogue et Clippy strict passent.

### IDX-012

- [ ] **Gérer les interruptions réseau** · A2 · P1 · M · TODO
  - Prérequis — [IDX-002](#idx-002), [IDX-011](#idx-011)
  - Références — [REQ-IDX-007](../requirements/01-indexing/network-storage.md), [REQ-CAT-002](../requirements/02-catalog/photo-lifecycle.md), [REQ-API-005](../requirements/12-interfaces/error-handling.md), [REQ-NFR-005](../requirements/11-non-functional/reliability.md) · [ADR-0012](../adr/0012-network-storage.md)
  - Résultat attendu — Une coupure suspend les lectures, conserve les entrées et autorise une reprise bornée.
  - Preuve — À renseigner.

### IDX-013

- [ ] **Ajouter pause et reprise** · A2 · P1 · M · TODO
  - Prérequis — [IDX-011](#idx-011)
  - Références — [REQ-IDX-004](../requirements/01-indexing/incremental-indexing.md), [REQ-API-003](../requirements/12-interfaces/indexing-events.md), [REQ-NFR-005](../requirements/11-non-functional/reliability.md), [REQ-IDX-003](../requirements/01-indexing/filesystem-scanning.md), [REQ-UI-007](../requirements/08-user-interface/indexing-dashboard.md) · [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Le dernier lot validé est conservé après arrêt et un redémarrage ne le rejoue pas.
  - Revue A0 U11.21 — `c34c581` intégré en `8e58d07` (`crates/indexer/src/resume.rs`, `crates/indexer/tests/batches.rs`). Après réouverture, les lots validés sont sautés. Un premier lot publié dans SQLite sans point de reprise est retenté sans doublon. Le suivi commence après persistance du point. 62 tests indexeur, 24 tests de reprise, 8 tests Node et le HEIC ignoré par défaut réussis (`Integration-f7db9d8e-ae5c-41cb-8006-e7d367c0eb4b.log`, `Recette-5e70b5d6-7c67-4bf3-a895-235c4edb9df6.log`, `Integration-a7a95011-9f41-41d6-b178-d5a1d683578d.log`, `Recette-a9c0dab3-df41-4c72-a8b4-4a20e22b28a9.log`). La recette Rust applicative confirme que l’import se poursuit pendant la pause d’un travail facial (`Recette-0f5cebf0-8a47-4584-8fe6-a7479f7d1328.log`). `import_source` utilise la réconciliation sans `ResumePoint`. `pause_job` et `resume_job` pilotent les travaux faciaux. Raccorder un plan ordonné et persistant par import, restaurer ses compteurs et exposer ses instantanés séquencés via `get_job` et les événements. Qualifier ensuite la pause et la reprise explicite après redémarrage sous WebView2. Aucun original utilisé.
  - Revue A0 U11.21 — `3af930c` intégré en `937c52f` (`crates/indexer/src/resume.rs`, `crates/indexer/tests/batches.rs`). 65 tests indexeur, 26 essais de reprise, 8 tests Node et la recette HEIC ignorée par défaut réussis. Après réouverture, la pause synthétique avant le premier lot attend une reprise explicite. Après validation, aucun lot n’est rejoué. La recette Rust `import_allows_tag_and_job_pause_during_extraction` confirme que l’import se poursuit pendant la pause d’un travail facial. `import_source` passe par la réconciliation sans `ResumePoint`. Raccorder un plan ordonné et un état de pause persistants par import, restaurer les compteurs, puis exposer les instantanés séquencés via `get_job` et les événements. Qualifier la pause et la reprise explicite après redémarrage sous WebView2. Journaux dans `target/plan-unique/controles` (`Integration-06791e38-01e5-42b4-bf1e-8fa29e5eb97d.log`, `Recette-aee00cab-ed5b-4d46-8912-4bbfb53e996f.log`, `Integration-569fcebd-e563-4f04-9ae8-defc98f35d94.log`, `Recette-25e4dff2-0daa-4dd6-8de1-ec4c4a68a433.log`, `Recette-477f070f-cfa7-40c1-8b4b-38632f95f8e8.log`). Données synthétiques, aucun original utilisé, worktree conservé et réservation libérée.
  - Revue A0 U11.21 — `59a5460` intégré en `824ce00`. Le point de reprise conserve le total et la taille des lots. Un autre découpage est refusé avant traitement, même avec le même nombre de lots. Le plan initial reprend au premier élément restant. 59 tests indexeur, 8 tests du suivi et 23 tests de reprise réussis. HEIC ignoré par défaut rejoué avec succès (`Integration-f9a2f6dd-85b2-4ed6-9c55-5522b8963ce8.log`, `Integration-a241dea2-a4e6-4098-b4f8-5186f09bdb45.log`, `Recette-d1c63c01-483c-4338-ad98-2c5a205c5a99.log`, `Recette-7e432ab7-cdbc-49be-aeea-e36a6a224496.log`). La recette Rust applicative sur `50804d1` confirme que l’import se termine pendant qu’un travail facial est mis en pause (`Recette-23b63aaa-5539-4336-97e3-7bc15a362ca4.log`). `import_source` passe par la réconciliation sans `ResumePoint`. `pause_job` et `resume_job` délèguent aux travaux faciaux. Reprendre par un plan ordonné persistant par import, l’ouverture stricte du point, les compteurs restaurés et les instantanés séquencés publiés après validation. Qualifier la pause, la fermeture, la reprise explicite et l’absence de rejeu sous WebView2. Données synthétiques, worktree conservé et réservation libérée.
  - Revue A0 — `16a3dc8` intégré en `f942c42`. Après publication sans point de reprise, seuls les deux éléments du lot validé sont comptés au redémarrage. Le lot validé est sauté, le suivant est retenté sans doublon et chaque notification correspond à un point déjà persisté. Suite indexeur de 52 succès, 8 tests de suivi, 20 tests de reprise et HEIC ignoré par défaut rejoué avec succès (`Integration-3b7bb6e3-d59b-41ac-a8cb-6df5573bdb0c.log`, `Integration-7a9d7d3c-db12-4bc6-8297-566fb031b904.log`, `Recette-6068b81a-4ebf-4854-93d7-30f976a3ab5b.log`, `Recette-d89eb678-fea4-48ae-9389-ff944947ea8e.log`). Reprendre le raccordement des commandes et du suivi Tauri à l’import, puis qualifier pause et reprise après redémarrage sous WebView2. Données synthétiques, worktree conservé et réservation libérée.
  - Preuve partielle — Préparation indexeur `ff269a3` intégrée. Suite indexeur `Integration-9a496876-a7f4-4d6d-881e-ff12c4a3d891.log`, suivi Node `Integration-9c058fea-8212-40a2-b367-9b12761e7740.log` et recette synthétique `Recette-09fe8873-21ee-42f5-957d-207f296f1d35.log`. Un point temporaire laissé avant le renommage ne valide aucun lot. Une publication sans point de reprise sera répétée et doit rester idempotente. Reprendre le raccordement Tauri par travail d’import, puis qualifier la pause persistante, la reprise explicite et le rattrapage du suivi après reconnexion.
  - Rejeu U11.21 — `3845942` vérifie le verrou Windows lors du renommage du point de reprise. Après échec et réouverture, le dernier point validé reste lisible et seul le lot en attente est repris. Suite indexeur de 43 succès (HEIC ignoré par défaut), suivi Node de 8 succès et recette synthétique de 11 succès (`Integration-f1fbd07d-1439-416b-850c-35c8a1869f39.log`, `Integration-d7e50fde-623c-499c-872b-b7ab2972026d.log`, `Recette-38c2c300-1585-42da-9be8-073224d35b6b.log`). Reprendre le raccordement des lots d’import à la pause persistante et au suivi Tauri, puis qualifier la reprise après redémarrage sous WebView2.
  - Rejeu U11.21 — `99c30ce` ajoute l’ouverture stricte et vérifie la pause après réouverture ainsi que le verrou de lecture Windows. Suite indexeur de 44 succès (HEIC ignoré par défaut), suivi Node de 8 succès et recette synthétique de 12 succès (`Integration-e5e0c2a9-ade0-4252-8c03-a921e5cf5467.log`, `Integration-2a11e28b-69da-4b2c-accb-7f04df7ca18a.log`, `Recette-8f35a08f-5058-448a-a94f-44358b8ac621.log`). L’import Tauri doit encore appeler le point de reprise strict et publier son état avant la recette native de redémarrage.

  - Rejeu U11.21 — `56989d4` refuse un point de reprise au-delà du nombre de lots et vérifie la réouverture SQLite après une publication sans point persistant. Le lot validé est sauté, le lot interrompu est retenté sans doublon. Suite indexeur de 45 succès (HEIC ignoré par défaut), suivi Node de 8 succès et recette synthétique de 13 succès (`Integration-3a2c9634-6168-40c3-b00b-5e0f0cc7eeb6.log`, `Integration-705a95ed-29de-4030-a21d-a84ef62c9f04.log`, `Recette-889336b2-1421-44b3-ab5e-9a99fa187f32.log`). Reprendre par le raccordement des commandes de pause/reprise et du suivi Tauri à l’import, puis qualifier la reprise après redémarrage sous WebView2. Aucun original utilisé.

  - Rejeu U11.21 — `97343e1` vérifie sur données synthétiques l’annulation de l’écriture SQLite partielle, la réouverture et le saut du lot validé. Suite indexeur de 46 succès (HEIC ignoré par défaut), 8 tests de suivi et 14 tests de reprise réussis. Journaux `Integration-813ccc21-f6a0-4d3f-91f2-6bec8dc46f4c.log`, `Integration-d4caf61f-3faf-48a8-95cf-600645715559.log` et `Recette-28f4dcb2-f7f7-4d5b-94d1-c6cdaae2f89f.log`. Reprendre par le raccordement des travaux d’import Tauri et la recette WebView2 après redémarrage. Aucun original utilisé.

  - Rejeu U11.21 — `a48a4b2` (`7e88d50` préparé) vérifie la pause persistante simulée. Après réouverture, le prochain lot attend la reprise explicite, puis seuls les lots restants sont traités. Suite indexeur de 46 succès, recette de 14 succès et suivi Node de 8 succès (`Integration-b3467e3e-be0f-434a-bbfa-68e0abf4fc99.log`, `Recette-a1b148c3-5241-4c93-b1f8-30da0f724f22.log`, `Integration-daf55d3d-fd1b-4d48-8bfb-3b3b1dce6a8a.log`). Premier passage en parallèle : collision de répertoires de fixture horodatés dans `decode.rs`. Rejeu séquentiel réussi, HEIC matériel ignoré par défaut. Reprendre par le raccordement des commandes et du suivi Tauri à l’import, puis la recette WebView2 après redémarrage. Aucun original utilisé.
  - Revue A0 U11.21 — `1742a3c` intègre `00b380d`. Si l’état de pause est inaccessible, le lot suivant attend. Après réouverture, seuls les lots restants sont traités. Suite indexeur de 47 succès et un test HEIC matériel ignoré, recette synthétique de 15 succès et suivi Node de 8 succès (`Integration-0ea8470f-389e-418a-aa10-da64d4338d4f.log`, `Recette-c234a5f4-465f-41c7-9671-b959cfeaa7e0.log`, `Integration-f2ed1e18-089f-47a5-a690-293e6631ab72.log`). Les commandes de pause et de reprise Tauri ciblent les travaux faciaux. Reprendre par le raccordement des lots d’import et qualifier l’arrêt et la reprise WebView2 après redémarrage. Données synthétiques, worktree conservé et réservation libérée.

### IDX-014

- [ ] **Surveiller les sources** · A2 · P1 · M · TODO
  - Prérequis — [IDX-012](#idx-012), [IDX-013](#idx-013)
  - Références — [REQ-IDX-004](../requirements/01-indexing/incremental-indexing.md), [REQ-IDX-007](../requirements/01-indexing/network-storage.md) · [ADR-0011](../adr/0011-incremental-indexing.md), [ADR-0012](../adr/0012-network-storage.md)
  - Résultat attendu — Les événements locaux sont regroupés et déclenchent un scan incrémental des branches sélectionnées pendant l’exécution. Réconcilier ces branches au démarrage ou après une perte de notifications. Réconcilier périodiquement les sources SMB, avec concurrence limitée, puis reprendre au retour d’une source indisponible.
  - Lot local — Restaurer le périmètre d’indexation après redémarrage, regrouper les notifications rapprochées et sérialiser le scan automatique avec le scan manuel d’une même source. Ajouter les nouveaux fichiers, invalider seulement les dérivés de contenus modifiés et conserver les annotations lors d’un déplacement reconnu. Marquer une fiche absente après inventaire réussi du périmètre concerné. Rejouer après perte d’événements avec des fichiers synthétiques. Ce sous-lot peut avancer avant la validation SMB. La clôture de la fiche exige les deux parcours.
  - Lot réseau — Après IDX-012, planifier une réconciliation périodique des sources SMB. Pendant une coupure, conserver les fiches, leurs annotations et les miniatures disponibles. Au retour, reprendre sur le périmètre choisi et vérifier le rattrapage sans doublon.
  - Preuve — À renseigner.

### IDX-015

- [ ] **Calculer l’empreinte perceptuelle** · A2 · P1 · M · TODO
  - Prérequis — [IDX-006](#idx-006), [CAT-009](#cat-009)
  - Références — [REQ-IDX-009](../requirements/01-indexing/near-duplicate-detection.md) · [ADR-0021](../adr/0021-near-duplicates.md)
  - Résultat attendu — Chaque contenu décodé et orienté reçoit une empreinte compacte stockée dans la base dérivée. Une copie redimensionnée ou recompressée donne une distance faible. Un échec de décodage se distingue d’une empreinte absente.
  - Revue A0 U11.23 — `26406ff` intégré en `b5cc786` (`crates/indexer/src/phash.rs`, `crates/indexer/tests/phash.rs`). La recette vérifie les huit octets de `dhash64-v1` dans l’ordre des lignes, puis relit par contenu et version après reconstruction SQLite, y compris zéro. Une nouvelle demande de reconstruction reconnaît la base existante. Sur main, 69 tests indexeur, 72 tests catalogue, 7 essais dHash et la recette HEIC native réussissent (`Integration-5f1a226d-bd55-4f61-ae68-f3906b76927e.log`, `Recette-6505aaf3-a3ab-45d0-8b02-8ae798d230c8.log`, `Recette-542c1917-b0e4-4686-bd6c-12794b4a73e2.log`). Le calcul distingue l’échec et l’absence, qui donnent chacun une absence de ligne dans SQLite. Reprendre par la publication dans le flux d’indexation et la persistance des états après relance et reconstruction. Le seuil de 10 reste provisoire. Données synthétiques, worktree conservé et réservation de revue libérée.
  - Revue A0 U11.23 — `5fee4d5` intégré en `6dfe899` (`crates/indexer/tests/phash.rs`). La recette retrouve deux versions distinctes par identifiant de contenu après réouverture et reconstruction de SQLite, y compris l’empreinte calculée de valeur zéro. Le calcul distingue l’échec du décodage d’un calcul différé. Pour chacun de ces deux états, SQLite ne contient actuellement aucune ligne. Sur `main`, 66 tests indexeur, 72 tests catalogue, 6 essais dHash et 1 essai HEIC natif ignoré par défaut réussissent (`Integration-9f72be2d-b76b-41be-a0b7-200b47cb8c12.log`, `Integration-35eb3b7b-dad8-4769-b94b-556a192e05ef.log`, `Recette-feafeabe-71d7-4397-8bc7-e469cb075123.log`, `Recette-192e153d-dc56-4fdf-a04d-c7ed4a6f7157.log`). Reprendre la publication par l’indexation et la persistance des états après relance et reconstruction. Le seuil de 10 reste provisoire jusqu’à mesure sur corpus autorisé. Données synthétiques, intégrité des fichiers de recette vérifiée, worktree conservé et réservation libérée.
  - Revue A0 U11.23 — `fc94348` intégré en `8b534d7` (`crates/indexer/tests/phash.rs`). Après réouverture et reconstruction de la même base dérivée, les empreintes calculées sont relues par contenu/version, y compris zéro. Le calcul distingue l’échec du décodage du calcul différé. Ces deux cas donnent chacun une absence de ligne dans le schéma actuel. Sur `main`, 65 tests indexeur, 72 tests catalogue, 6 essais dHash et la recette HEIC native réussissent (`Integration-a8a6877d-243c-4a79-9c72-e88c03dd80ce.log`, `Recette-1ef47ed4-c34c-477e-8989-895726afd6c2.log`, `Recette-a6fed020-dc1f-4a35-a30c-15fa42708f00.log`). Reprendre la publication par l’indexation et la persistance des états après relance et reconstruction. Le seuil de 10 reste provisoire jusqu’à mesure sur corpus autorisé. Données synthétiques, worktree conservé et réservation de revue libérée.
  - Revue A0 U11.23 — `93f0797` intégré en `915c769` (`crates/indexer/src/phash.rs`, `crates/indexer/tests/phash.rs`). Les copies redimensionnées, recompressées et orientées passent par le décodeur. Une empreinte nulle calculée reste distincte d’une absence ou d’un échec. La recette publie les huit octets de l’empreinte calculée dans la base dérivée et les relit par contenu/version. 63 tests indexeur, 72 tests catalogue, 6 essais dHash et le HEIC ignoré par défaut réussis (`Integration-17f3c852-a9f8-4bd6-9b0a-72bce0f287a7.log`, `Recette-9a8a82f1-6db4-4d90-9a90-503aa44379d0.log`, `Recette-76e974b0-877f-47c3-b536-988e0cd743c1.log`). Raccorder la publication au flux d’indexation, puis vérifier la persistance des états après relance et reconstruction. Seuil de 10 provisoire jusqu’à mesure sur corpus autorisé. Aucun original utilisé.
  - Revue A0 U11.23 — `e27c500` intégré en `cb9e23b` (`crates/indexer/src/phash.rs`, `crates/indexer/tests/phash.rs`). 65 tests indexeur, 72 tests catalogue, 6 essais dHash et la recette HEIC ignorée par défaut réussis. Un JPEG redimensionné, recompressé et orienté reste proche de la référence. Deux profils SQLite reconstruits relisent les empreintes calculées, dont zéro, par clé contenu/version. Raccorder la publication à l’indexation et qualifier la persistance des états échec et absence après relance et reconstruction. Le seuil de 10 reste provisoire sur corpus autorisé. Journaux dans `target/plan-unique/controles` (`Integration-2d349c62-b929-4153-ae6a-5088f75e821d.log`, `Integration-dd914ae7-3fa0-4954-9d2a-f209dad3e292.log`, `Recette-10aadc97-7c12-4668-bd9d-8b1eb2411042.log`, `Recette-36faf382-0278-4cf3-910e-dc75a55dd2c0.log`). Données synthétiques, aucun original utilisé, worktree conservé et réservation libérée.
  - Revue A0 U11.23 — `f543297` intégré en `50804d1`. Le dHash sur pixels orientés couvre recompression et redimensionnement et distingue un JPEG tronqué d’un calcul absent. 61 tests indexeur, 72 tests catalogue et 5 tests perceptuels réussis. HEIC ignoré par défaut rejoué avec succès (`Integration-24bf8bba-8d4f-478f-93a7-c68782d512e2.log`, `Integration-5c825d69-e5c6-48fb-9fa3-baba39bd4818.log`, `Recette-b0962509-5005-471a-b17d-b5888059ac02.log`, `Recette-68a975a8-6ad3-4460-b915-3205e27cea25.log`). Le test catalogue publie et relit une empreinte témoin dans le profil. Le schéma porte la clé contenu/version. Reprendre par le raccordement du calcul au stockage et la persistance de la distinction entre échec et absence après relance et reconstruction. Le seuil reste provisoire jusqu’à mesure sur corpus autorisé. Données synthétiques, worktree conservé et réservation libérée.
  - Preuve — À renseigner.

### IDX-016

- [ ] **Regrouper les quasi-doublons** · A2 · P1 · L · TODO
  - Prérequis — [IDX-015](#idx-015), [IDX-010](#idx-010)
  - Références — [REQ-IDX-009](../requirements/01-indexing/near-duplicate-detection.md) · [ADR-0021](../adr/0021-near-duplicates.md), [ADR-0030](../adr/0030-hybrid-photo-search.md), [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Les candidats par distance de Hamming sont confirmés par la similarité des vecteurs d’image. Les groupes distincts des doublons exacts portent score, raison et photo conseillée. « Pas des doublons » et la photo de référence choisis par l’utilisateur survivent au recalcul. Rappel et fausses fusions mesurés sur le corpus.
  - Preuve — À renseigner.

<a id="lot-ai"></a>

## Infrastructure IA

A3 · `worker/core/` · [Tableau de bord](#tableau-de-bord)

### AI-001

- [x] **Préparer l’environnement d’inférence** · A3 · P1 · M · DONE
  - Prérequis — [ARCH-003](#arch-003)
  - Références — [REQ-AI-001](../requirements/09-ai-engine/inference-pipeline.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md)
  - Résultat attendu — Les bibliothèques nécessaires se chargent dans l’environnement verrouillé.
  - Preuve — Sous Windows avec CPython 3.12.9, les imports Torch 2.9.1 et NumPy 2.5.5 et un calcul synthétique passent sans réseau dans le groupe CPU. Le verrou sélectionne Torch CUDA 12.8 sous Windows x64. La vérification matérielle relève de AI-002. [Environnements verrouillés](../../worker/README.md#environnements-dinférence)

### AI-002

- [x] **Détecter CUDA et la RTX 3090** · A3 · P1 · L · DONE
  - Prérequis — [AI-001](#ai-001)
  - Références — [REQ-AI-002](../requirements/09-ai-engine/gpu-management.md), [REQ-ADM-004](../requirements/10-administration/diagnostics.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md)
  - Résultat attendu — Le diagnostic indique périphérique et mémoire disponibles ou permet de poursuivre la consultation sans GPU.
  - Preuve — Sous Windows, le diagnostic local détecte la RTX 3090 avec CUDA 12.8 et mesure la mémoire disponible. Des calculs synthétiques passent en float32, float16 et bfloat16. Les tests couvrent aussi l’absence de CUDA et le démarrage minimal. [Diagnostic](../../worker/README.md#diagnostic-cuda)

### AI-003

- [x] **Créer le processus d’inférence** · A3 · P1 · M · DONE
  - Prérequis — [AI-001](#ai-001), [ARCH-007](#arch-007)
  - Références — [REQ-AI-001](../requirements/09-ai-engine/inference-pipeline.md), [REQ-API-002](../requirements/12-interfaces/rust-python-contract.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md)
  - Résultat attendu — Le processus démarre, annonce ses capacités et s’arrête proprement sur demande.
  - Preuve — Le [worker V1](../../worker/README.md#protocole-rustpython) valide les demandes, corrèle les éléments, isole les erreurs et respecte la limite de trame de 64 Kio. Les essais utilisent un backend synthétique. Le raccordement au moteur et les modèles sont suivis par AI-004 à AI-006.

### AI-004

- [x] **Relier le processus à Rust** · A3 · P0 · L · DONE
  - Prérequis — [AI-003](#ai-003), [ARCH-009](#arch-009), [SEC-006](#sec-006)
  - Références — [REQ-API-002](../requirements/12-interfaces/rust-python-contract.md) · [ADR-0004](../adr/0004-interprocess-communication.md)
  - Résultat attendu — Réponses concurrentes, annulation et rupture du flux sont attribuées au bon travail.
  - Preuve — `cb25fcb` intègre `eee90eb`. Qualification native LPAC sur CPython 3.12.9, deux requêtes simultanées, refus Windows sur la source synthétique et comparaison des noms, empreintes, dates et ACL. Les essais du transport couvrent négociation V1, taille de 64 Kio, ordre inversé, annulation logique, délai et rupture. Le backend qualifié est synthétique.

### AI-005

- [x] **Télécharger les modèles versionnés** · A3 · P1 · M · DONE
  - Prérequis — [ARCH-010](#arch-010), [SEC-005](#sec-005)
  - Références — [REQ-AI-003](../requirements/09-ai-engine/model-management.md), [REQ-AI-004](../requirements/09-ai-engine/model-upgrades.md), [REQ-UI-008](../requirements/08-user-interface/settings.md) · [ADR-0016](../adr/0016-model-versioning.md)
  - Résultat attendu — Un modèle déjà disponible est réutilisé hors ligne et un téléchargement partiel reste inactif.
  - Preuve — Le [stockage des modèles](../../crates/models/src/lib.rs) contrôle les hôtes HTTPS et valide taille et SHA-256 avant publication. Les tests synthétiques vérifient la réutilisation hors ligne, l’inactivation des sessions partielles et la conservation des versions précédentes. Le registre de poids et licences relève d’AI-006.

### AI-006

- [x] **Contrôler licences et intégrité des modèles** · A3 · P1 · M · DONE
  - Prérequis — [AI-005](#ai-005)
  - Références — [REQ-AI-003](../requirements/09-ai-engine/model-management.md) · [ADR-0016](../adr/0016-model-versioning.md), [ADR-0019](../adr/0019-windows-distribution.md)
  - Résultat attendu — Le manifeste associe source, licence, version et empreinte. Un poids altéré est refusé.
  - Preuve — `5cf953d`. Cinq tests Rust, format et Clippy strict validés. Rejet hors ligne d’un poids synthétique altéré à taille constante. Licences des modèles vérifiées à la révision épinglée. [Références des modèles](passation.md#reprise-du-registre-de-modèles)

### AI-007

- [x] **Réguler la mémoire vidéo** · A3 · P1 · M · DONE
  - Prérequis — [AI-002](#ai-002), [AI-003](#ai-003)
  - Références — [REQ-AI-002](../requirements/09-ai-engine/gpu-management.md), [REQ-NFR-007](../requirements/11-non-functional/resource-consumption.md), [REQ-UI-008](../requirements/08-user-interface/settings.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md)
  - Résultat attendu — Le budget configurable entraîne le déchargement des modèles inactifs avant saturation.
  - Preuve — Le [pool VRAM](../../worker/core/vram.py) tient compte du budget et de la réserve physique, décharge les modèles inactifs et protège les réservations en cours. Les neuf tests synthétiques du module et l’ensemble des 21 tests du worker passent sous Windows.

### AI-008

- [x] **Regrouper les inférences par lots** · A3 · P0 · L · DONE
  - Prérequis — [AI-004](#ai-004), [AI-007](#ai-007), [AI-006](#ai-006)
  - Références — [REQ-AI-001](../requirements/09-ai-engine/inference-pipeline.md), [REQ-AI-002](../requirements/09-ai-engine/gpu-management.md), [REQ-NFR-007](../requirements/11-non-functional/resource-consumption.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md), [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Les sorties gardent leur association aux photos même dans un dernier lot incomplet.
  - Preuve — `446cdd6`, 19 tests Rust et 29 tests Python, plus la recette LPAC sur cinq révisions synthétiques en lots 2, 2 et 1. Les réponses inversées, une entrée illisible et un vecteur de dimension incorrecte conservent les associations et les autres sorties. Admission GPU vérifiée sur périphérique simulé.

### AI-009

- [x] **Prioriser les requêtes interactives** · A3 · P0 · M · DONE
  - Prérequis — [AI-008](#ai-008)
  - Références — [REQ-AI-001](../requirements/09-ai-engine/inference-pipeline.md), [REQ-NFR-001](../requirements/11-non-functional/performance.md) · [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Une recherche est servie entre deux lots et l’indexation reprend ensuite.
  - Preuve — `af2c0a3`. Sous LPAC, le compteur du backend CPython vérifie l’ordre lot actif, recherche interactive, puis lot de fond déjà en attente. Quatre essais d’ordonnancement vérifient également plusieurs producteurs, les délais et l’arrêt. Les 23 tests Rust, le formatage et Clippy strict passent.

### AI-010

- [x] **Reprendre après une erreur GPU** · A3 · P0 · M · DONE
  - Prérequis — [AI-008](#ai-008), [CAT-008](#cat-008)
  - Références — [REQ-AI-002](../requirements/09-ai-engine/gpu-management.md), [REQ-NFR-005](../requirements/11-non-functional/reliability.md), [REQ-API-005](../requirements/12-interfaces/error-handling.md) · [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Une saturation réduit le lot, puis suspend le travail après échecs bornés sans boucle.
  - Preuve — `a3e8ad5` et `4a86ffe`. Saturations simulées en lots 4, 2 et 1, suspension puis reprise explicite, conservation des succès et nouvelle présentation du checkpoint sans réinférence après échec d’enregistrement. La reprise utilise le même ordonnanceur que la recherche. Les suites Rust et Python ainsi que Clippy strict passent sur la base intégrée. L’acquittement transactionnel de bout en bout relève du consommateur SQLite.

### AI-011

- [x] **Planifier les calculs lourds selon les horaires et la charge du poste** · A3 · P0 · L · DONE
  - Prérequis — [AI-009](#ai-009), [AI-010](#ai-010), [CAT-008](#cat-008), [UI-003](#ui-003)
  - Références — [REQ-NFR-007](../requirements/11-non-functional/resource-consumption.md), [REQ-UI-008](../requirements/08-user-interface/settings.md) · [ADR-0034](../adr/0034-background-scheduling.md)
  - Résultat attendu — Politique commune aux tâches lourdes CPU et GPU. Interrupteur persistant, modes faible utilisation, horaires ou cumul, suspension après le lot et reprise automatique. Afficher le motif et la prochaine condition de reprise. Garder les actions légères disponibles.
  - Recette — Suivre la [recette de planification](plan-visages.md#planification-des-calculs-lourds) sur une tâche faciale et une autre tâche intensive. Vérifier dérogation ponctuelle, maintien des pauses et restauration des réglages.
  - Validation A0 du 20 décembre — Prérequis AI-009, AI-010, CAT-008 et UI-003 au statut DONE. Sur main, `092e78e` corrige le périmètre de la recette U03-AW pour compter uniquement les détections YuNet. Le lot engagé termine à la fermeture du créneau, le lot suivant attend à zéro tentative puis reprend. Suite Tauri/catalogue : 168 succès et 56 ignorés par défaut. Les trois recettes ignorées de fermeture et suspension YuNet et de suspension CUDA passent séparément. Journaux sous `target/plan-unique/controles` : `Integration-565e5288-2e31-4d12-9240-cfc5d1a93799.log` et recettes `Recette-fa445714-140e-44bf-920e-730d71d66fec.log`, `Recette-316e6602-9397-433a-9c41-18f2a85080cc.log`, `Recette-c2cfcfe5-643a-428d-955d-1bbc02e07498.log`. Sur YuNet CPU, attente planifiée 265 ms, premier lot 499 ms, suspension observée 765 ms et recherche catalogue en 3 ms pendant l’attente et 4 ms pendant le calcul.
  - Preuves d’intégration — Les recettes U06-H/J prouvent la dérogation individuelle avec témoins et pause conservée, U06-L l’interrupteur et la restauration des réglages, U06-M/N le réveil et l’heure répétée sans republication. Rejeu natif U06-M et U06-N sur `b27136a` (`Recette-2e472e73-d6df-4aea-86d2-e2b0a7955524.log`, `Recette-707c4ca3-1a8d-4f94-90c3-795784d3d3ce.log`), réglages WebView2 sur deux démarrages (`Recette-c337ac2a-d01b-40bf-a652-ff51a407303a.log`), build Vite et huit tests du suivi réussis. U06-V valide la nomination hors créneau et la publication différée de la proposition. U06-W à Z valident le regroupement, RT-DETR DirectML, SigLIP CPU et l’affichage du prochain créneau. [Revue des scénarios](plan-visages.md#revue-a0-du-19-décembre--u06-k) · [Détail U06](plan-action-unique.md)
  - Limites et reprise — Le rejeu facial WebView2 s’est arrêté à l’ajout de la racine isolée (`Recette-94a87195-f0a4-457c-baa8-a2638b44c4c7.log`). Le rejeu CUDA WebView2 confirme la dérogation, le témoin et la pause, puis expire sur le motif d’inactivité avant la mesure de charge (`Recette-2a6a8981-21dd-4ab6-ad91-af65ea8380f6.log`). Pour ces scénarios d’interface, la revue s’appuie aussi sur les preuves intégrées U06-B/J/L. Les tests simulent la veille et le recul horaire. Les manifestes des copies dédiées concordent dans les parcours exécutés jusqu’au contrôle. Aucun original utilisé, réservation libérée. U06.3 garde sa recette après validation de FAC-006 et FAC-011.
  - Revue A0 du 19 décembre — Les trois modes sont validés. La [revue U06-K par scénario](plan-visages.md#revue-a0-du-19-décembre--u06-k) précise les preuves YuNet et CUDA, les limites de couverture. U06-L valide l’interrupteur général avec une pause manuelle et un ancien profil combiné sur deux lancements Windows.
  - Preuve partielle — [AI-011-A](todo-priorites.md#reprise-après-ai-011-a) vérifie sur CPU les plages hebdomadaires, les créneaux nocturnes et la prochaine ouverture selon une heure locale fournie.
  - Preuve partielle — [AI-011-B](todo-priorites.md#reprise-après-ai-011-b) vérifie sur CPU les décisions avec charge et inactivité simulées, l’admission selon la charge seule ou cumulée aux horaires et le repli CPU sans mesure GPU. Les réglages, le raccordement aux lots et les recettes applicatives restent ouverts.
  - Preuve partielle — [AI-011-C](todo-priorites.md#reprise-après-ai-011-c) transmet l’inactivité de la session Windows et la charge CPU mesurée au repos à la politique. Les mesures GPU et l’application de la politique aux lots restent ouvertes.
  - Preuve partielle — [AI-011-D](todo-priorites.md#reprise-après-ai-011-d) raccorde le collecteur Windows à l’admission des lots de fond et à leur reprise dans l’ordonnanceur. La recette synthétique CPU vérifie les créneaux, la pause manuelle et la reprise d’une publication sans nouvelle inférence.
  - Preuve partielle — [AI-011-E](todo-priorites.md#reprise-après-ai-011-e) diffère le démarrage du worker jusqu’à la première admission et fournit le délai de réévaluation selon le motif d’attente. La recette Windows CPU synthétique vérifie un seul démarrage pour deux lots. La file persistante et le réveil du répartiteur restent à raccorder.
  - Preuve partielle — [AI-011-F](todo-priorites.md#reprise-après-ai-011-f) arme le réveil sur événement ou échéance et relit l’heure locale à chaque tentative. La recette Windows CPU synthétique reprend au créneau suivant. La file persistante et les événements de la photothèque restent à raccorder.
  - Preuve partielle — [AI-011-G](todo-priorites.md#reprise-après-ai-011-g) raccorde le répartiteur à CAT-008 pour une opération. Après réouverture du profil, la recette SQLite avec politique CPU retrouve l’avancement validé, conserve les pauses et refuse les publications périmées. Le démarrage et les producteurs applicatifs restent à raccorder.
  - Preuve partielle — [AI-011-H](todo-priorites.md#reprise-après-ai-011-h) inscrit la détection YuNet CPU en file pour la révision du fichier principal. SQLite conserve une demande unique et sa pause après réouverture. Le répartiteur sélectionne un travail distinct pour une nouvelle révision. L’admission du worker et le déclenchement dans la galerie restent ouverts.

<a id="lot-ui"></a>

## Interface

A8 · `src/` · [Tableau de bord](#tableau-de-bord)

### UI-001

- [x] **Créer les composants graphiques** · A8 · P1 · M · DONE
  - Prérequis — [ARCH-002](#arch-002)
  - Références — [REQ-UI-001](../requirements/08-user-interface/application-layout.md), [REQ-NFR-006](../requirements/11-non-functional/accessibility.md) · [ADR-0002](../adr/0002-rust-tauri-react.md)
  - Résultat attendu — Les contrôles communs ont des états de focus, erreur et indisponibilité visibles.
  - Preuve — Les [contrôles partagés](../../src/components/) sont utilisés par l’écran de démarrage. Le build TypeScript et un essai Chromium à 320 pixels vérifient le focus visible au clavier, le message d’erreur, l’état indisponible pendant le contrôle et le retour à l’état prêt.

### UI-002

- [x] **Appliquer le thème sombre** · A8 · P1 · M · DONE
  - Prérequis — [UI-001](#ui-001)
  - Références — [REQ-UI-001](../requirements/08-user-interface/application-layout.md), [REQ-NFR-006](../requirements/11-non-functional/accessibility.md) · [ADR-0002](../adr/0002-rust-tauri-react.md)
  - Résultat attendu — Le contraste et les états de sélection restent lisibles au clavier et à fort grossissement.
  - Preuve — [Le thème sombre](../../src/index.css) centralise la palette. Un essai Chromium vérifie la navigation clavier, les couleurs forcées, les états d’erreur et une mise à l’échelle de 200 % émulée. Le texte et les contours testés restent lisibles. La mise à l’échelle Windows native sera vérifiée avec INT-011.

### UI-003

- [x] **Construire la navigation** · A8 · P1 · M · DONE
  - Prérequis — [UI-002](#ui-002), [ARCH-011](#arch-011)
  - Références — [REQ-UI-001](../requirements/08-user-interface/application-layout.md) · [ADR-0002](../adr/0002-rust-tauri-react.md)
  - Résultat attendu — Chaque rubrique est accessible au clavier et le retour conserve le contexte.
  - Preuve — Les onze rubriques sont accessibles au clavier, avec recherche commune et panneau de détails repliable. Chromium vérifie la restitution de la recherche, du filtre, de la sélection visible et du défilement au retour sur données synthétiques. Le catalogue réel sera relié dans INT-002.

### UI-004

- [x] **Virtualiser la galerie** · A8 · P1 · L · DONE
  - Prérequis — [UI-003](#ui-003)
  - Références — [REQ-UI-002](../requirements/08-user-interface/photo-gallery.md), [REQ-IDX-008](../requirements/01-indexing/thumbnail-generation.md) · [ADR-0002](../adr/0002-rust-tauri-react.md), [ADR-0013](../adr/0013-thumbnail-cache.md)
  - Résultat attendu — Le nombre de cellules montées dépend de la fenêtre et les images absentes utilisent un état de remplacement.
  - Preuve — La [grille virtualisée](../../src/components/VirtualPhotoGrid.tsx) monte uniquement les cellules de la fenêtre et de sa marge. Sur 500 000 entrées synthétiques dans Chromium, 30 cellules étaient montées au début et 24 à la fin à 1280 pixels. Les essais couvrent le clavier, la sélection et les miniatures absentes. Le canal local de miniatures relève d’INT-002.

### UI-005

- [x] **Développer la visionneuse** · A8 · P1 · M · DONE
  - Prérequis — [UI-004](#ui-004)
  - Références — [REQ-UI-003](../requirements/08-user-interface/photo-viewer.md) · [ADR-0002](../adr/0002-rust-tauri-react.md)
  - Résultat attendu — Zoom, plein écran et navigation fonctionnent avec repli sur la miniature hors ligne.
  - Preuve — La [visionneuse](../../src/components/PhotoViewer.tsx) s’ouvre depuis la grille et suit l’ordre filtré. Chromium vérifie zoom, déplacement, plein écran, miniature hors ligne et retour du focus vers la photo courante même hors de la fenêtre initiale. Le branchement des aperçus locaux relève d’INT-002.

### UI-006

- [x] **Présenter les métadonnées** · A8 · P1 · M · DONE
  - Prérequis — [UI-005](#ui-005)
  - Références — [REQ-IDX-005](../requirements/01-indexing/metadata-extraction.md), [REQ-UI-003](../requirements/08-user-interface/photo-viewer.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Le panneau distingue valeurs extraites, suggérées, corrigées et absentes.
  - Preuve — Commit `ac52f9f`. Build TypeScript/Vite et 10 tests Node réussis. À 320 pixels dans Chromium, deux fiches synthétiques vérifient les provenances, la date de fichier en secours, les valeurs absentes, le défilement, le changement de photo et la fermeture par Échap. Le catalogue et l’extraction réelle restent à raccorder.

### UI-007

- [x] **Créer la recherche unifiée** · A8 · P1 · M · DONE
  - Prérequis — [UI-003](#ui-003)
  - Références — [REQ-UI-004](../requirements/08-user-interface/search-interface.md) · [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Une phrase française lance une requête et une réponse tardive ne remplace jamais la plus récente.
  - Preuve — `099ffcb`. Build TypeScript/Vite, 18 tests Node et recette Chromium avec IPC synthétique. La seconde recherche reste affichée après la réponse tardive de la première. Vérifications de l’état d’attente, de la réinitialisation et de la pagination. Le moteur de production est raccordé dans INT-004.

### UI-008

- [x] **Rendre les filtres modifiables** · A8 · P1 · M · DONE
  - Prérequis — [UI-007](#ui-007)
  - Références — [REQ-UI-004](../requirements/08-user-interface/search-interface.md), [REQ-SRC-004](../requirements/03-search/combined-filters.md) · [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Chaque filtre détecté peut être corrigé ou retiré sans perdre les autres.
  - Preuve — `8d74215`. Build TypeScript/Vite, 22 tests Node et recette Chromium avec IPC synthétique. Le retrait des dates conserve le lieu et la suggestion de personne, dont la confirmation préserve les autres filtres. La requête éditée repart sans curseur et les restrictions restent visibles sans résultat. Les libellés des identités déjà résolues doivent être fournis lors du raccordement au moteur dans INT-004.

### UI-009

- [x] **Afficher le suivi de l’indexation** · A8 · P1 · M · DONE
  - Prérequis — [UI-003](#ui-003)
  - Références — [REQ-UI-007](../requirements/08-user-interface/indexing-dashboard.md), [REQ-API-003](../requirements/12-interfaces/indexing-events.md) · [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Progression, erreurs, pause et reprise sont lisibles par source.
  - Preuve — `6fe6cc3`. Build TypeScript/Vite, 21 tests Node, huit tests Rust et recette Chromium avec événements et IPC synthétiques. Le suivi affiche la découverte sans total, distingue l’attente réseau et vérifie pause, reprise, reconnexion et séquences tardives. Tauri autorise uniquement l’abonnement et le désabonnement aux événements dans la fenêtre principale. Les commandes et événements de production relèvent d’INT-003.

### UI-010

- [ ] **Créer les paramètres et le volet Sources et formats** · A8 · P0 · M · BLOCKED
  - Prérequis — [UI-003](#ui-003)
  - Références — [REQ-UI-008](../requirements/08-user-interface/settings.md), [REQ-IDX-001](../requirements/01-indexing/source-management.md), [REQ-IDX-002](../requirements/01-indexing/supported-formats.md) · [ADR-0002](../adr/0002-rust-tauri-react.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — L’utilisateur ajoute ou retire des dossiers, choisit les formats photo à indexer parmi ceux pris en charge et retrouve ses choix après redémarrage. Le cache et le GPU restent configurables. Les sources sont en lecture seule.
  - Premier parcours — Sélecteur de dossier, liste des sources et cases à cocher pour JPEG, PNG, WebP, TIFF, HEIC et RAW. Signaler les formats dont le décodage est indisponible sur le poste. Utiliser des exemples synthétiques pour la recette du volet.
  - Preuve partielle — Commit `d652918` sur `task/ui-010`. Le sélecteur Windows alimente une liste de dossiers de session. Rust vérifie leur identité locale, leur séparation avec le profil applicatif et élimine les inscriptions en double. Les formats restent sélectionnés pendant la navigation. Les tests Rust sur le corpus synthétique, TypeScript, Node et le parcours Chromium avec IPC simulé passent.
  - Reprise locale — `7512656` sur `task/ui-010` publie des révisions de réglages sans écrasement. Le build frontend, neuf tests Tauri et 25 tests d’accès source ont été rejoués. Le test isolé vérifie la persistance du dossier, des formats, du quota et du périphérique ainsi que le refus d’un lien physique.
  - Recette native — Sous Windows, le build `7512656` avec un identifiant Tauri de recette et un profil WebView2 dédié a ouvert le sélecteur natif. Un dossier de test vide et la désactivation du format RAW sont réapparus après fermeture puis relance du même profil.
  - Reste à valider — Le registre de sources du catalogue, le signalement des décodeurs indisponibles et la prise en compte du quota et du périphérique par leurs moteurs. L’application du périmètre à l’import relève d’INT-001.

<a id="lot-src"></a>

## Recherche

A4 · `crates/search/ et worker/semantic/` · [Tableau de bord](#tableau-de-bord)

### SRC-001

- [x] **Évaluer puis intégrer SigLIP 2** · A4 · P0 · L · DONE
  - Prérequis — [AI-008](#ai-008), [QA-001](#qa-001)
  - Références — [REQ-SRC-002](../requirements/03-search/semantic-search.md) · [ADR-0007](../adr/0007-semantic-search.md)
  - Résultat attendu — Le rapport compare des requêtes françaises à des images témoins et consigne la décision sur le modèle.
  - Preuve partielle — [Résultats SigLIP 2 et BM25](../../worker/semantic/evaluation.md), `12c0e80`. Sur vingt formulations françaises et trente vues corrélées, SigLIP 2 retrouve une vue pertinente au premier rang pour les vingt, contre dix pour BM25. L’adoption de production attend la qualification Windows LPAC.
  - Qualification complémentaire — `a6733dc`, concordance du premier rang sur trois requêtes en CPU NumPy sous Windows LPAC. Le commit `9e3ae5b` reproduit les vingt classements de référence avec les encodeurs ONNX sous LPAC. Examiner ces résultats et les limites du corpus pour décider de l’adoption locale avant SRC-002.
  - Critère de sortie — Adopter pour l’usage local si au moins 18 requêtes sur 20 placent une vue pertinente au rang 1, si les encodeurs ONNX reproduisent les classements sous LPAC et si la mémoire est mesurée avec la galerie ouverte. Ces trois points sont acquis (`12c0e80`, `9e3ae5b`, `d4031a6`). Décision A0 du 17 décembre 2026 : SigLIP 2 adopté pour l’usage local (20 requêtes sur 20 au rang 1 contre 10 pour BM25). Sinon, passer en BLOCKED en nommant le critère manquant.

### SRC-002

- [x] **Encoder les images** · A4 · P0 · M · DONE
  - Prérequis — [SRC-001](#src-001), [CAT-007](#cat-007)
  - Références — [REQ-SRC-002](../requirements/03-search/semantic-search.md) · [ADR-0007](../adr/0007-semantic-search.md), [ADR-0016](../adr/0016-model-versioning.md)
  - Résultat attendu — Une image inchangée conserve son vecteur normalisé avec l’identifiant du modèle.
  - Preuve — [Recette SRC-002](todo-priorites.md#reprise-après-src-002). Tauri transmet l’aperçu au worker SigLIP 2 CPU et publie le vecteur de 768 valeurs via CAT-007. La recette Windows confirme le rejeu sans doublon, le refus d’une publication périmée, le calcul sur le contenu suivant et la conservation du vecteur après réouverture.

### SRC-003

- [ ] **Encoder les phrases françaises** · A4 · P1 · M · TODO
  - Prérequis — [SRC-001](#src-001)
  - Références — [REQ-SRC-002](../requirements/03-search/semantic-search.md) · [ADR-0007](../adr/0007-semantic-search.md)
  - Résultat attendu — Le texte et les images partagent la même version et la même dimension.
  - Preuve worker — U07.1 `45c982b`. Une phrase française produit 768 composantes FP32 normalisées compatibles avec l’encodeur image de la même génération. Écart absolu maximal de 5,96 × 10⁻⁸ avec PyTorch. Le worker accepte 64 jetons, jeton final compris, puis renvoie `INVALID_REQUEST` à 65. Suite protocole et recette de référence réussies. Reprise avec le parcours de recherche U07.3.

### SRC-004

- [ ] **Construire la matrice de recherche exacte sur CPU** · A4 · P1 · L · TODO
  - Prérequis — [SRC-002](#src-002)
  - Références — [REQ-SRC-002](../requirements/03-search/semantic-search.md), [REQ-NFR-002](../requirements/11-non-functional/scalability.md), [REQ-AI-004](../requirements/09-ai-engine/model-upgrades.md) · [ADR-0030](../adr/0030-hybrid-photo-search.md)
  - Résultat attendu — Reconstituer la matrice FP32 par génération compatible, vérifier les résultats exacts après mise à jour et mesurer le coût à 60 000 et 500 000 entrées. Évaluer USearch seulement si le balayage exact dépasse les objectifs de ressources ou de latence.
  - Preuve moteur — U07.2 `8f9e4ae`. La matrice exacte FP32 couvre les égalités, les remplacements, les retraits, la reconstruction et l’exclusion des générations incompatibles. P95 CPU à chaud de 54 ms pour 60 000 lignes et de 404 ms pour 500 000 lignes synthétiques. Reprise avec la publication des révisions depuis le catalogue et la mesure en situation dans U07.3.

### SRC-005

- [ ] **Rechercher par sens** · A4 · P1 · M · TODO
  - Prérequis — [SRC-003](#src-003), [SRC-004](#src-004)
  - Références — [REQ-SRC-002](../requirements/03-search/semantic-search.md) · [ADR-0030](../adr/0030-hybrid-photo-search.md), [ADR-0007](../adr/0007-semantic-search.md)
  - Résultat attendu — Le classement par proximité retrouve un concept absent des annotations.
  - Preuve — À renseigner.

### SRC-006

- [x] **Rechercher dans les textes** · A4 · P1 · M · DONE
  - Prérequis — [CAT-006](#cat-006)
  - Références — [REQ-SRC-003](../requirements/03-search/full-text-search.md) · [ADR-0005](../adr/0005-sqlite-catalog.md)
  - Résultat attendu — Les noms, titres et annotations accentués sont retrouvés par une saisie française sans accent.
  - Preuve — `8b163f0`. 28 tests Rust, cinq tests de schéma, format et Clippy strict validés. FTS5 retrouve sans accents les noms de fichiers, albums, personnes, lieux et métadonnées. Les corrections remplacent les termes obsolètes dans la transaction et la requête vide retourne une première page. Le raccordement au moteur et aux filtres combinés relève d’INT-004.

### SRC-007

- [x] **Interpréter les dates et périodes** · A4 · P1 · M · DONE
  - Prérequis — [ARCH-011](#arch-011)
  - Références — [REQ-SRC-001](../requirements/03-search/natural-language-search.md), [REQ-UI-006](../requirements/08-user-interface/timeline.md) · [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Une année, un intervalle et « été 2022 » produisent des filtres éditables avec bornes explicites.
  - Preuve — Le [parseur français](../../crates/search/src/dates.rs) convertit dates, périodes et saisons en bornes inclusives et exclusives. Les cinq groupes de tests couvrent notamment été 2022, les années bissextiles et les expressions ambiguës conservées dans le texte.

### SRC-008

- [x] **Reconnaître les personnes citées** · A4 · P1 · M · DONE
  - Prérequis — [ARCH-011](#arch-011), [CAT-004](#cat-004)
  - Références — [REQ-SRC-001](../requirements/03-search/natural-language-search.md), [REQ-FAC-004](../requirements/04-face-recognition/person-management.md) · [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Deux noms distincts sont conservés et un homonyme déclenche un choix.
  - Preuve — Le [parseur local](../../crates/search/src/people.rs) reconnaît les noms et alias normalisés, conserve chaque personne distincte et propose les candidats lorsque le nom est ambigu. Les tests incluent accents, apostrophes, homonymes et noms de fichiers.

### SRC-009

- [x] **Reconnaître les lieux cités** · A4 · P1 · M · DONE
  - Prérequis — [ARCH-011](#arch-011), [CAT-004](#cat-004)
  - Références — [REQ-SRC-001](../requirements/03-search/natural-language-search.md), [REQ-GEO-003](../requirements/06-geolocation/geographic-search.md) · [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Une localité ambiguë propose plusieurs candidats et le texte résiduel reste disponible.
  - Preuve — Commit `29d915d`. Les 12 tests Rust de recherche passent sous Windows. Les essais synthétiques couvrent les alias, les lieux sans coordonnées, le chaînage avec les dates et les personnes, ainsi que les homonymes avec région, pays et conservation du texte libre. Le dictionnaire est fourni par l’appelant. Le raccordement au moteur relève d’INT-004.

### SRC-010

- [ ] **Combiner filtres et proximité** · A4 · P1 · L · TODO
  - Prérequis — [SRC-005](#src-005), [SRC-006](#src-006), [SRC-007](#src-007), [SRC-008](#src-008), [SRC-009](#src-009), [OBJ-008](#obj-008)
  - Références — [REQ-SRC-004](../requirements/03-search/combined-filters.md), [REQ-API-004](../requirements/12-interfaces/search-contract.md), [REQ-SRC-001](../requirements/03-search/natural-language-search.md) · [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Appliquer tags exacts et personnes confirmées avant la sélection des candidats. Encoder les descriptions actives et le texte de requête dans un espace texte–texte qualifié en français, distinct de l’index d’images. Écarter une description périmée dès sa correction ou son rejet. Vérifier une paraphrase portant sur un détail absent des tags, puis une sélection étroite avec photo témoin hors filtre. [ADR-0035](../adr/0035-scene-descriptions-in-search.md)
  - Preuve — À renseigner.

### SRC-011

- [ ] **Ordonner et paginer les résultats** · A4 · P1 · M · TODO
  - Prérequis — [SRC-010](#src-010)
  - Références — [REQ-SRC-006](../requirements/03-search/result-ranking.md), [REQ-API-004](../requirements/12-interfaces/search-contract.md) · [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Fusionner par rang réciproque le plein texte, la proximité de description et la proximité d’image. Indiquer les sources utilisées. Deux pages successives restent stables, même à score égal. [ADR-0030](../adr/0030-hybrid-photo-search.md) · [ADR-0035](../adr/0035-scene-descriptions-in-search.md)
  - Preuve — À renseigner.

### SRC-012

- [ ] **Rechercher depuis une image** · A4 · P1 · M · TODO
  - Prérequis — [SRC-004](#src-004)
  - Références — [REQ-SRC-005](../requirements/03-search/similarity-search.md) · [ADR-0030](../adr/0030-hybrid-photo-search.md)
  - Résultat attendu — La photo de départ est exclue et les images proches restent accessibles hors ligne.
  - Preuve — À renseigner.

<a id="lot-fac"></a>

## Visages

A5 · `crates/faces/ et worker/faces/` · [Tableau de bord](#tableau-de-bord)

### FAC-001

- [x] **Évaluer et intégrer YuNet** · A5 · P0 · L · DONE
  - Prérequis — [AI-008](#ai-008), [QA-001](#qa-001)
  - Références — [REQ-FAC-001](../requirements/04-face-recognition/face-detection.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — Afficher les cadres sur une photo orientée et distinguer absence de visage, attente et erreur. Sur copies isolées annotées, mesurer séparément les petits visages manqués et les fausses détections, à deux résolutions. Les étiquettes simulées de QA-001 suffisent uniquement aux essais fonctionnels.
  - Recette — Suivre le [protocole pilote](../adr/0028-face-retrieval.md#choisir-sur-mesures). Réserver les photos de test avant réglage. Isoler la détection du choix CPU ou CUDA. Tester le rattrapage des photos déjà importées.
  - Preuve — [FAC-001-A/B](todo-priorites.md#reprise-après-fac-001-a) intègre YuNet CPU sur aperçu JPEG en mémoire, avec cadres normalisés, scores et cinq repères. Rejeu WebView2 sur `264a262`, profil `int014f30806af826a432a84f5620ef2db2aee` : deux cadres alignés sur le JPEG orienté par EXIF, sélection et zoom, états avant analyse, vide et aperçu illisible, mêmes cadres après redémarrage.
  - Mesure — Rejeu des copies indépendantes réservées et annotées avant inférence (U03-P/Q/R, `3944401`, `f0fa950`, `2961cbf`) sur YuNet 2023mar CPU, appariement un à un à IoU ≥ 0,5. À 384/512 px et au seuil applicatif 0,90, Apollo donne 3/3 aux deux largeurs et ISS manque 4/4 petits visages aux deux largeurs. Zéro cadre parasite sur les deux scènes et les deux témoins négatifs à chaque largeur. À 0,75, ISS manque 4/4 puis 2/4, toujours sans cadre parasite sur ce lot. Le petit corpus et les faux positifs déjà observés en calibration à 0,75 ne justifient pas de modifier le seuil applicatif.
  - Rattrapage — `495273d` sépare le profil de test préimporté, sans travaux, du profil de visionneuse dont les travaux sont mis en pause. Sur main, suite Rust catalogue et application réussie. Les trois recettes ignorées ont réussi : pause et reprise des copies Apollo/ISS après réouverture, préparation autonome, puis rattrapage automatique à l’ouverture de la galerie (deux résultats et une erreur attendue, une tentative par copie). Les manifestes des copies concordent. Aucun original utilisé.
  - Rejeu et reprise — Depuis main, suivre les commandes U03-P/Q/R et U03-S/T/U du [plan unique](plan-action-unique.md#p0--rendre-la-détection-et-lidentification-utilisables). Pour U03-Y, utiliser désormais `library::tests::seed_face_backfill_catalog` avant `gallery::tests::opening_gallery_queues_the_seeded_face_album` dans le même profil isolé. Recette WebView2 via `qualify-gallery-webview.ps1 -FaceFixtures` sur les copies FAC-001-B. La suite Python `faces` réussit aussi (15 tests). Le comparatif CUDA et la recette de bascule U06.3 gardent leurs propres critères.

### FAC-002

- [x] **Aligner les visages détectés** · A5 · P0 · M · DONE
  - Prérequis — [FAC-001](#fac-001)
  - Références — [REQ-FAC-001](../requirements/04-face-recognition/face-detection.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — Chaque zone correspond aux coordonnées de l’image affichée après orientation, du cadrage réduit au plein écran. Vérifier les cinq repères et le recadrage aligné sur des portraits inclinés, à différentes échelles.
  - Preuve — `922a20a` partage le recadrage 112 × 112 entre l’encodeur SFace et la recette. Sur main à `93221aa`, WebView2 a vérifié deux cadres sur le JPEG de groupe stocké en orientation EXIF 6, à l’ajustement, en plein écran, au retour et au zoom ×1,5, puis après redémarrage. L’amorçage Rust ignoré par défaut a passé dans le profil `int014a8445290dcba4eb882757c74ea1edb76`. Copies intactes aux deux passages et aucun original utilisé.
  - Mesure — YuNet 2023mar CPU a renvoyé les cinq repères à −20°, 0° et +20° sur le portrait U03-C annoté, à 384 × 240 et 512 × 320. Écarts observés de 1,04 à 13,02 px dans les aperçus. Écart médian d’échantillonnage du recadrage par rapport au recadrage annoté de 3,17 à 13,20 px dans le portrait 512 × 320. Six recadrages exploitables par SFace, six vecteurs finis non nuls de 128 composantes. Les écarts mesurent la précision du détecteur sur un seul portrait à trois inclinaisons. La qualification des seuils de reconnaissance relève de FAC-003. Manifeste U03-C identique.
  - Rejeu — Contrôles sous `target/plan-unique/controles`. Suite `worker/faces` (15 succès) dans `Integration-391068d3-7aa3-4e59-8427-d969c90b327a.log`. Ajouter `--inclined` à la commande U03-BR de [rejeu SFace](plan-action-unique.md#p0--rendre-la-détection-et-lidentification-utilisables), journal `Recette-750275b4-a2f1-487f-979d-7d6db35ce0b1.log`. Exécuter `qualify-gallery-webview.ps1 -FaceFixtures target/priorites/fac-001-b/fixtures -FrontendDist dist` avec les assets FAC-001, journal `Recette-c33cff5b-4cd4-4b9f-8d26-db54b1efac61.log`.
  - Reprise — FAC-002 est disponible pour FAC-003, FAC-012 et la revue FAC-011. La recette U06.3 reste une session distincte après FAC-006 et FAC-011. Réservation FAC-002 libérée.

### FAC-003

- [x] **Évaluer et intégrer SFace** · A5 · P0 · L · DONE
  - Prérequis — [FAC-002](#fac-002)
  - Références — [REQ-FAC-002](../requirements/04-face-recognition/face-embeddings.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — En plus des paires, mesurer la recherche parmi plusieurs personnes avec des inconnus. Fixer seuil et marge entre deux personnes sur la calibration. Tester sur des personnes et événements distincts. Comparer CPU et RTX 3090 à poids identiques, y compris les transferts et le repli CPU. Publier effectifs, erreurs et limites selon [ADR-0028](../adr/0028-face-retrieval.md).
  - Revue U06-AE — U03-CP (`e1e4e44`) a comparé CPU et CUDA et figé seuil et marge avant le test. Le rappel atteint 4/12 sur CL et 1/8 sur CO, avec une confusion possible entre les frères Kelly. SFace est retenu pour les propositions à confirmer. La cible de rappel du pilote reste ouverte. [Mesures, coûts et décision](../adr/0028-face-retrieval.md#décision-de-qualification-sface-du-19-décembre-2026-u03-cp)
  - Validation FAC-003 sur main à `7801745` — FAC-002 validée. SFace 2021dec est intégré sur CPU dans le worker (`4d3d0a5`). La décision `e1e4e44` retient les propositions « À vérifier » avec confirmation humaine. Le catalogue applique le seuil cosinus CK de 0,6926433019820208 et la marge de 0,509485483506866. Le test Rust ignoré par défaut `proposes_known_person_from_application_previews` a réussi avec le runtime embarqué adjacent, une référence confirmée, une autre vue proposée et une vue inconnue écartée.
  - Rejeu des mesures — CK retrouve 4/5 connus et propose 0/4 inconnus. Aux valeurs CK figées, CL retrouve 4/12 (0/7 inconnus proposés) et CO 1/8 (0/8), sans erreur d’identité observée. CPU et CUDA concordent. Les mesures de bout en bout sur trois visages incluent les transferts (20 passages à chaud, 46,214 ms CPU et 24,574 ms RTX 3090 lors de BV). Au rejeu BX, à 83 % de charge pour une limite de 75 %, les trois empreintes du repli concordent octet pour octet avec le témoin CPU. Manifeste de 65 fichiers de qualification et manifeste de l’album applicatif stables. Aucun original utilisé.
  - Journaux dans `target/plan-unique/controles` — CK `Recette-98293143-46ec-48f4-bff3-6923235c3518.log`, CL `Recette-93503bb0-c222-40d3-b557-4e713753b2d8.log`, CO `Recette-852d0962-b909-4c09-84dd-13139efe9044.log`, BX `Recette-bf03853f-92ac-42d4-8769-0e96e1742d2b.log`, parcours Rust `Recette-c2bca134-bbb9-4af1-bbd8-796f7fa66f94.log`. Suite worker 128 réussis, 3 ignorés (`Integration-a10c6e47-5f7f-46ef-9821-4eb70a013ed3.log`). Suites Tauri et catalogue 168 réussis, 56 ignorés par défaut (`Integration-977caecb-a698-485f-9079-2fe7309692dd.log`).
  - Limites et reprise — Le témoin Kelly peut être confondu au réglage CK et les effectifs restent trop faibles pour valider la qualité cible du pilote. Recalibrer sur de nouveaux événements et mesurer sur des personnes et événements inédits pour qualifier le pilote. Reprendre U06.3 dans sa session après ses autres prérequis.

### FAC-004

- [x] **Encoder chaque visage** · A5 · P0 · M · DONE
  - Prérequis — [FAC-003](#fac-003), [FAC-012](#fac-012), [CAT-007](#cat-007), [AI-011](#ai-011)
  - Références — [REQ-FAC-002](../requirements/04-face-recognition/face-embeddings.md) · [ADR-0008](../adr/0008-face-recognition.md), [ADR-0016](../adr/0016-model-versioning.md)
  - Résultat attendu — Relier chaque empreinte à sa zone, sa révision, ses poids et son prétraitement. Une analyse interrompue reprend sans doublon. Vérifier un groupe dépassant 64 Kio de résultats sans perte de visage ni dépassement de trame du worker.
  - Revue U06-AE — U04-B à F vérifie la reprise par cadre et génération. Sur trois visages, arrêt à 1/3 puis arrivée à 3/3 après réouverture (`a40ffd1`). La recette de groupe dont les résultats SFace cumulés dépassent 64 Kio reste à produire.
  - Recette U06-AF (`288a9b4`) — 48 zones de test sur une copie, 131 904 octets cumulés. Après fermeture à 1/48 et reprise, une empreinte courante par identifiant. [Preuves sous U06](plan-action-unique.md).
  - Validation A0 sur main à `c3bc932` — FAC-003, FAC-012, CAT-007 et AI-011 sont DONE. La publication catalogue lie l’empreinte à l’identifiant du cadre de la révision courante et à la génération YuNet 2023mar / SFace 2021dec, qui identifie les poids par SHA-256 et le prétraitement `opencv-alignCrop-bgr-v1`. Les cadres sans vecteur restent annotables selon la validation FAC-012.
  - Rejeu natif Windows CPU — Les deux recettes ignorées ont réussi avec le binaire compilé sur `c3bc932`. Sur trois visages détectés, reprise de 1/3 à 3/3. Sur 48 zones de test à repères identiques, reprise de 1/48 à 48/48, exactement une empreinte de 512 octets par identifiant de la génération courante après réouverture. 48 trames de 2 748 octets, soit 131 904 octets cumulés et une taille individuelle inférieure à 64 Kio. Manifeste de la copie isolée identique, aucun original utilisé.
  - Vérifications et reprise — Suite Tauri/catalogue, 168 succès et 56 ignorés par défaut. Journaux sous `target/plan-unique/controles` : `Integration-97a1a192-75e8-420d-b168-dd87f22ce122.log` et `Recette-8899ee38-4a4a-4d38-b21d-8f4a11f3f1bc.log`. Encodage et instrumentation déjà intégrés, aucun changement produit requis. FAC-005 devient disponible. La recette U06.3 garde sa propre session après FAC-006 et FAC-011. Réservation libérée.

### FAC-005

- [x] **Indexer les empreintes faciales** · A5 · P0 · L · DONE
  - Prérequis — [FAC-004](#fac-004)
  - Références — [REQ-FAC-002](../requirements/04-face-recognition/face-embeddings.md), [REQ-AI-004](../requirements/09-ai-engine/model-upgrades.md) · [ADR-0028](../adr/0028-face-retrieval.md), [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — Recharger un index facial dédié. Mesurer la recherche exacte par blocs sur vecteurs compatibles, filtres inclus. Tester la reconstruction et les résultats au-delà des vingt premiers. Évaluer USearch/HNSW si nécessaire pour les groupes ou la latence, avec rappel comparé à l’exact. Le chantier sémantique SRC-004 reste indépendant.
  - Preuves sur main à `7205fb6` — FAC-004 validée en `2ee1177`. La recette U04-N (`a5e4b1f`) retrouve les mêmes 22 propositions ordonnées après reconstruction de l’index SQLite facial et réouverture. Le témoin et l’ancienne génération sont exclus. Rejeu réussi sur vecteurs synthétiques et sur les vecteurs des trois copies U04-C.
  - Mesure U06-AG (`1d1479d`), rejouée sur main — 60 000 photos synthétiques, une référence, CPU local, profil debug, sans import concurrent. Première proposition lisible au catalogue en 1,033 s. Les 53 999 scores attendus sont vérifiés après 422 blocs, en 48,186 s. Pic SQLite de 5 175 936 octets. Les générations incompatibles et les cadres de la photo de référence sont exclus.
  - Décision et reprise — Conserver l’exact pour la recherche individuelle. Mesurer le p95 à chaud et le rendu WebView dans la qualification applicative. Comparer rappel et coût d’USearch/HNSW à l’exact si le regroupement à grande échelle ou le p95 l’exige. FAC-006 peut reprendre. U06.3 garde sa propre recette après ses prérequis.
  - Vérifications — Suite catalogue de 70 succès et 5 ignorés par défaut, puis les deux recettes ignorées applicables réussies. Journaux sous `target/plan-unique/controles` : `Integration-67c4af16-d519-4fc2-85cc-bc214ea6233f.log`, `Recette-75621ea6-2ef4-4cdd-99fb-c11d5bad3c1b.log` et `Recette-aaf86c26-2471-4ea6-919a-ffa7caee7939.log`. Produit déjà intégré. Les essais utilisent des profils locaux, des données synthétiques et des vecteurs de copies. Aucun original utilisé. Réservation libérée.

### FAC-006

- [x] **Regrouper les visages proches et proposer les personnes connues** · A5 · P0 · M · DONE
  - Prérequis — [FAC-005](#fac-005)
  - Références — [REQ-FAC-003](../requirements/04-face-recognition/face-clustering.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — Une personne nommée est retrouvée dans les autres photos et les visages inconnus sont proposés par groupes révisables.
  - FAC-006-A — Une identification manuelle déclenche une recherche dans les autres photos et les nouveaux imports sont comparés aux références confirmées. Proposer « À vérifier » uniquement pour une identité non ambiguë. Une correction pendant le calcul prime sur le résultat. Vérifier la persistance des rejets après reprise.
  - Recette manuelle du 19 décembre — L’utilisateur a associé un visage à une personne et confirmé que les propositions du moteur désignaient la bonne personne sur les visages examinés. Preuve partielle. L’ordre import puis identification ou identification puis import, les cas ambigus et la persistance des rejets restent à documenter pour cet essai. [Suivi de la recette](plan-visages.md#4-retrouver-automatiquement-les-autres-photos).
  - FAC-006-B — Regrouper les inconnus en arrière-plan avec voisins réciproques et contrôle du groupe entier. Rejouer le cas A proche de B, B proche de C, A incompatible avec C. Respecter les séparations et les visages distincts de la même photo. Garder les isolés visibles. Les deux sous-jalons sont requis.
  - Revue U06-AE — U04-H à M couvre proposition, correction, nouvel import et réanalyse. U06-Q protège la correction pendant le calcul. U05-A à E couvre les voisins réciproques, la chaîne incompatible, les séparations et la reprise par blocs. U06-W vérifie la fermeture du créneau entre deux blocs. La clôture dépend de FAC-005.

  - Revue A0 sur `d292c09` — FAC-005 est DONE (`04d0eaa`). FAC-006-A : le runtime YuNet/SFace sur trois copies confirme la proposition après nomination avant encodage et après nomination sur album préencodé. Le témoin reste sans identité. U04-K à M établissent l’abstention face aux deux références concurrentes, la proposition pour un import ultérieur et la relecture après réanalyse. U06-Q vérifie le refus de publication tardive après correction. `d292c09` ajoute dans `crates/catalog/src/connections/tests.rs` la réouverture après rejet et vérifie l’absence de la proposition dans la liste et pour le cadre, sur vecteurs synthétiques et sur les copies U04-C.
  - FAC-006-B — Suite catalogue : chaîne incompatible, voisins réciproques entre pages, exclusion de deux cadres de la même photo, séparation persistante, isolés et reprise. La suite Tauri rejoue la fermeture du créneau entre deux blocs et la publication après réouverture. Sur 25 vecteurs annotés CL : 30 paires de même identité réunies, 8 séparées, aucune des 262 paires d’identités différentes fusionnée. U05-F à I couvrent la révision des groupes dans Personnes.
  - Journaux (`target/plan-unique/controles`) — Suite Tauri/catalogue `Integration-8c60ec7d-8626-436c-ac6c-d83b2adee9aa.log`, propositions natives `Recette-ecad649f-be39-451d-975e-4c26318a5d09.log`, vecteurs copiés `Recette-61e48217-1106-4039-bc1e-d49be58dce59.log` et mesure `Recette-6030e5ae-49ca-4150-bf79-04a70e68d84d.log`.
  - Limite et reprise — Le rejeu WebView2 a confirmé la proposition du nouvel import et l’abstention sur le témoin. En relisant la grille, le pilote a expiré sur `nouvelle.png` avant la fin de la recette (`Recette-e101863d-7d0d-4dde-9508-231bcdbf841a.log`). Pour ce parcours complet, la revue s’appuie aussi sur les preuves intégrées U04-M/N. Aucun original utilisé. Réservation libérée. Poursuivre FAC-007 ou, après FAC-011, la recette distincte U06.3.

### FAC-007

- [ ] **Nommer un groupe** · A5 · P0 · M · TODO
  - Prérequis — [FAC-006](#fac-006)
  - Références — [REQ-FAC-004](../requirements/04-face-recognition/person-management.md), [REQ-UI-005](../requirements/08-user-interface/people-browser.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — Sélectionner tout ou partie d’un groupe, prévisualiser les visages et les photos distinctes, puis rattacher à une personne existante ou à créer. Réutiliser la confirmation par zone de FAC-012. Vérifier les homonymes, le renommage, les photos communes et la recherche avec les seules identités confirmées.
  - Revue U06-AE — U05-F/G vérifie la sélection partielle et le rattachement. U05-H/I couvre les homonymes et les photos communes. Après redémarrage, Léa retrouve P1/P2, Paul P1/P3 et leur intersection P1 seule (`74678c8`). Le renommage d’une fiche avec relecture des résultats de recherche reste à qualifier.
  - Recette U06-AH (`9feac16`) — Après renommage de Léa en Alice dans Personnes et redémarrage, la recherche par Alice retrouve les deux photos confirmées et celle par Léa est vide. La galerie de Paul et l’intersection restent correctes. [Preuves sous U06](plan-action-unique.md).

### FAC-008

- [ ] **Fusionner deux identités et scinder les groupes** · A5 · P0 · M · TODO
  - Prérequis — [FAC-007](#fac-007)
  - Références — [REQ-FAC-005](../requirements/04-face-recognition/manual-corrections.md), [REQ-FAC-004](../requirements/04-face-recognition/person-management.md), [REQ-UI-005](../requirements/08-user-interface/people-browser.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — Deux fiches correspondant à la même personne peuvent être réunies sous l’identité choisie. La fusion conserve les zones, les références nommées manuellement et le statut des associations à vérifier. La galerie résultante affiche chaque photo une fois. La scission continue de porter sur les seuls visages sélectionnés.
  - Recette — Fusionner deux identités dont les galeries se recoupent, puis vérifier les photos distinctes, les zones et la conservation des annotations. Vérifier aussi qu’une annulation conserve les deux identités d’origine.
  - Preuves U06-AI à AK — Aperçu, annulation et fusion de deux galeries recouvrantes en WebView, puis scission de deux des quatre cadres vers une nouvelle fiche. Après redémarrage, la recherche par chaque nom retrouve deux photos, dont une commune. Les propositions après fusion et le retour arrière transactionnel de la scission sont vérifiés en catalogue. [Recettes et limites sous U06](plan-action-unique.md). La clôture V1 dépend de FAC-007.

### FAC-009

- [ ] **Préserver les corrections** · A5 · P0 · M · TODO
  - Prérequis — [FAC-008](#fac-008)
  - Références — [REQ-FAC-005](../requirements/04-face-recognition/manual-corrections.md), [REQ-UI-005](../requirements/08-user-interface/people-browser.md) · [ADR-0008](../adr/0008-face-recognition.md), [ADR-0016](../adr/0016-model-versioning.md)
  - Résultat attendu — Un nouveau calcul respecte les séparations, rejets et identifications confirmés.
  - Preuve U06-AL — Après masquage du premier cadre et nouvelle inférence YuNet sur une copie, le second cadre reste confirmé, visible et recherchable au redémarrage. [Recette et limites sous U06](plan-action-unique.md).
  - Preuve U06-AO — Lorsque deux détections recouvrent une ancienne zone masquée, la visionneuse conserve les deux jusqu’au choix explicite. Le cadre choisi reste masqué après redémarrage. [Recette et limites sous U06](plan-action-unique.md).
  - Preuve U06-AN — Une ancienne détection masquée sans correspondance reste consultable par zone et version après une nouvelle inférence et un redémarrage. Le cadre manuel nommé reste recherchable. [Recette et limites sous U06](plan-action-unique.md).

### FAC-010

- [ ] **Ajouter un visage manquant** · A5 · P1 · M · TODO
  - Prérequis — [FAC-009](#fac-009)
  - Références — [REQ-FAC-005](../requirements/04-face-recognition/manual-corrections.md) · [ADR-0008](../adr/0008-face-recognition.md), [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Une zone tracée à la main peut être liée à une personne sans modifier le fichier.
  - Preuve U06-AM — Sur le petit portrait manqué par YuNet, le tracé puis la création d’Ariane rendent la copie recherchable immédiatement. Cadre, nom et recherche vérifiés au redémarrage, manifeste des copies identique. Le prérequis FAC-009 reste ouvert. [Recette et limites sous U06](plan-action-unique.md).

### FAC-011

**FIX-VIEWER-FACES** · DONE après U06.2 · La compilation Windows rétablit les droits de lecture et d’exécution du processus isolé sur le moteur réutilisé. Fermeture 0xc0000135 reproduite puis corrigée sur JPEG synthétique. Le test probe_yunet_viewer_on_installed_runtime valide la détection et la relecture sans modifier les sources. Les 11 tests actifs filtrés par face passent.

- [x] **Isoler le moteur de visages derrière une interface interchangeable** · A5 · P1 · M · DONE
  - Prérequis — [FAC-002](#fac-002)
  - Références — [REQ-FAC-002](../requirements/04-face-recognition/face-embeddings.md) · [ADR-0008](../adr/0008-face-recognition.md), [ADR-0016](../adr/0016-model-versioning.md)
  - Résultat attendu — `detect` et `embed` sont appelés via une interface unique. Les moteurs `opencv` (YuNet et SFace, défaut) et `insightface` (usage non commercial) se choisissent par configuration. Chaque empreinte porte son moteur et sa version. Un changement de moteur relance le calcul sans perdre noms, séparations, exclusions ni zones manuelles. Le moteur `insightface` est exclu des distributions commerciales.
  - Livraison A0 — `ff7de00` réunit `detect` et `embed` dans `FaceEngine`. Le profil choisit YuNet/SFace ou SCRFD/ArcFace et les travaux en file conservent leur génération. Les nouvelles analyses emploient la génération sélectionnée, avec réutilisation des données compatibles déjà calculées. Les poids et adaptateurs InsightFace sont exclus du paquet NSIS. FAC-002 est DONE depuis `93221aa`.
  - Contrôles sur main — 284 tests Rust réussis, 60 ignorés par défaut. La suite couvre la séparation explicite après regroupement et réouverture. Cinq tests natifs ignorés passent sur runtime synthétique, dont le changement de profil pendant un travail et la sonde YuNet. Deux tests SFace ignorés vérifient l’encodage par lots et la reprise sur une copie de groupe. Journaux `Integration-037598b0-b5c9-40ba-89b5-a11fdb8a23e3.log`, `Recette-2873a61c-e62a-416c-ac90-87eb8e6d85a7.log` et `Recette-c5618f6c-21da-4a38-9f7e-a3d4b470b6ce.log` sous `target/plan-unique/controles`.
  - Recettes sur main — Build Vite réussi (`Integration-d4f0ec64-b907-4abc-b50b-c458ec9c4a84.log`). WebView2 avec `buffalo_l` publie deux vecteurs ArcFace de 512 composantes et relit les confirmations, l’exclusion, le cadre manuel et sa géométrie après les bascules SCRFD → OpenCV → SCRFD (`Recette-0163338b-7c80-42de-bf1e-1aeabbde5f7e.log`). Le paquet NSIS synthétique livre YuNet et SFace et exclut les poids et adaptateurs InsightFace, y compris le bytecode témoin (`Recette-1dd4f81f-aaa1-4104-b900-29f0b9101652.log`). Les premiers lancements natifs déclenchés dans le bac à sable ont échoué sur les permissions. Les rejeux Windows autorisés réussissent. Manifestes photo identiques, aucun original utilisé.
  - Fichiers et reprise — `src-tauri/src/worker.rs`, `src-tauri/src/worker/faces.rs`, `src-tauri/src/library/image_analysis.rs`, `worker/distribution/photo-finder.nsi` et suivi A0. La bascule entraînée a été vérifiée sur un seul montage annoté et la séparation dans la suite catalogue. Les modes de réanalyse et la reconstruction des références relèvent de la session U06.3. Réservation libérée.
  - Preuve U06.2 — Sous WebView2 sur copies annotées, SCRFD et ArcFace avec les poids entraînés `buffalo_l` publient deux cadres et deux vecteurs versionnés de 512 composantes. Les redémarrages SCRFD, OpenCV puis SCRFD conservent la confirmation, l’exclusion et la géométrie du cadre manuel. FAC-002 était ouverte lors de cette recette. [Recette et reprise sous U06](plan-action-unique.md).
  - Preuve partielle U06.1 — L’import et le rattrapage des cadres SCRFD visibles programment un travail par cadre et génération ArcFace. Sur graphes synthétiques, les rejeux conservent les mêmes travaux et les vecteurs paraissent dans la génération mise en file après bascule et réouverture. [Recettes et limites sous U06](plan-action-unique.md).
  - Preuve partielle U06-AX — L’analyse interactive SCRFD programme un travail ArcFace par cadre visible si le profil fournit aussi le SHA-256 ArcFace. La recette Windows publie deux vecteurs versionnés malgré une bascule et un redémarrage entre travaux. [Recette et reprise sous U06](plan-action-unique.md).
  - Preuve partielle U06-AW — La file des imports et la demande explicite partagent le travail du détecteur configuré. Après réouverture, le consommateur publie les zones sous la génération enregistrée à la mise en file. [Recette sous U06](plan-action-unique.md).
  - Preuve partielle U06-AV — Le profil choisit le détecteur interactif. La commande Tauri vérifie le SHA-256 annoncé par SCRFD, publie ses cadres et relit les corrections après réouverture. [Configuration, recette et reprise sous U06](plan-action-unique.md).
  - Preuve partielle U06-AU — La publication SCRFD matérialise les cadres des copies par version du détecteur. Une empreinte ArcFace synthétique associée au cadre publié est relue après réouverture. [Recette et reprise sous U06](plan-action-unique.md).
  - Preuve partielle U06-AT — Le worker SCRFD sur CPU renvoie cadres et cinq repères dans les coordonnées de l’aperçu. Deux ancres concordantes donnent un seul cadre. Le graphe synthétique annonce sa version par SHA-256. [Recette et reprise sous U06](plan-action-unique.md).
  - Preuve partielle U06-AS — Le worker CPU aligne les cinq repères et renvoie les 512 composantes avec le SHA-256 du graphe ONNX chargé et la version d’alignement. Recette sur graphe synthétique par le protocole stdio. Le raccordement Tauri et la qualification avec des poids entraînés restent ouverts. [Preuves et reprise sous U06](plan-action-unique.md).
  - Preuve partielle U06-AR — Après migration et réouverture du catalogue, les vecteurs ArcFace synthétiques sont conservés par poids et alignement aux côtés des confirmations et des vecteurs SFace. [Recette et reprise du raccordement du moteur](plan-action-unique.md).
  - Preuve partielle U06-AQ — La visionneuse restitue la zone confirmée d’une génération historique, avec son nom et sa provenance. La recette vérifie sa géométrie après nouvelle détection YuNet et redémarrage. [Résultat et limites sous U06](plan-action-unique.md).
  - Preuve partielle U06-AP — Le retour à une génération révisée conserve le masquage et le voisin confirmé dans un catalogue synthétique rouvert. La bascule par configuration entre deux moteurs installés reste à qualifier. [Recette et limites sous U06](plan-action-unique.md).

### FAC-012

- [x] **Modéliser, nommer et évaluer un visage** · A5 · P0 · M · DONE
  - Prérequis — [FAC-002](#fac-002)
  - Références — [REQ-FAC-001](../requirements/04-face-recognition/face-detection.md), [REQ-FAC-002](../requirements/04-face-recognition/face-embeddings.md), [REQ-FAC-004](../requirements/04-face-recognition/person-management.md) · [ADR-0008](../adr/0008-face-recognition.md), [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Conserver par visage zone orientée, origine, score, qualité, empreinte optionnelle, statut et identité stable. Nommer deux zones indépendamment depuis la visionneuse, même sans empreinte. Protéger les liens historiques et actualiser la recherche par nom à chaque correction selon [ADR-0028](../adr/0028-face-retrieval.md). Vérifier que les suggestions sont absentes du plein texte et de l’export.
  - Recette — Régler taille, flou et confiance sur le lot de calibration de FAC-001. Vérifier au redémarrage les confirmations et la file de rapprochement à traiter dès disponibilité des empreintes. Garder toute zone non exploitable visible et nommable.
  - Revue A0 sur main à `2afe09c` — FAC-002 validée (`86956eb`). Les migrations `11fa92f` et `94eb515` préservent les liens historiques et stabilisent les identifiants par cadre et révision. La suite Rust catalogue et Tauri (168 succès, `Integration-9bd2527c-c5ea-4971-b4f4-32ffba1c22c6.log`) vérifie la correction ciblée et l’actualisation du plein texte (`12d1da7`), ainsi que l’exclusion d’une suggestion non confirmée du plein texte et des exports JSON, CSV et XMP (`d64a7a6`).
  - Recette WebView2 — Les deux cadres YuNet du JPEG orienté ont été nommés séparément avant encodage, avec relecture des confirmations et des mêmes identifiants et mesures après redémarrage (`2ca877b`, `6e38f39`, `Recette-9925d977-af38-4e42-a580-f7b7a946467c.log`). Petits côtés de 45,60 et 45,39 px, variances du laplacien de 569,84 et 516,83, confiances de 0,9471 et 0,9429. Le test Rust sur un cadre de 24 px et de variance nulle vérifie qu’il reste nommable. Le premier rejeu sur bureau interactif a échoué à l’entrée en plein écran au second passage. Le rejeu complet a réussi sur deux processus.
  - Calibration — Les rejeux CK et CL sur copies et dégradations en mémoire (`Recette-26c15bce-2fbe-4375-9b67-efabed7b2d44.log`, `Recette-ad9f3808-6208-4b1b-bf5f-5e401ddfa281.log`) confirment les mesures U06-AA à AC. YuNet conserve une confiance minimale de 0,90. Le petit côté de 32 px et la variance de 20 ont été évalués comme seuils de filtre. Aucune proposition gagnée ou perdue sur ce corpus. Les mesures servent d’indicateurs de qualité selon ADR-0028.
  - Rapprochement — Les deux recettes Rust ignorées par défaut ont réussi à côté du runtime YuNet/SFace avec les trois copies U04-A (`Recette-7f834dbf-9fca-4869-b7a2-1bf6c5ee0ee4.log`, `Recette-cea33473-8a1a-4e6d-9067-a3f17bcc4397.log`). Elles vérifient la reprise et la publication après encodage ou après ouverture du créneau. U06-V (`1692cf0`) couvre la liste « À vérifier » déjà ouverte.
  - Reprise — Journaux sous `target/plan-unique/controles`. Manifestes FAC-001-B et U04-A identiques. Aucun original utilisé. Réservation libérée. Poursuivre les prérequis de FAC-004. La recette U06.3 garde sa propre session après FAC-006 et FAC-011. [Recettes et limites](plan-action-unique.md)

### FAC-013

- [ ] **Proposer les modes d’analyse des visages** · A5 · P1 · M · TODO
  - Prérequis — [FAC-006](#fac-006), [FAC-011](#fac-011)
  - Références — [REQ-FAC-003](../requirements/04-face-recognition/face-clustering.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — Trois modes : nouvelles photos, rescanner le périmètre choisi, rapprocher sans redétecter. Une action reconstruit les références depuis les visages confirmés. Aucun mode n’efface une identité confirmée, un rejet ni une zone manuelle.
  - Preuve partielle — U06.3 dans le [plan d’action unique](plan-action-unique.md). Sur `cbbae08`, les quatre actions ont une entrée dans l’application. Le rescan vérifie les cadres d’une sélection déjà analysée et signale les divergences. Le rapprochement et la reconstruction sont qualifiés avec SFace. Restent la réconciliation des cadres divergents et les références ArcFace.
  - Revue A0 — `75af13f` ajoute le rescan d’une photo sélectionnée dépourvue d’analyse pour le moteur actif. La recette SCRFD valide le témoin hors sélection, la confirmation et le masquage après réouverture. Le rejeu des quatre commandes sous WebView2 et la persistance catalogue des décisions confirment la preuve SFace. La réconciliation des divergences et les références ArcFace restent à qualifier. [Journaux U06.3](plan-action-unique.md).
  - Revue A0 — `6cf5a97` et `50acdaf` reconstruisent les références et recalculent les scores ArcFace à génération figée sans relancer le détecteur. Les essais catalogue relisent le profil après réouverture. Le rescan de cadres divergents et la publication de propositions ArcFace calibrées restent ouverts. [Preuves U06.3](plan-action-unique.md).

<a id="lot-obj"></a>

## Objets et scènes

A6 · `crates/objects/ et worker/objects/` · [Tableau de bord](#tableau-de-bord)

### OBJ-001

- [x] **Évaluer et intégrer RT-DETR** · A6 · P0 · L · DONE
  - Prérequis — [AI-008](#ai-008), [QA-001](#qa-001)
  - Références — [REQ-OBJ-001](../requirements/05-object-recognition/object-detection.md) · [ADR-0009](../adr/0009-object-detection.md)
  - Résultat attendu — Le rapport mesure erreurs, latence et mémoire sur le corpus avant adoption.
  - Preuve partielle — [Mesure sur RTX 3090](../../worker/objects/qualification-rt-detr.md), `3925085`. Huit instances annotées retrouvées sur huit vues et cinq classes. Une prédiction de table est hors périmètre. Débit de 40,92 images/s par lots de quatre sous WSL2 confiné. Confirmer sur un corpus plus représentatif et sur le runtime de production Windows avant adoption.
  - Qualification complémentaire — `89b644b`, précision 66,7 % et rappel 63,2 % sur douze vues difficiles. Windows LPAC retrouve les 32 régions sur vingt vues en CPU et avec DirectML, respectivement `fae0f3b` et `448d646`. La mesure mémoire et les limites de redistribution sont consignées en `da344ef`. Valider la qualité sur des scènes indépendantes pour la décision d’usage local. La revue de redistribution est suspendue.
  - Critère de sortie — Adopter pour l’usage local si l’inférence passe par le worker de production sous LPAC sur des aperçus préparés par Rust, si un résultat périmé est refusé et si la précision, le rappel, la mémoire et le débit sont mesurés. Ces points sont acquis (`cfbfe2f`, `6c0356c`, `a7c5766`, `89b644b`, `da344ef`). Décision A0 du 17 décembre 2026 : RT-DETR adopté pour l’usage local. Les fragmentations sous occultation sont des limites consignées, corrigeables via OBJ-007. Les tests sur d’autres véhicules ne bloquent pas l’adoption.

### OBJ-002

- [x] **Détecter plusieurs objets** · A6 · P0 · L · DONE
  - Prérequis — [OBJ-001](#obj-001)
  - Références — [REQ-OBJ-001](../requirements/05-object-recognition/object-detection.md) · [ADR-0009](../adr/0009-object-detection.md)
  - Résultat attendu — Un cliché peut renvoyer plusieurs occurrences ou aucune.
  - Preuve — `3b4630b`, `ebe9100` : `detections()` sert le chemin d’inférence natif. Rejeu du détecteur RT-DETR FP32 réel avec `detections.py` sur CPU, 20 vues ([résultats](../../worker/objects/resultats-rt-detr-detections-cpu.json)) : 0 détection (`coins.png`, `rocket.jpg`, deux témoins négatifs), 1, 2, 3 et 5 détections selon la vue ; 20 vues concordantes avec les résultats archivés, aucune détection en trop ou manquante, IoU minimale 0,99964, écart de score maximal 0,0029. Limite : rejeu hors LPAC (CPU), le post-traitement NumPy ne dépend pas du confinement.

### OBJ-003

- [x] **Enregistrer zones et scores** · A6 · P0 · M · DONE
  - Prérequis — [OBJ-002](#obj-002), [CAT-007](#cat-007)
  - Références — [REQ-OBJ-001](../requirements/05-object-recognition/object-detection.md) · [ADR-0009](../adr/0009-object-detection.md)
  - Résultat attendu — Chaque zone se superpose à l’aperçu orienté avec score et provenance.
  - Preuves — [OBJ-003-D](todo-priorites.md#reprise-après-obj-003-d) établit la publication liée au contenu et le refus d’une réponse tardive. [OBJ-003-E](todo-priorites.md#reprise-après-obj-003-e) relie Tauri au worker d’inférence via l’aperçu orienté en mémoire. [OBJ-003](todo-priorites.md#reprise-après-obj-003) vérifie le déclenchement dans la fiche WebView2, les deux zones « avion » à 100 % et 150 %, les scores et la version du modèle. Le ciel vide affiche le résultat à zéro zone et les deux états persistent après redémarrage. Une révision de contenu rend les anciennes zones invisibles à la fiche et la republication conserve les notes manuelles.

### OBJ-004

- [x] **Traduire les catégories** · A6 · P0 · M · DONE
  - Prérequis — [OBJ-001](#obj-001)
  - Références — [REQ-OBJ-003](../requirements/05-object-recognition/automatic-tagging.md) · [ADR-0009](../adr/0009-object-detection.md)
  - Résultat attendu — Les libellés français sont associés à des identifiants stables, y compris après traduction.
  - Preuve — [Reprise OBJ-004](todo-priorites.md#reprise-après-obj-004). Les 80 identifiants et leur ordre concordent avec la configuration RT-DETR qualifiée. Le worker associe les 80 libellés français aux identifiants sur des détections synthétiques. Une retouche du libellé conserve l’identifiant et les autres champs. [OBJ-003-D](todo-priorites.md#reprise-après-obj-003-d) a publié deux régions `4 · avion` avec le modèle réel.

### OBJ-005

- [ ] **Classifier les scènes** · A6 · P1 · M · TODO
  - Prérequis — [SRC-002](#src-002)
  - Références — [REQ-OBJ-002](../requirements/05-object-recognition/scene-classification.md) · [ADR-0007](../adr/0007-semantic-search.md), [ADR-0009](../adr/0009-object-detection.md)
  - Résultat attendu — Les scènes sont proposées à partir du vocabulaire versionné et les scores faibles ne sont pas imposés. Valider plusieurs formulations et catégories de décor selon [ADR-0031](../adr/0031-visual-tags-captions.md).
  - Preuve partielle — [OBJ-005-A](../../worker/semantic/evaluation.md#obj-005-a--libellés-de-scène-et-abstention). Huit libellés français versionnés, calcul multilibellé et abstention vérifiés avec le worker SigLIP 2 Windows CPU. Le seuil expérimental produit quatre faux positifs et une omission sur neuf vues indépendantes. Étendre le corpus avant de qualifier un seuil et de publier les scènes.
  - Qualification complémentaire — [OBJ-005-B](../../worker/semantic/evaluation.md#obj-005-b--abstention-sur-des-scènes-photographiques). Deux lots de vingt copies photographiques couvrent chacun les huit catégories. Sur la validation, le seuil recalibré à 0,08 donne sept vrais positifs, un faux positif et douze omissions. Ce seuil est écarté pour la publication locale. Comparer les formulations ou les seuils par catégorie sur la calibration avant une nouvelle validation indépendante.

  - Décision complémentaire — [OBJ-005-C](../../worker/semantic/evaluation.md#obj-005-c--décision-sur-les-seuils-par-catégorie). Les seuils par catégorie donnent 14 vrais positifs, 5 faux positifs et 5 omissions sur la validation d’OBJ-005-B. Trois témoins sur cinq reçoivent un libellé. Les seuils sont écartés pour l’usage local. Comparer les formulations et valider sur un lot inédit avant de publier.
  - Qualification U07.4 — `c6761c4`. Comparaison des formulations sur 26 copies de calibration et rejeu sur 26 vues indépendantes. Les seuils descriptifs par catégorie reproduisent 21 vrais positifs, 2 faux positifs, 17 omissions et 11 abstentions. Activités, événements et combinaison ville + montagne restent manqués. Les seuils sont écartés pour l’activation. [Rapport](../../worker/semantic/evaluation.md#u074--qualification-cpu-des-scènes-vis-06-et-obj-005)
  - Qualification OBJ-005-D — 52 copies puis 44 copies indépendantes. Les seuils resserrés donnent 13 vrais positifs, 4 faux positifs, 15 omissions et 27 abstentions. Les deux vues côtières restent sans « montagne ». A0 écarte le réglage pour l’activation. Reprendre le diagnostic des confusions avant une nouvelle validation. [Mesures et recette](../../worker/semantic/evaluation.md#obj-005-d--validation-puis-confirmation-sur-des-copies-inédites).
  - Revue A0 sur main — `662980b`. Suite worker et sémantique de 73 succès, y compris les encodeurs ONNX et le témoin PyTorch (`Integration-1799e1cd-41a5-4682-866a-89078ef60571.log`). Le rejeu des deux lots restitue les cosinus et bilans (`Recette-f828f2af-41d4-4834-92f0-c7a49e318dde.log`, `Recette-00839252-61f5-4140-98b9-9345e142a92f.log`). V1 vérifiée à 92/161. La recette U08.1 garde sa session. Réservation libérée.
  - Diagnostic OBJ-005-E sur main — `b98a372`. Deux nouvelles paires de formulations comparées sur 52 vues de calibration puis 44 vues déjà connues. Les deux vues côtières gardent uniquement « plage » et les trois faux positifs « plage » du témoin persistent. Les seuils restent écartés. Le compteur V1 reste à 92/161. La suite worker et sémantique passe 74 tests, encodeurs ONNX et témoin PyTorch compris (`Integration-d01c4800-d1d5-4933-b874-eb3b68034320.log`). Le rejeu CPU sur main et la recette ciblée donnent le même SHA-256 de rapport (`Recette-5edd41ce-a99f-4c49-a328-994029e10db5.log`). Reprendre avec des scènes mixtes de sites distincts et des témoins d’eau sans plage. La recette U08.1 garde sa session. Copies isolées vérifiées, réservation libérée. [Mesures et point de reprise](../../worker/semantic/evaluation.md#obj-005-e--rivage-et-relief-lointain)

### OBJ-006

- [ ] **Générer des mots-clés** · A6 · P1 · L · TODO
  - Prérequis — [OBJ-003](#obj-003), [OBJ-004](#obj-004), [OBJ-005](#obj-005)
  - Références — [REQ-OBJ-003](../requirements/05-object-recognition/automatic-tagging.md) · [ADR-0009](../adr/0009-object-detection.md)
  - Résultat attendu — Les principaux objets et scènes reconnus avec un score suffisant complètent les tags importés et personnels par des mots-clés français. Les libellés sont dédupliqués par photo et restent reliés à leur provenance. Les personnes confirmées restent reliées à leurs identifiants et se combinent aux tags dans la recherche.
  - Approche — Classer les objets principaux et les scènes validées. Conserver les régions et les identifiants des catégories. Évaluer les recadrages sélectifs en P2.
  - Preuve — À renseigner.

### OBJ-007

- [ ] **Corriger une classification** · A6 · P1 · M · TODO
  - Prérequis — [OBJ-006](#obj-006)
  - Références — [REQ-OBJ-003](../requirements/05-object-recognition/automatic-tagging.md) · [ADR-0009](../adr/0009-object-detection.md), [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Un rejet persiste après nouvelle analyse et un mot-clé manuel identique reste intact.
  - Preuve — À renseigner.

### OBJ-008

- [ ] **Décrire la scène en français par IA locale** · A6 · P1 · L · TODO
  - Prérequis — [AI-008](#ai-008), [CAT-007](#cat-007), [QA-001](#qa-001), [OBJ-007](#obj-007)
  - Références — [REQ-OBJ-004](../requirements/05-object-recognition/scene-description.md) · [ADR-0035](../adr/0035-scene-descriptions-in-search.md)
  - Résultat attendu — Qualifier un modèle de description sur des aperçus annotés, puis intégrer le module local dans `worker/captions`. Décrire les sujets, le décor et les détails observables au-delà des tags. Publier une description active versionnée, avec provenance, abstention et reprise ciblée. Conserver corrections et rejets. Garder la phrase assemblée à partir des catégories fiables comme repli et témoin.
  - Preuve — `6f790a5` et `d02ac9f`. Sur sept images isolées, SmolVLM produit zéro phrase française fidèle. Avec deux consignes Qwen2-VL-2B produit deux phrases strictement utilisables sur sept pour chacune et projette plus de 24 h pour 60 000 photos. Reprendre avec un candidat qui satisfait la qualité et le débit. [Mesures](../../worker/captions/qualification-qwen.md)
  - Qualification complémentaire — `7f12464` et `092ac4a`, BLIP puis Marian produisent quatre phrases françaises utilisables sur sept et couvrent deux détails attendus sur quatorze, en 0,378 s par photo sur RTX 3090 sous WSL2. Reprendre sur la fidélité des phrases avant activation. [Rapport](../../worker/captions/qualification-blip-marian.md)
  - Critère de sortie — Sur copies annotées indépendantes, vérifier fidélité, couverture, français, coût et au moins un détail utile absent des tags. Vérifier l’indexation FTS5 de la description active, la priorité durable d’une correction et l’abstention. Les preuves synthétiques qualifient le raccordement. La validation du module exige aussi une inférence réelle.

<a id="lot-geo"></a>

## Géographie

A7 · `crates/geo/` · [Tableau de bord](#tableau-de-bord)

### GEO-001

- [x] **Normaliser les coordonnées GPS** · A7 · P1 · M · DONE
  - Prérequis — [IDX-005](#idx-005)
  - Références — [REQ-GEO-001](../requirements/06-geolocation/gps-extraction.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Les hémisphères et bornes sont respectés, une absence ne devient jamais une position fictive.
  - Preuve — `04feda9` valide les bornes DMS avant l’arrondi, conserve les signes d’hémisphère, accepte un zéro sur un axe et traite `(0, 0)` comme une absence. Le chemin ExifTool appelle déjà le normaliseur et conserve les valeurs brutes ainsi que leur provenance. Dans le test de l’application, la photo synthétique importée sans GPS reste recherchable par son mot-clé.
  - Rejeu — Sur main, 51 tests Rust du module GPS et de l’indexeur réussis, avec le test HEIC ignoré par défaut. Les trois cas du test EXIF `gps_import` et le test Tauri `personal_tags_update_both_searches_and_preserve_imported_keywords` réussissent. Journaux `Integration-04d83d09-8948-4112-87ad-1ffd63ef7491.log`, `Recette-811d4efb-0ad1-4fa8-94f5-82f50ab4c94a.log` et `Recette-7036ae00-299b-4fd3-84ce-6a5bf7db88da.log` sous `target/plan-unique/controles`. Données synthétiques, aucun original utilisé. Reprendre par les lots de géocodage aval.

### GEO-002

- [x] **Importer GeoNames localement** · A7 · P1 · M · DONE
  - Prérequis — [ARCH-010](#arch-010), [SEC-005](#sec-005)
  - Références — [REQ-GEO-002](../requirements/06-geolocation/offline-reverse-geocoding.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Une base versionnée avec attribution est consultable sans réseau.
  - Preuve — `d4814b3`, CI `030f81a`. Deux tests Rust, format et Clippy strict validés. Import et réouverture d’une base synthétique versionnée et attribuée et création exclusive dans l’espace applicatif.

### GEO-003

- [x] **Importer les limites administratives** · A7 · P1 · M · DONE
  - Prérequis — [GEO-002](#geo-002)
  - Références — [REQ-GEO-002](../requirements/06-geolocation/offline-reverse-geocoding.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — La provenance et la licence des polygones de pays et régions sont enregistrées.
  - Preuve — `da6ea76`. Quatre tests Rust, format et Clippy strict validés. Import ADM0 et ADM1 au format geoBoundaries à partir de couches synthétiques, réouverture hors ligne des géométries et crédits, rejet d’une licence manquante, d’un niveau incohérent et d’un anneau ouvert. Écriture exclusive en espace applicatif, avec contrôle du refus d’écrasement.

### GEO-004

- [x] **Construire l’index spatial** · A7 · P1 · M · DONE
  - Prérequis — [GEO-003](#geo-003), [CAT-004](#cat-004)
  - Références — [REQ-GEO-002](../requirements/06-geolocation/offline-reverse-geocoding.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — L’index permet les requêtes de proximité et d’inclusion sans parcourir toute la base.
  - Preuve — `bdcd0b1`. Cinq tests Rust, format et Clippy strict validés. Deux index R-tree en mémoire filtrent localités et enveloppes polygonales. Les plans de requête SQLite utilisent les quatre contraintes spatiales, y compris pour les recherches de part et d’autre de l’antiméridien. Les vérifications géométriques exactes relèvent de GEO-005 et GEO-007.

### GEO-005

- [ ] **Géocoder hors connexion** · A7 · P1 · L · TODO
  - Prérequis — [GEO-001](#geo-001), [GEO-004](#geo-004)
  - Références — [REQ-GEO-002](../requirements/06-geolocation/offline-reverse-geocoding.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — La localité proche est distinguée de la région administrative et les cas indéterminés restent explicites.
  - Preuve — À renseigner.

### GEO-006

- [ ] **Filtrer par pays, région et ville** · A7 · P1 · M · TODO
  - Prérequis — [GEO-005](#geo-005)
  - Références — [REQ-GEO-003](../requirements/06-geolocation/geographic-search.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Un lieu résolu filtre les photos sans dépendre de l’orthographe de son libellé.
  - Preuve — À renseigner.

### GEO-007

- [ ] **Rechercher dans un rayon** · A7 · P1 · M · TODO
  - Prérequis — [GEO-004](#geo-004), [GEO-001](#geo-001)
  - Références — [REQ-GEO-003](../requirements/06-geolocation/geographic-search.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Un cas à 20 km de Bordeaux est vérifié de part et d’autre du rayon.
  - Preuve — À renseigner.

### GEO-008

- [ ] **Corriger un lieu à la main** · A7 · P1 · M · TODO
  - Prérequis — [GEO-005](#geo-005)
  - Références — [REQ-GEO-005](../requirements/06-geolocation/manual-geolocation.md) · [ADR-0010](../adr/0010-local-geocoding.md), [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Une correction est prioritaire et révocable, les coordonnées EXIF restent disponibles.
  - Preuve — À renseigner.

### GEO-009

- [ ] **Fournir le fond de carte et les groupes locaux** · A7 · P1 · L · TODO
  - Prérequis — [GEO-006](#geo-006), [GEO-007](#geo-007), [GEO-008](#geo-008)
  - Références — [REQ-GEO-004](../requirements/06-geolocation/map-navigation.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Une fenêtre géographique renvoie les groupes visibles et reste exploitable hors connexion.
  - Preuve — À renseigner.

### GEO-010

- [ ] **Vérifier le coût du géocodage** · A7 · P1 · M · TODO
  - Prérequis — [GEO-009](#geo-009), [QA-001](#qa-001)
  - Références — [REQ-NFR-008](../requirements/11-non-functional/operating-costs.md), [REQ-GEO-002](../requirements/06-geolocation/offline-reverse-geocoding.md), [REQ-NFR-003](../requirements/11-non-functional/privacy.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Un lot de 60 000 positions est traité sans API ni frais de service, avec relevé des appels sortants.
  - Preuve — À renseigner.

<a id="lot-ann"></a>

## Annotations

A9 · `crates/annotations/` · [Tableau de bord](#tableau-de-bord)

### ANN-001

- [x] **Enregistrer titres et descriptions** · A9 · P1 · M · DONE
  - Prérequis — [CAT-004](#cat-004)
  - Références — [REQ-ANN-001](../requirements/07-annotations/manual-annotations.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Une modification survit au redémarrage et n’écrase pas la valeur importée.
  - Preuve — Le [dépôt d’annotations](../../crates/catalog/src/annotations.rs) refuse une révision périmée. Une édition de titre et de description conserve les accents, retours à la ligne et données importées lors de la réouverture d’un catalogue dont la source est fictive et hors ligne.

### ANN-002

- [x] **Gérer les mots-clés** · A9 · P1 · M · DONE
  - Prérequis — [ANN-001](#ann-001), [CAT-006](#cat-006)
  - Références — [REQ-ANN-002](../requirements/07-annotations/tags.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Ajouter puis retirer un mot-clé modifie la recherche sans doublon.
  - Preuve — Le [dépôt de mots-clés](../../crates/catalog/src/keywords.rs) vérifie la révision, déduplique la casse et les espaces et met à jour FTS5 à chaque ajout ou retrait. Les tests couvrent le réimport, les suggestions et les exclusions sans modification des métadonnées. SRC-006 exploitera la vue effective des libellés importés.

### ANN-003

- [x] **Gérer les notes et favoris** · A9 · P1 · M · DONE
  - Prérequis — [CAT-004](#cat-004)
  - Références — [REQ-ANN-003](../requirements/07-annotations/ratings-and-favorites.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Les notes de 0 à 5 et les favoris sont indépendants et filtrables.
  - Preuve — Le [dépôt de préférences](../../crates/catalog/src/preferences.rs) conserve le zéro comme note, refuse les valeurs hors plage et applique les favoris indépendamment. Les tests Windows vérifient le conflit de révision et le filtre combiné paginé.

### ANN-004

- [x] **Composer les albums** · A9 · P1 · M · DONE
  - Prérequis — [CAT-004](#cat-004)
  - Références — [REQ-ANN-004](../requirements/07-annotations/albums.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Retirer un élément d’un album ne le retire ni de la photothèque ni des autres albums.
  - Preuve — Commit `e19a6d0`. Les 20 tests Rust du catalogue passent sous Windows. Un catalogue synthétique vérifie l’ajout idempotent, l’appartenance à plusieurs albums, la conservation de cette appartenance après un déplacement reconnu et la préservation des fiches et des annotations après un retrait. Les écritures ciblent exclusivement SQLite dans l’espace applicatif.

### ANN-005

- [x] **Éditer une sélection** · A9 · P1 · L · DONE
  - Prérequis — [ANN-002](#ann-002), [ANN-003](#ann-003), [ANN-004](#ann-004)
  - Références — [REQ-ANN-005](../requirements/07-annotations/batch-editing.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Seuls les champs choisis sont appliqués et une erreur annule le lot.
  - Preuve — `6d9cdb7`. 25 tests Rust, cinq tests Python, format et Clippy strict validés. Récapitulatif sur plusieurs pages, annulation et retour arrière sur conflit de révision dans le catalogue synthétique.

### ANN-006

- [x] **Annoter une zone et corriger une date** · A9 · P1 · M · DONE
  - Prérequis — [ANN-001](#ann-001)
  - Références — [REQ-ANN-001](../requirements/07-annotations/manual-annotations.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Les zones restent alignées au zoom et une date corrigée est réversible.
  - Preuve — `59fd96a`. 29 tests Rust, cinq tests de schéma, 22 tests Node et build frontend validés. Chromium vérifie la superposition au repos, après zoom et déplacement sur une image synthétique. Le catalogue refuse une date impossible, rétablit la valeur extraite et conserve les notes de zone d’un contenu inchangé. Le raccordement des commandes d’édition et des filtres de dates relève d’INT-008 et INT-004.

### ANN-007

- [x] **Conserver les annotations au réimport** · A9 · P1 · L · DONE
  - Prérequis — [ANN-005](#ann-005), [ANN-006](#ann-006), [CAT-005](#cat-005)
  - Références — [REQ-ANN-001](../requirements/07-annotations/manual-annotations.md), [REQ-CAT-002](../requirements/02-catalog/photo-lifecycle.md), [REQ-ANN-002](../requirements/07-annotations/tags.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Un déplacement reconnu ou une nouvelle analyse conserve toutes les valeurs manuelles.
  - Preuve — `0a44d04`. 30 tests Rust, cinq tests de schéma, format et Clippy strict validés. Un déplacement reconnu, une nouvelle extraction et une analyse versionnée préservent les corrections, notes de zone, albums et identités. L’exclusion d’un mot-clé importé survit au réimport et reste effective dans FTS5, tandis que le texte importé reste en base.

### ANN-008

- [x] **Exporter JSON, CSV et XMP** · A9 · P1 · M · DONE
  - Prérequis — [ANN-007](#ann-007), [SEC-005](#sec-005)
  - Références — [REQ-ANN-006](../requirements/07-annotations/annotation-export.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Les trois formats préservent les caractères accentués et sont créés uniquement hors sources.
  - Preuve — `6810f3d`. 31 tests Rust, format et Clippy strict validés. JSON avec régions et provenances, CSV UTF-8 avec accents, guillemets et retours à la ligne, XMP échappé avec champs omis signalés. Homonymes séparés, refus d’écrasement et préservation de la source synthétique vérifiés. INT-011 raccorde l’action dans l’application.

<a id="lot-int"></a>

## Intégration

A0 · `src-tauri/ et raccordements dans src/` · [Tableau de bord](#tableau-de-bord)

### INT-001

- [ ] **Relier le catalogue à l’import** · A0 · P0 · L · TODO
  - Prérequis — [IDX-008](#idx-008), [IDX-009](#idx-009), [IDX-013](#idx-013), [IDX-014](#idx-014), [UI-009](#ui-009), [UI-010](#ui-010)
  - Références — [REQ-IDX-004](../requirements/01-indexing/incremental-indexing.md), [REQ-UI-007](../requirements/08-user-interface/indexing-dashboard.md), [REQ-UI-008](../requirements/08-user-interface/settings.md), [REQ-PRD-004](../requirements/00-product/user-stories.md), [REQ-PRD-001](../requirements/00-product/product-vision.md) · [ADR-0011](../adr/0011-incremental-indexing.md), [ADR-0012](../adr/0012-network-storage.md)
  - Résultat attendu — L’import manuel et l’actualisation automatique appliquent les dossiers et formats sélectionnés. Les premières fiches apparaissent avant la fin, le travail peut être repris et la galerie reflète les publications de l’index. Les originaux et leurs dossiers restent en lecture seule.
  - Recette prioritaire — Sur deux dossiers synthétiques contenant plusieurs formats, sélectionner un dossier et un format. Vérifier que seules les fiches du périmètre choisi sont créées, que les réglages persistent après redémarrage et que les noms, contenus, dates et permissions des fichiers sources sont préservés.
  - Recette d’actualisation — Dans un dossier de copies, effectuer une modification externe pendant l’exécution, puis une autre application fermée. Comparer le manifeste attendu avec celui relevé après le passage de Photo Finder pour isoler les changements dus à la recette. Vérifier le rattrapage au redémarrage, la mise à jour de la galerie et l’exclusion des branches non sélectionnées.
  - Preuve — À renseigner.

### INT-002

- [ ] **Alimenter la galerie et la visionneuse** · A0 · P1 · M · TODO
  - Prérequis — [INT-001](#int-001), [UI-006](#ui-006)
  - Références — [REQ-UI-002](../requirements/08-user-interface/photo-gallery.md), [REQ-UI-003](../requirements/08-user-interface/photo-viewer.md), [REQ-API-001](../requirements/12-interfaces/frontend-backend-contract.md) · [ADR-0013](../adr/0013-thumbnail-cache.md)
  - Résultat attendu — Les miniatures consultables hors ligne se distinguent des originaux disponibles.
  - Preuve — À renseigner.

### INT-003

- [ ] **Raccorder les traitements IA** · A0 · P1 · L · TODO
  - Prérequis — [INT-001](#int-001), [AI-009](#ai-009), [AI-010](#ai-010), [AI-011](#ai-011), [SRC-002](#src-002), [FAC-004](#fac-004), [OBJ-003](#obj-003)
  - Références — [REQ-AI-001](../requirements/09-ai-engine/inference-pipeline.md), [REQ-UI-007](../requirements/08-user-interface/indexing-dashboard.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md), [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Les travaux persistants alimentent les trois analyses sans recalcul des résultats valides. Réutiliser les sessions entre deux aperçus et mesurer la latence pendant le traitement de fond.
  - Preuve — À renseigner.

### INT-004

- [ ] **Brancher la recherche unifiée** · A0 · P1 · L · TODO
  - Prérequis — [INT-003](#int-003), [UI-008](#ui-008), [SRC-011](#src-011), [SRC-012](#src-012), [FAC-007](#fac-007), [GEO-008](#geo-008), [OBJ-006](#obj-006), [ANN-002](#ann-002), [GEO-006](#geo-006), [GEO-007](#geo-007), [INT-015](#int-015)
  - Références — [REQ-SRC-001](../requirements/03-search/natural-language-search.md), [REQ-API-004](../requirements/12-interfaces/search-contract.md), [REQ-PRD-004](../requirements/00-product/user-stories.md), [REQ-UI-004](../requirements/08-user-interface/search-interface.md), [REQ-SRC-004](../requirements/03-search/combined-filters.md) · [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Une recherche combine tags, personnes confirmées, lieu, date et phrase libre. Dans la galerie, retrouver une paraphrase d’un détail présent uniquement dans la description IA. Vérifier le retrait des filtres, les homonymes, les témoins exclus et le fonctionnement avec un index partiel.
  - Preuve — À renseigner.

### INT-005

- [ ] **Finaliser la vue Personnes** · A0 · P0 · M · TODO
  - Prérequis — [INT-004](#int-004), [FAC-010](#fac-010), [INT-002](#int-002)
  - Références — [REQ-UI-005](../requirements/08-user-interface/people-browser.md), [REQ-UI-003](../requirements/08-user-interface/photo-viewer.md), [REQ-FAC-004](../requirements/04-face-recognition/person-management.md), [REQ-PRD-004](../requirements/00-product/user-stories.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — « Analyser la photo » détecte les visages de la fiche active et les rapproche des personnes connues. Dans « Personnes », l’utilisateur peut créer une personne nommée sans visage associé. Depuis les visages inconnus, il peut sélectionner un ou plusieurs visages et les attribuer à une personne existante ou créer une personne et les lui attribuer. Il voit les zones et la cible avant confirmation. Il peut aussi confirmer, rejeter ou réattribuer des associations automatiques. Chaque action ne porte que sur les visages sélectionnés. Si deux fiches désignent la même personne, il peut les sélectionner, prévisualiser leur fusion et choisir l’identité à conserver.
  - Recette — Créer une personne sans visage, puis attribuer à cette personne un visage inconnu. Attribuer un autre visage inconnu à une personne existante, puis créer une nouvelle personne depuis un visage inconnu et lui donner un nom. Vérifier la sélection de plusieurs visages, la confirmation explicite, l’annulation, les autres visages présents sur les mêmes photos, la mise à jour des groupes et la persistance après redémarrage. Rejouer l’analyse et vérifier que les associations confirmées sont conservées et que les originaux restent intacts.
  - Preuve — À renseigner.

### INT-006

- [ ] **Finaliser la vue Objets** · A0 · P1 · M · TODO
  - Prérequis — [INT-004](#int-004), [OBJ-007](#obj-007), [INT-002](#int-002)
  - Références — [REQ-OBJ-003](../requirements/05-object-recognition/automatic-tagging.md), [REQ-OBJ-001](../requirements/05-object-recognition/object-detection.md), [REQ-UI-003](../requirements/08-user-interface/photo-viewer.md), [REQ-ANN-002](../requirements/07-annotations/tags.md) · [ADR-0009](../adr/0009-object-detection.md)
  - Résultat attendu — Le volet de la photo analysée affiche les mots-clés ajoutés automatiquement pour ses objets et scènes principaux. L’utilisateur peut corriger ou rejeter une suggestion et ajouter ses propres mots-clés à la même fiche. Une catégorie ouvre les photos associées.
  - Recette — Analyser une photo de test avec plusieurs catégories, ajouter un mot-clé manuel puis relancer l’analyse. Vérifier la déduplication et la conservation des mots-clés manuels, des rejets et du fichier source.
  - Preuve — À renseigner.

### INT-007

- [ ] **Finaliser la carte** · A0 · P1 · M · TODO
  - Prérequis — [INT-004](#int-004), [GEO-009](#geo-009), [INT-002](#int-002)
  - Références — [REQ-GEO-004](../requirements/06-geolocation/map-navigation.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Zoomer, sélectionner un groupe et corriger un lieu actualise les résultats.
  - Preuve — À renseigner.

### INT-008

- [ ] **Raccorder les annotations et albums** · A0 · P1 · L · TODO
  - Prérequis — [INT-002](#int-002), [ANN-008](#ann-008), [SEC-007](#sec-007), [SEC-008](#sec-008)
  - Références — [REQ-ANN-005](../requirements/07-annotations/batch-editing.md), [REQ-ANN-006](../requirements/07-annotations/annotation-export.md), [REQ-ANN-001](../requirements/07-annotations/manual-annotations.md), [REQ-PRD-004](../requirements/00-product/user-stories.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Les éditions multiples et exports fonctionnent depuis une sélection de galerie.
  - Preuve — À renseigner.

### INT-009

- [ ] **Finaliser la chronologie** · A0 · P1 · M · TODO
  - Prérequis — [INT-008](#int-008)
  - Références — [REQ-UI-006](../requirements/08-user-interface/timeline.md) · [ADR-0014](../adr/0014-non-destructive-annotations.md), [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Le parcours année, mois, jour respecte les dates corrigées et isole les dates inconnues.
  - Preuve — À renseigner.

### INT-010

- [ ] **Afficher les doublons en lecture seule** · A0 · P1 · L · TODO
  - Prérequis — [INT-002](#int-002), [SEC-009](#sec-009), [SEC-010](#sec-010)
  - Références — [REQ-IDX-006](../requirements/01-indexing/duplicate-detection.md) · [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Chaque occurrence affiche son emplacement sans commande de suppression physique.
  - Preuve — À renseigner.

### INT-011

- [ ] **Finaliser les raccourcis et le focus** · A0 · P1 · L · TODO
  - Prérequis — [INT-005](#int-005), [INT-006](#int-006), [INT-007](#int-007), [INT-008](#int-008), [INT-009](#int-009), [INT-010](#int-010)
  - Références — [REQ-NFR-006](../requirements/11-non-functional/accessibility.md), [REQ-UI-003](../requirements/08-user-interface/photo-viewer.md), [REQ-UI-001](../requirements/08-user-interface/application-layout.md) · [ADR-0002](../adr/0002-rust-tauri-react.md)
  - Résultat attendu — La navigation clavier restitue le focus et ne détourne pas les saisies de texte.
  - Preuve — À renseigner.

### INT-012

- [ ] **Contrôler la cohérence intermodules** · A0 · P1 · M · TODO
  - Prérequis — [INT-011](#int-011)
  - Références — [REQ-CAT-004](../requirements/02-catalog/data-integrity.md), [REQ-PRD-002](../requirements/00-product/scope-v1.md) · [ADR-0005](../adr/0005-sqlite-catalog.md), [ADR-0016](../adr/0016-model-versioning.md)
  - Résultat attendu — Après réouverture, galerie, filtres, profils et compteur d’analyses concordent.
  - Preuve — À renseigner.

### INT-013

- [ ] **Comparer les quasi-doublons en lecture seule** · A0 · P1 · L · TODO
  - Prérequis — [IDX-016](#idx-016), [SEC-009](#sec-009), [INT-010](#int-010)
  - Références — [REQ-IDX-009](../requirements/01-indexing/near-duplicate-detection.md) · [ADR-0021](../adr/0021-near-duplicates.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Une vue affiche les groupes, compare deux photos côte à côte et enregistre « pas des doublons » ou la référence. Aucune commande de suppression, de déplacement ni de corbeille n’existe.
  - Preuve — À renseigner.

### INT-014

- [x] **Rechercher dès le premier import local** · A0 · P0 · L · DONE
  - Prérequis — [IDX-011](#idx-011), [IDX-006](#idx-006), [SRC-006](#src-006), [ANN-002](#ann-002), [UI-008](#ui-008), [UI-006](#ui-006)
  - Références — [REQ-IDX-005](../requirements/01-indexing/metadata-extraction.md) · [REQ-SRC-003](../requirements/03-search/full-text-search.md)
  - Résultat attendu — Depuis une source locale vérifiée, publier les fiches par lots et interroger FTS5 depuis la galerie. Afficher la fiche sélectionnée et filtrer par mot-clé exact. Vérifier la recherche sur nom, appareil et mots-clés importés après redémarrage, sans IA. Réutiliser ce parcours dans INT-001, INT-002 et INT-004.
  - Preuve — Commandes Tauri intégrées en `a4ecdf9`. La [recette WebView2](../../src-tauri/tests/qualify-gallery-webview.ps1) en `562b679` retrouve 32 fiches pendant l’import de 61 copies. Recherche vide, ponctuation, nom, appareil, « ete », filtre exact « Été », ouverture de fiche et pagination fonctionnent après relance du processus. La recette moteur en `79006a8` contrôle les identifiants sans doublon. La sonde `b4e72b0` observe 15 ouvertures en lecture et zéro demande de mutation par le module hôte sur son JPEG synthétique. Le déploiement testé dispose du runtime ExifTool LPAC. La grille locale et la visionneuse sont raccordées. La persistance est validée dans IDX-009. INT-002 reste ouvert pour la galerie complète.
  - Rejeu A0 après U11.22 et U11.23 sur `b5cc786` — La recette moteur INT-014 importe 36 copies synthétiques et retrouve le catalogue après relance. Le premier essai sous bac à sable a signalé 36 erreurs d’import. Le rejeu hors bac à sable avec le même runtime réussit (`Recette-aab1c308-ce6b-4af9-9d13-7cd6a2ae071a.log`, `Recette-fd14c0d8-cfde-4c46-9363-d71ea9b7feef.log`). Le contrôle de réindexation de la suite indexeur confirme la conservation des annotations et des copies distinctes.

### INT-015

- [ ] **Retrouver une photo par sa description et ses objets** · A0 · P1 · L · TODO
  - Prérequis — [INT-014](#int-014), [OBJ-007](#obj-007), [OBJ-008](#obj-008), [AI-009](#ai-009), [AI-010](#ai-010), [AI-011](#ai-011), [SEC-007](#sec-007)
  - Références — [REQ-SRC-003](../requirements/03-search/full-text-search.md), [REQ-OBJ-003](../requirements/05-object-recognition/automatic-tagging.md), [REQ-OBJ-004](../requirements/05-object-recognition/scene-description.md) · [ADR-0035](../adr/0035-scene-descriptions-in-search.md)
  - Résultat attendu — Déclencher le taggage et la description de scène à l’import et sur les fiches existantes. Afficher la description active et sa provenance. Publier les résultats et le plein texte dans la même transaction et signaler à l’index sémantique les générations à remplacer. Vérifier corrections, rejets et reprise après échec. Réutiliser cette intégration dans INT-003 et INT-006.
  - Preuve — À renseigner.

<a id="lot-qa"></a>

## Validation

A10 · `qa/` · [Tableau de bord](#tableau-de-bord)

### QA-001

- [x] **Constituer le corpus de référence** · A10 · P0 · M · DONE
  - Prérequis — [ARCH-011](#arch-011), [SEC-005](#sec-005)
  - Références — [REQ-PRD-004](../requirements/00-product/user-stories.md), [REQ-NFR-004](../requirements/11-non-functional/security.md) · [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Le corpus isolé de fichiers synthétiques ou copies autorisées contient des réponses attendues, sans originaux de production.
  - Preuve — Le [corpus reproductible](../../qa/README.md) comprend trois PNG synthétiques, des données EXIF vérifiées et des réponses attendues pour les homonymes, le GPS et le NAS indisponible. Les sept tests QA passent sous Python 3.12.9.
  - Stabilisation CI — `c037318` fixe l’horodatage et les métadonnées des membres ZIP. Les sept tests QA ont été rejoués sous Python 3.12.9.

### QA-002

- [ ] **Couvrir les formats** · A10 · P0 · M · TODO
  - Prérequis — [QA-001](#qa-001), [IDX-008](#idx-008), [IDX-009](#idx-009)
  - Références — [REQ-IDX-002](../requirements/01-indexing/supported-formats.md) · [ADR-0013](../adr/0013-thumbnail-cache.md)
  - Résultat attendu — Un tableau par format indique orientation, aperçu et traitement des entrées corrompues.
  - Preuve — À renseigner.

### QA-003

- [ ] **Mesurer sur 1 000 photos** · A10 · P0 · L · TODO
  - Prérequis — [QA-002](#qa-002), [INT-012](#int-012)
  - Références — [REQ-NFR-001](../requirements/11-non-functional/performance.md), [REQ-NFR-002](../requirements/11-non-functional/scalability.md) · [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Le rapport contient les mesures SSD et NAS de trois passages avec catalogue neuf, depuis la lecture jusqu’aux résultats consultables. Il couvre décodage, miniatures, analyses d’images et de visages, détection d’objets et géocodage GPS local. Il retient la projection la plus lente pour la cible de 60 000 photos en 12 heures et demande un échantillon plus grand si des passages sont de part et d’autre du seuil. La recette intégrée mesure aussi la recherche à chaud et à froid.
  - Repli — Optimiser le goulot mesuré. Si le GPU reste limitant, comparer le matériel sur un corpus de référence indépendant uniquement. Voir le [protocole](../../qa/README.md).
  - Preuve — Mesure précoce `2649e6e` sur trois catalogues neufs, 1 000 PNG distincts sur SSD local. Premiers résultats après 6,96 à 9,68 s. Import des métadonnées terminé en 268,17 à 274,68 s. Sur ces mêmes catalogues, le processus neuf ouvre le catalogue et le lecteur en 41,14 à 46,62 ms, puis retrouve une fiche en 0,909 à 1,230 ms. Les trente recherches à chaud prennent 0,265 à 0,445 ms, avec le cache Windows en place (`9892f51`). Le NAS et les autres étapes du pipeline restent à mesurer. [Résultats et protocole](../../qa/import-metadata-1000-ssd.json)

### QA-004

- [ ] **Mesurer sur 60 000 photos** · A10 · P0 · L · TODO
  - Prérequis — [QA-003](#qa-003), [SEC-013](#sec-013)
  - Références — [REQ-NFR-001](../requirements/11-non-functional/performance.md), [REQ-NFR-007](../requirements/11-non-functional/resource-consumption.md), [REQ-NFR-002](../requirements/11-non-functional/scalability.md), [REQ-PRD-001](../requirements/00-product/product-vision.md) · [ADR-0012](../adr/0012-network-storage.md), [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Sur copies isolées, documenter débit, latence, cache et différence entre SSD et NAS.
  - Preuve — À renseigner.

### QA-005

- [ ] **Simuler 500 000 entrées** · A10 · P0 · L · TODO
  - Prérequis — [QA-004](#qa-004)
  - Références — [REQ-NFR-002](../requirements/11-non-functional/scalability.md), [REQ-UI-002](../requirements/08-user-interface/photo-gallery.md), [REQ-NFR-001](../requirements/11-non-functional/performance.md), [REQ-PRD-001](../requirements/00-product/product-vision.md) · [ADR-0005](../adr/0005-sqlite-catalog.md), [ADR-0030](../adr/0030-hybrid-photo-search.md)
  - Résultat attendu — Les mesures de pagination, mémoire et latence distinguent données simulées et photos décodées.
  - Preuve — À renseigner.

### QA-006

- [ ] **Évaluer les recherches en français** · A10 · P0 · L · TODO
  - Prérequis — [QA-001](#qa-001), [INT-004](#int-004)
  - Références — [REQ-SRC-001](../requirements/03-search/natural-language-search.md), [REQ-SRC-006](../requirements/03-search/result-ranking.md), [REQ-PRD-004](../requirements/00-product/user-stories.md), [REQ-SRC-002](../requirements/03-search/semantic-search.md) · [ADR-0007](../adr/0007-semantic-search.md), [ADR-0018](../adr/0018-natural-language-search.md)
  - Résultat attendu — Le rapport sépare précision des filtres et pertinence des dix premiers résultats. Comparer plein texte, description sémantique, proximité d’image et fusion sur des phrases annotées. Isoler les paraphrases dont le détail n’apparaît que dans la description, mesurer l’effet des corrections et vérifier l’exclusion des personnes à confirmer.
  - Preuve — À renseigner.

### QA-007

- [ ] **Mesurer les erreurs faciales** · A10 · P0 · L · TODO
  - Prérequis — [QA-001](#qa-001), [INT-005](#int-005)
  - Références — [REQ-FAC-003](../requirements/04-face-recognition/face-clustering.md), [REQ-FAC-005](../requirements/04-face-recognition/manual-corrections.md) · [ADR-0008](../adr/0008-face-recognition.md)
  - Résultat attendu — Rejouer en application le [protocole pilote](../adr/0028-face-retrieval.md#choisir-sur-mesures) des lots FAC sur un test indépendant. Mesurer précision, rappel de bout en bout, fausses propositions sur inconnus, fusions et séparations abusives avant et après correction. Distinguer latence de la fiche, premiers résultats après confirmation et durée totale. Consigner les limites et la décision sur les cibles proposées.
  - Preuve — À renseigner.

### QA-008

- [ ] **Valider la géographie** · A10 · P0 · L · TODO
  - Prérequis — [QA-001](#qa-001), [INT-007](#int-007), [GEO-010](#geo-010)
  - Références — [REQ-GEO-002](../requirements/06-geolocation/offline-reverse-geocoding.md), [REQ-GEO-003](../requirements/06-geolocation/geographic-search.md), [REQ-NFR-008](../requirements/11-non-functional/operating-costs.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Villes proches, frontières, mer, GPS invalide et correction manuelle donnent les résultats documentés.
  - Preuve — À renseigner.

### QA-009

- [ ] **Simuler une coupure SMB** · A10 · P0 · L · TODO
  - Prérequis — [QA-001](#qa-001), [INT-001](#int-001)
  - Références — [REQ-IDX-007](../requirements/01-indexing/network-storage.md), [REQ-NFR-005](../requirements/11-non-functional/reliability.md), [REQ-PRD-004](../requirements/00-product/user-stories.md) · [ADR-0012](../adr/0012-network-storage.md)
  - Résultat attendu — L’indisponibilité conserve toutes les références et la reconnexion ne crée pas de doublon.
  - Preuve — À renseigner.

### QA-010

- [ ] **Interrompre brutalement un traitement** · A10 · P0 · M · TODO
  - Prérequis — [QA-001](#qa-001), [INT-003](#int-003)
  - Références — [REQ-NFR-005](../requirements/11-non-functional/reliability.md), [REQ-CAT-004](../requirements/02-catalog/data-integrity.md), [REQ-ADM-002](../requirements/10-administration/restore.md) · [ADR-0015](../adr/0015-background-jobs.md)
  - Résultat attendu — Après redémarrage, la base reste cohérente et les lots terminés sont préservés.
  - Preuve — À renseigner.

### QA-011

- [ ] **Mesurer RAM et VRAM** · A10 · P0 · L · TODO
  - Prérequis — [QA-004](#qa-004)
  - Références — [REQ-AI-002](../requirements/09-ai-engine/gpu-management.md), [REQ-NFR-007](../requirements/11-non-functional/resource-consumption.md), [REQ-NFR-002](../requirements/11-non-functional/scalability.md), [REQ-NFR-001](../requirements/11-non-functional/performance.md), [REQ-ADM-004](../requirements/10-administration/diagnostics.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md)
  - Résultat attendu — Relever pics et retour au repos lors d’une recherche en cours d’indexation.
  - Preuve — À renseigner.

### QA-013

- [ ] **Valider l’autonomie hors ligne** · A10 · P0 · M · TODO
  - Prérequis — [INT-012](#int-012), [DIST-006](#dist-006)
  - Références — [REQ-NFR-003](../requirements/11-non-functional/privacy.md), [REQ-PRD-001](../requirements/00-product/product-vision.md), [REQ-PRD-002](../requirements/00-product/scope-v1.md) · [ADR-0001](../adr/0001-local-first.md)
  - Résultat attendu — Après préparation des modèles et cartes, toutes les fonctions locales restent utilisables sans Internet.
  - Preuve — À renseigner.

### QA-014

- [ ] **Auditer les flux réseau** · A10 · P0 · M · TODO
  - Prérequis — [QA-013](#qa-013)
  - Références — [REQ-NFR-003](../requirements/11-non-functional/privacy.md), [REQ-NFR-008](../requirements/11-non-functional/operating-costs.md), [REQ-NFR-004](../requirements/11-non-functional/security.md), [REQ-ADM-003](../requirements/10-administration/logging.md) · [ADR-0001](../adr/0001-local-first.md), [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Vérifier les flux SMB et l’installation des ressources, puis confirmer l’absence d’envoi de la photothèque privée et de ses dérivés. Si un benchmark GPU externe a lieu, identifier le corpus public ou synthétique reçu et confirmer l’absence d’accès au NAS, au catalogue et aux identifiants locaux.
  - Preuve — À renseigner.

### QA-015

- [ ] **Vérifier la couverture de la V1** · A10 · P0 · L · TODO
  - Prérequis — [QA-005](#qa-005), [QA-006](#qa-006), [QA-007](#qa-007), [QA-008](#qa-008), [QA-009](#qa-009), [QA-010](#qa-010), [QA-011](#qa-011), [SEC-011](#sec-011), [QA-014](#qa-014), [DIST-008](#dist-008), [DIST-009](#dist-009)
  - Références — [REQ-PRD-002](../requirements/00-product/scope-v1.md) · [ADR-0019](../adr/0019-windows-distribution.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Le rapport associe à chaque exigence V1 son résultat, ses preuves et les éventuels écarts bloquants.
  - Preuve — À renseigner.

<a id="lot-dist"></a>

## Sauvegarde et distribution

A11 · `crates/admin/ et packaging/` · [Tableau de bord](#tableau-de-bord)

### DIST-001

- [ ] **Sauvegarder le catalogue quotidiennement** · A11 · P0 · M · REVIEW
  - Prérequis — [CAT-008](#cat-008), [SEC-005](#sec-005)
  - Références — [REQ-ADM-001](../requirements/10-administration/backup.md), [REQ-CAT-003](../requirements/02-catalog/database-migrations.md), [REQ-UI-008](../requirements/08-user-interface/settings.md) · [ADR-0017](../adr/0017-backup-and-recovery.md)
  - Résultat attendu — Une sauvegarde cohérente inclut les corrections pendant une écriture et ne copie pas les originaux.
  - Preuve partielle — `febe3e4` sur `task/dist-001`. Archive SQLite cohérente en WAL, manifeste SHA-256, corruption et conflit de nom refusés, relance sous un nom libre et état quotidien restauré à partir d’une archive vérifiée.
  - Reprise locale — `cf27866` retrouve la dernière archive valide après relance, dans une racine applicative réservée et sous un budget explicite de lecture. L’essai écarte une archive plus récente tronquée et refuse un dossier source. Les 28 tests du catalogue, les 25 contrôles d’accès source et Clippy strict passent. Le démarrage, le déclenchement périodique et la relance depuis l’interface attendent le raccordement au catalogue et au profil applicatifs dans Tauri.

### DIST-002

- [ ] **Restaurer le catalogue** · A11 · P0 · M · TODO
  - Prérequis — [DIST-001](#dist-001)
  - Références — [REQ-ADM-002](../requirements/10-administration/restore.md), [REQ-CAT-003](../requirements/02-catalog/database-migrations.md) · [ADR-0017](../adr/0017-backup-and-recovery.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Une archive invalide laisse l’état courant intact et une restauration saine permet de reconstruire les index.
  - Preuve — À renseigner.

### DIST-003

- [ ] **Fournir journaux et diagnostics** · A11 · P0 · L · REVIEW
  - Prérequis — [ARCH-009](#arch-009), [ARCH-010](#arch-010), [SEC-005](#sec-005)
  - Références — [REQ-ADM-003](../requirements/10-administration/logging.md), [REQ-ADM-004](../requirements/10-administration/diagnostics.md), [REQ-API-005](../requirements/12-interfaces/error-handling.md) · [ADR-0001](../adr/0001-local-first.md), [ADR-0019](../adr/0019-windows-distribution.md)
  - Résultat attendu — Le bilan expose versions, état du GPU et erreurs utiles sans contenu privé ni chemin source brut.
  - Preuve partielle — `202712e`, fusionné sur `main` le 17 décembre (crate `crates/admin`, 1 test passant). Aperçu sérialisé expurgé, codes publics agrégés, UUID des sources, état du worker et segments JSONL de 5 Mio maximum. Test Windows et Clippy strict validés. Aucun chemin UNC, nom, coordonnées ni identifiant de connexion injecté ne ressort. Reste à raccorder le diagnostic réel dans Tauri et à vérifier la rotation sûre de cinq fichiers.

### DIST-004

- [ ] **Embarquer Python** · A11 · P0 · M · TODO
  - Prérequis — [AI-004](#ai-004), [AI-006](#ai-006)
  - Références — [REQ-ADM-005](../requirements/10-administration/installation.md) · [ADR-0029](../adr/0029-persistent-visual-inference.md), [ADR-0019](../adr/0019-windows-distribution.md)
  - Résultat attendu — Le processus démarre sans installation système de Python.
  - Revue A0 — Proposition `22719dc` conservée. Base et réservation vérifiées sur main propre. Le cherry-pick s’arrête avant application sur le refus de création de `.git/index.lock`. Dans le worktree, le contrôle ciblé confirme le refus avant création du paquet si les deux DLL Visual C++ manquent (`.worktrees/parallel-u11.4-f12c40246a81/target/plan-unique/controles/Cible-b84078cb-cbd2-4d4b-ad84-5626bba7f112.log`). Runtime préparé et NSIS reconstruit avec le binaire release A0 préexistant (`.worktrees/parallel-u11.4-f12c40246a81/target/plan-unique/controles/Integration-5d496bb3-53be-47cf-a982-69527eb43d3c.log`, `.worktrees/parallel-u11.4-f12c40246a81/target/plan-unique/controles/Integration-559577e9-24ec-473b-bc09-a80e42b1cb00.log`). Installation silencieuse, CPython 3.12.10 AMD64, V1 sur PATH vide, Media Foundation, YuNet/SFace CPU et manifeste stable de 1 150 fichiers vérifiés (`.worktrees/parallel-u11.4-f12c40246a81/target/plan-unique/controles/Recette-5f78b10f-9296-4750-a54f-de2c2585cb28.log`). Paquet `.worktrees/parallel-u11.4-f12c40246a81/target/a0-7daad3ca/release/bundle/nsis/Photo-Finder-x64-setup.exe`, manifeste adjacent, SHA-256 `7C6FD288469FA7E36F6C5949F8C2F2C551457A0B889EDE6F33FD9B033ECF7747`. Le test ignoré du transport Rust–Python LPAC réussit hors sandbox après un échec au lancement en sandbox (`.worktrees/parallel-u11.4-f12c40246a81/target/plan-unique/controles/Recette-59459f3d-66ab-4c01-aa5d-562284c43fae.log`, `.worktrees/parallel-u11.4-f12c40246a81/target/plan-unique/controles/Recette-fbf5b37c-e9f3-4262-928c-2453fff98905.log`). La recette instantané détecte Python avant installation (`.worktrees/parallel-u11.4-f12c40246a81/target/plan-unique/controles/Recette-ba534597-3785-4a59-96da-c22bddcad8e1.log`). Hyper-V refuse l’accès dans la session et aucune VM n’est listée lors de la vérification hors sandbox. Reprendre l’intégration avec accès Git, reconstruire la release intégrée et qualifier le paquet et la galerie sur Windows x64 sans Python système. DirectML/CUDA restent à qualifier. JPEG synthétique, worktree conservé et réservation libérée.
  - Preuve partielle — `611c39e`, release intégrée sur Windows x64 10.0.26300, paquet `target/d4release/release/bundle/nsis/Photo-Finder-x64-setup.exe`, SHA-256 `867D9F71EB4C947501619FF1C4787918AB39ED4C2253DC22A92B59977619148A`. Journaux de build `Integration-7cbac443-a318-4d7b-a4f0-e6d5248b5148.log` et d’empaquetage `Integration-d747dca0-6129-4d91-9833-dfd9b9185e69.log`. Recettes du runtime installé `Recette-94620205-9345-4925-a350-066fae64d659.log`, du transport Rust `Recette-883bed44-fc8d-44ac-92cd-e80cab515640.log` et du manifeste des 1 150 fichiers et du refus NSIS `Recette-ce46d48e-255f-4dbc-806f-2c4b0728af4d.log`. Poste de développement équipé de Python système. Aucune VM Hyper-V locale disponible. Reprendre avec une VM Windows x64 propre sans Python et exécuter le parcours galerie depuis le paquet installé.
  - Rejeu U11.4 — `8403d47` lie la recette à l’empreinte attendue. Release et paquet NSIS de main construits (`Integration-caaaccf5-2542-4c57-abae-148586326ffa.log`, `Integration-dfc1b944-1b4a-485a-b29c-009f1be41e30.log`). Paquet de reprise `target/d4release/release/bundle/nsis/Photo-Finder-x64-setup.exe`, SHA-256 `8EC189CBEBB1AE9A46D96D64C863DC763C4C1F00D50023D30AEBA7271F3848B3`. Empreinte erronée rejetée avant installation, puis installation, négociation V1 sur PATH vide, sonde YuNet sur témoin synthétique et transport Rust réussis (`Recette-e0609d87-22fc-4ab1-a214-b265d69ba730.log`, `Recette-a939f467-d50c-4971-87f6-4290fa7f07bb.log`). La liste Hyper-V locale ne retourne aucune VM. Reprendre sur Windows x64 sans Python système avec le paquet et son empreinte conservés.
  - Rejeu U11.4 — `bc6bc4d` prépare la preuve sur instantané déclaré et rejette le poste équipé de Python avant installation (`Recette-22fdce6b-2b0e-40f4-b2c4-f9f6e0d46e89.log`). Release, CPython embarqué et NSIS réussis (`Integration-3b5e92b9-00cd-4bb1-87a9-a9c64d3cf8a0.log`, `Integration-a050f423-1be8-4a52-a3ac-962e106032bf.log`, `Integration-14f89c81-8c6b-4bf5-99d4-7f080523dfea.log`). Installation, négociation V1 sur PATH vide, YuNet, transport Rust et manifeste des 1 150 fichiers vérifiés (`Recette-9f97d720-613c-49b4-9fbd-95144932944d.log`, `Recette-c8ed50c6-96e6-4ab1-9400-57e69d496d8f.log`, `Recette-04e4fa74-7f09-4af4-acb1-b5a00c29142a.log`). Paquet de reprise `target/plan-unique/u11.4-c030-release/bundle/nsis/Photo-Finder-x64-setup.exe`, SHA-256 `76AA583A02367632820209C47D77C8B7F57659596F28DF1D6D9D65426028AC51`. Hyper-V ne fournit pas de VM utilisable. Reprendre sur un instantané Windows x64 sans Python système, en exécutant ensuite le parcours galerie depuis le paquet installé.

  - Rejeu U11.4 — `c0f83fe` valide le refus d’une empreinte erronée, l’installation du paquet proposé, CPython 3.12.10 embarqué, la négociation V1 sur PATH vide et la sonde YuNet sur témoin synthétique (`Integration-441014a5-5e43-4f8b-bb51-509de0f7065a.log`). Paquet de reprise `.worktrees/parallel-u11.4-65a2b85242ca/target/u114-c3bc/release/bundle/nsis/Photo-Finder-x64-setup.exe`, SHA-256 `844087BDDCDB6019F3EF13DF49A94280AAD73452F81A7A74ABECFA3B2E95D0E4`. Le contrôle du registre détecte Python avec PATH vide et Hyper-V ne liste aucune VM (`Recette-e8544215-9a16-4852-bd88-bea00f6a8f0c.log`). Reprendre sur Windows x64 issu d’un instantané sans Python système et vérifier le lancement depuis la galerie installée. Aucun original utilisé.

  - Rejeu U11.4 — `1a95282` vérifie le transport YuNet via stdin à la construction du paquet et après installation isolée. NSIS reconstruit avec le binaire release déjà qualifié et son runtime adjacent (`Integration-92ed6a7a-8677-4cdd-bb8c-26b8e61b7c7c.log`). Empreinte erronée rejetée avant installation, puis négociation V1 sur PATH vide, JPEG synthétique via stdin et sonde faciale réussis (`Recette-fae2a869-873b-4714-98a8-19dad8139674.log`). Paquet de reprise `target/plan-unique/u114-7bd-a0/release/bundle/nsis/Photo-Finder-x64-setup.exe`, SHA-256 `76AA583A02367632820209C47D77C8B7F57659596F28DF1D6D9D65426028AC51`. Le mode instantané refuse ce poste équipé de Python (`Recette-918a7cd6-bb86-4dbb-a5eb-13e959fb64bb.log`) et Hyper-V ne liste aucune VM. Reprendre sur un instantané Windows sans Python système avec lancement depuis la galerie installée. Aucun original utilisé.

  - Rejeu U11.4 — `0c9e3b1` (`78266f9` préparé) prépare le runtime facial et construit le paquet NSIS avec un binaire release déjà disponible (`Integration-793d408f-329f-4724-8dc4-03335526ce10.log`, `Integration-b004d2e9-9d11-4b0c-91fb-d216c98f8504.log`). Après installation isolée, CPython 3.12.10 négocie V1 sur PATH vide, les trois DLL Media Foundation se chargent et YuNet traite le JPEG synthétique sur stdin (`Recette-855f6db7-1dd2-4203-8cb6-9597a8cd557b.log`). Paquet `target/plan-unique/u114-a71-a0/release/bundle/nsis/Photo-Finder-x64-setup.exe`, SHA-256 `79BD5F489196CDAB91BAC01DE811B48E545DE4B60123492D71B6BB5586914437`. Le contrôle instantané refuse le poste équipé de Python avant installation (`Recette-f1a218d6-722b-48c7-998b-d8b0a68e0309.log`). Reprendre avec une release du checkout sur un Windows x64 sans Python, puis vérifier la galerie installée et les essais matériels. Aucun original utilisé.
  - Revue A0 U11.4 — Proposition `e6aae84` conservée dans `.worktrees/parallel-u11.4-921fe5205d84`. La base `0a29b5c` est ancêtre de main et la réservation `worker/distribution` recouvre `photo-finder.nsi`, modifié par FAC-011 en `ff7de00`. Le SHA-256 du paquet préparé concorde avec le rapport et le manifeste (`CA218636D72F988BFA023D8E6A003F06D0B7E582949AE5F2A98A2F0297459749`). Reprendre depuis main, faire correspondre le manifeste aux exclusions de NSIS, reconstruire le paquet et qualifier la galerie sur un instantané Windows sans Python système. Worktree conservé, réservation libérée.

### DIST-005

- [ ] **Préparer l’installateur Windows** · A11 · P0 · L · TODO
  - Prérequis — [DIST-004](#dist-004), [DIST-003](#dist-003), [DIST-002](#dist-002), [INT-012](#int-012)
  - Références — [REQ-ADM-005](../requirements/10-administration/installation.md) · [ADR-0019](../adr/0019-windows-distribution.md)
  - Résultat attendu — Installation, mise à niveau et désinstallation préservent les sources et les données utilisateur.
  - Preuve — À renseigner.

### DIST-006

- [ ] **Préparer les modèles au premier lancement** · A11 · P0 · L · TODO
  - Prérequis — [DIST-004](#dist-004), [AI-005](#ai-005), [GEO-003](#geo-003), [AI-006](#ai-006)
  - Références — [REQ-AI-003](../requirements/09-ai-engine/model-management.md), [REQ-ADM-005](../requirements/10-administration/installation.md) · [ADR-0016](../adr/0016-model-versioning.md), [ADR-0019](../adr/0019-windows-distribution.md)
  - Résultat attendu — Une interruption peut être reprise et les ressources validées ne sont pas téléchargées à nouveau.
  - Preuve — À renseigner.

### DIST-007

- [ ] **Documenter licences et attributions** · A11 · P0 · M · PAUSED
  - Prérequis — [AI-006](#ai-006), [GEO-009](#geo-009)
  - Références — [REQ-ADM-005](../requirements/10-administration/installation.md), [REQ-AI-003](../requirements/09-ai-engine/model-management.md), [REQ-NFR-008](../requirements/11-non-functional/operating-costs.md) · [ADR-0010](../adr/0010-local-geocoding.md), [ADR-0019](../adr/0019-windows-distribution.md)
  - Reprise — Sur demande explicite de l’utilisateur uniquement. Inventaire conservé au commit `175e610` avec 39 paquets documentés sur 101. La distribution reste conditionnée à la vérification des obligations applicables.
  - Résultat attendu — Le paquet liste les bibliothèques, poids et données géographiques avec leurs conditions de redistribution.
  - Preuve — À renseigner.

### DIST-008

- [ ] **Valider une installation vierge** · A11 · P0 · L · TODO
  - Prérequis — [DIST-005](#dist-005), [DIST-006](#dist-006), [DIST-007](#dist-007), [SEC-011](#sec-011)
  - Références — [REQ-ADM-005](../requirements/10-administration/installation.md) · [ADR-0019](../adr/0019-windows-distribution.md)
  - Résultat attendu — Sur une machine Windows sans outils de développement, démarrage, import témoin et recherche aboutissent.
  - Preuve — À renseigner.

### DIST-009

- [ ] **Rédiger le guide utilisateur** · A11 · P0 · L · TODO
  - Prérequis — [INT-012](#int-012), [DIST-002](#dist-002), [DIST-006](#dist-006)
  - Références — [REQ-PRD-004](../requirements/00-product/user-stories.md), [REQ-ADM-002](../requirements/10-administration/restore.md), [REQ-ADM-005](../requirements/10-administration/installation.md) · [ADR-0017](../adr/0017-backup-and-recovery.md), [ADR-0019](../adr/0019-windows-distribution.md)
  - Résultat attendu — Le guide couvre l’import NAS, la recherche, la correction, l’export et la récupération.
  - Preuve — À renseigner.

### DIST-010

- [ ] **Préparer la première version** · A11 · P0 · M · TODO
  - Prérequis — [QA-015](#qa-015)
  - Références — [REQ-PRD-002](../requirements/00-product/scope-v1.md), [REQ-ADM-005](../requirements/10-administration/installation.md) · [ADR-0019](../adr/0019-windows-distribution.md), [ADR-0020](../adr/0020-original-files-immutability.md)
  - Résultat attendu — Les écarts bloquants sont résolus et le paquet versionné comporte empreinte, notes et preuves d’intégrité.
  - Preuve — À renseigner.

<a id="lot-v2-geo"></a>

## Localisation visuelle différée

A7 · `crates/geo/experimental/ et worker/geolocation/` · [Tableau de bord](#tableau-de-bord)

### V2-GEO-001

- [ ] **Étudier la proximité temporelle** · A7 · P2 · M · TODO
  - Prérequis — [DIST-010](#dist-010)
  - Références — [REQ-GEO-006](../requirements/06-geolocation/visual-geolocation-v2.md), [REQ-PRD-003](../requirements/00-product/scope-v2.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Une suggestion temporelle ne remplace ni GPS ni saisie humaine.
  - Preuve — À renseigner.

### V2-GEO-002

- [ ] **Comparer aux images déjà localisées** · A7 · P2 · M · TODO
  - Prérequis — [DIST-010](#dist-010)
  - Références — [REQ-GEO-006](../requirements/06-geolocation/visual-geolocation-v2.md), [REQ-PRD-003](../requirements/00-product/scope-v2.md) · [ADR-0030](../adr/0030-hybrid-photo-search.md), [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Les propositions de voisinage visuel indiquent leur provenance.
  - Preuve — À renseigner.

### V2-GEO-003

- [ ] **Évaluer GeoCLIP hors ligne** · A7 · P2 · L · TODO
  - Prérequis — [DIST-010](#dist-010)
  - Références — [REQ-GEO-006](../requirements/06-geolocation/visual-geolocation-v2.md), [REQ-PRD-003](../requirements/00-product/scope-v2.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — La précision est mesurée sur positions masquées avec coût et conditions de licence.
  - Preuve — À renseigner.

### V2-GEO-004

- [ ] **Étudier les monuments** · A7 · P2 · M · TODO
  - Prérequis — [DIST-010](#dist-010)
  - Références — [REQ-GEO-006](../requirements/06-geolocation/visual-geolocation-v2.md), [REQ-PRD-003](../requirements/00-product/scope-v2.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Le corpus distingue les lieux reconnus des cas sans repère caractéristique.
  - Preuve — À renseigner.

### V2-GEO-005

- [ ] **Combiner les indices et estimer la confiance** · A7 · P2 · L · TODO
  - Prérequis — [V2-GEO-001](#v2-geo-001), [V2-GEO-002](#v2-geo-002), [V2-GEO-003](#v2-geo-003), [V2-GEO-004](#v2-geo-004)
  - Références — [REQ-GEO-006](../requirements/06-geolocation/visual-geolocation-v2.md), [REQ-PRD-003](../requirements/00-product/scope-v2.md) · [ADR-0010](../adr/0010-local-geocoding.md)
  - Résultat attendu — Les indices contradictoires permettent l’abstention et aucune estimation ne devient un fait.
  - Preuve — À renseigner.

### V2-GEO-006

- [ ] **Faire valider les lieux estimés** · A7 · P2 · M · TODO
  - Prérequis — [V2-GEO-005](#v2-geo-005)
  - Références — [REQ-GEO-006](../requirements/06-geolocation/visual-geolocation-v2.md), [REQ-PRD-003](../requirements/00-product/scope-v2.md) · [ADR-0010](../adr/0010-local-geocoding.md), [ADR-0014](../adr/0014-non-destructive-annotations.md)
  - Résultat attendu — Accepter ou rejeter une proposition modifie seulement le catalogue et reste réversible.
  - Preuve — À renseigner.
