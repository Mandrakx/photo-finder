# Plan d’action — Association rapide et en masse des visages

Le lanceur suit [U11.1 et U11.5 à U11.11](plan-action-unique.md#solde-de-livraison). Les critères et recettes ci-dessous servent à valider ces lots.

Ce plan couvre les critères de [REQ-UI-009](../requirements/08-user-interface/face-bulk-association.md) en complément de [REQ-UI-005](../requirements/08-user-interface/people-browser.md) et [REQ-FAC-005](../requirements/04-face-recognition/manual-corrections.md). Il refond l’ergonomie de l’écran « Personnes » pour traiter en masse les visages inconnus et les propositions « À vérifier » en un minimum de clics.

## Point de départ

- [`FaceReview.tsx`](../../src/components/FaceReview.tsx) affiche les personnes connues (cases à cocher) et la vue « À vérifier » sous forme de liste texte ouvrant `PhotoViewer` visage par visage.
- [`UnknownFaceGroups.tsx`](../../src/components/UnknownFaceGroups.tsx) affiche les groupes de visages inconnus avec de petites vignettes `48×48` et une sélection cloisonnée par groupe ; les visages isolés ne sont pas sélectionnables.
- [`PhotoViewer.tsx`](../../src/components/PhotoViewer.tsx) exporte `FacePortrait` et `FacePersonEditor`, actuellement affiché en ligne sous chaque groupe sans recherche rapide.
- [`gallery.rs`](../../src-tauri/src/gallery.rs) expose déjà `assign_unknown_faces(faces: Vec<(String, String)>, choice)` pour associer un lot arbitraire de visages à une personne existante ou en créer une nouvelle, ainsi que `hide_unconfirmed_face`, `face_review_items`, `unknown_face_groups`, `rename_person`, `split_person` et `merge_people`.

## Décisions applicables

| Sujet | Règle de mise en œuvre |
|---|---|
| [ADR-0008](../adr/0008-face-recognition.md) · [ADR-0032](../adr/0032-face-identities.md) | Validation humaine obligatoire avant toute confirmation ; conservation par cadre de visage sans affecter les autres visages d’une même photo. |
| [ADR-0014](../adr/0014-non-destructive-annotations.md) · [ADR-0020](../adr/0020-original-files-immutability.md) | Écritures exclusives dans le catalogue applicatif ; les fichiers sources restent strictement en lecture seule ([REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md)). |

## Lots à réaliser

| Lot | Prérequis | Chemins à réserver | Charge indicative |
|---|---|---|---|
| FB-01 · Contrat backend lot & révision | [INT-005](implementation-plan.md#int-005) | `src-tauri/src/gallery.rs`, catalogue face review/batch, `src/face-detection.ts` | 1 j |
| FB-02 · Moteur de sélection fluide | — | `src/use-face-selection.ts` (nouveau) et tests unitaires | 1 j |
| FB-03 · Grille moderne des inconnus & aperçu | FB-02 | `src/components/UnknownFaceGroups.tsx`, `src/components/FaceCard.tsx` (nouveau), `src/components/PhotoViewer.tsx` (`FacePortrait`) | 1 j |
| FB-04 · Barre flottante & combobox unifiée | FB-01, FB-02 | `src/components/FaceBulkActionBar.tsx` (nouveau), `src/components/PersonCombobox.tsx` (nouveau) | 1 j |
| FB-05 · Rail latéral, Drag & Drop et pinceau d’identité | FB-03, FB-04 | `src/components/PeopleRail.tsx` (nouveau), `src/components/FaceReview.tsx` | 1 à 1,5 j |
| FB-06 · Refonte de la vue « À vérifier » en grille | FB-01, FB-02, FB-04 | `src/components/FaceReview.tsx`, `src/components/FaceReviewGrid.tsx` (nouveau) | 1 j |
| FB-07 · Annulation (`Ctrl+Z`), clavier et tests | FB-03 à FB-06 | Frontend (`src/`), tests Vitest/Jest et tests Rust | 1 j |
| FB-08 · Recette Windows et intégrité originaux | FB-01 à FB-07 | Recette Windows sur copies isolées et suivi | 0,5 j |

Avant le développement, A0 confirme les prérequis, le budget et l’heure de fin, réserve les chemins dans le [registre](agent-coordination.md) et attribue une branche et un worktree par lot. Les lots FB-01 et FB-02 peuvent démarrer en parallèle.

---

## TODO détaillée par lot

### FB-01 · Contrat backend pour la grille « À vérifier », le masquage en masse et l’annulation

- [ ] Enrichir le retour de `face_review_items` dans [`gallery.rs`](../../src-tauri/src/gallery.rs) pour inclure `person_id` et les coordonnées du portrait (`x`, `y`, `width`, `height`) afin d’afficher des cartes visages sans requête supplémentaire par photo.
- [ ] Ajouter une commande Tauri de masquage/rejet en masse (`hide_unconfirmed_faces` ou équivalent atomique) acceptant `Vec<(String, String)>` (`photo_id`, `face_id`) et vérifiant que seuls les visages demandés sont touchés.
- [ ] Vérifier ou ajouter le support de confirmation / réattribution / rejet en masse pour les propositions « À vérifier » en réutilisant `assign_face_selection` et la logique existante de rejet par cadre.
- [ ] Concevoir le mécanisme de retour arrière (annulation d’un lot récemment associé ou masqué) côté catalogue ou commande Tauri dédiée afin de permettre le toast « Annuler / `Ctrl+Z` » de manière atomique et idempotente.
- [ ] Mettre à jour les types partagés dans [`src/face-detection.ts`](../../src/face-detection.ts) et couvrir chaque nouvelle commande par des tests Rust unitaires dans `src-tauri` / `crates/catalog`.

### FB-02 · Moteur de sélection fluide à la souris et au clavier

- [ ] Créer un hook dédié `src/use-face-selection.ts` gérant une sélection transversale (`Set<string>` de `face_id` + map vers `photo_id` et groupe d’origine) indépendante du découpage en groupes.
- [ ] Implémenter le **pinceau de sélection (hover-drag)** : `onPointerDown` sur une carte fixe le mode (`select` si la carte n’était pas sélectionnée, `deselect` sinon) et `onPointerEnter` sur les cartes suivantes applique ce mode tant que le bouton gauche reste enfoncé ; relâcher le bouton (y compris hors grille via listener `window` `pointerup`) termine le geste proprement.
- [ ] Implémenter le **lasso rectangulaire (marquee)** : `onPointerDown` dans une zone vide du conteneur calcule le rectangle de sélection, affiche un cadre translucide, et sélectionne en temps réel toutes les cartes dont le `DOMRect` intersecte le rectangle (avec `Ctrl`/`Meta` pour cumuler).
- [ ] Supporter **clic simple** (basculer une carte), **`Shift + clic`** (sélection de plage dans l’ordre visuel global), **« Tout sélectionner »** / **« Inverser »** sur une liste de `face_id`, et **`Échap`** pour vider la sélection.
- [ ] Calculer en temps réel le résumé `{ faceCount, distinctPhotoCount }` requis par [REQ-UI-005](../requirements/08-user-interface/people-browser.md) et [REQ-UI-009](../requirements/08-user-interface/face-bulk-association.md).
- [ ] Ajouter les tests unitaires du hook couvrant pinceau (ajout/retrait), lasso, `Shift + clic`, sélection transversale groupes + isolés et compteur de photos distinctes.

### FB-03 · Grille moderne des visages inconnus et aperçu contextuel

- [ ] Créer un composant `FaceCard` avec portrait recadré haute lisibilité (`88×88` ou `96×96`, `rounded-lg`, gestion propre du chargement/placeholder), état sélectionné visuellement marqué (anneau d’accentuation + coche d’angle) et `select-none` pour éviter la sélection de texte pendant le glisser.
- [ ] Généraliser `FacePortrait` (taille configurable via `className` au lieu de `h-12 w-12` figé) sans casser son usage actuel dans [`PhotoViewer.tsx`](../../src/components/PhotoViewer.tsx).
- [ ] Refondre [`UnknownFaceGroups.tsx`](../../src/components/UnknownFaceGroups.tsx) pour brancher tous les groupes **et** la section **Visages isolés** sur le moteur de sélection global `useFaceSelection`.
- [ ] Ajouter dans l’en-tête de chaque groupe les statistiques (`N visages · M photos`) et les boutons 1-clic **« Tout sélectionner »** et **« Inverser »**.
- [ ] Ajouter l’**aperçu contextuel au survol / touche `Espace`** : popover léger affichant la photo entière (miniature/aperçu déjà chargé) avec le rectangle du visage surligné et le nom du fichier, sans quitter la grille ni perdre la sélection.

### FB-04 · Barre d’action flottante et combobox « Rechercher ou créer »

- [ ] Créer `PersonCombobox` : champ de saisie unique filtrant instantanément la liste des personnes connues (insensible à la casse et aux accents, affichage du portrait pour distinguer les homonymes), navigation aux flèches `↑`/`↓` + `Entrée`, et option dynamique **« + Créer "<saisie>" et associer »** en fin de liste ou par défaut si aucune correspondance exacte.
- [ ] Créer `FaceBulkActionBar` en position flottante fixe en bas de l’écran (`sticky` / `fixed` avec élévation et fond translucide) apparaissant dès `faceCount > 0` sans provoquer de saut de mise en page.
- [ ] Afficher dans la barre :
  - le récapitulatif explicite `N visage(s) · M photo(s) distincte(s)` ;
  - les **pastilles 1-clic des personnes récemment associées** (4 à 6 dernières personnes de la session avec avatar) ;
  - la `PersonCombobox` (focus automatique possible via `Entrée`) ;
  - le bouton **« Masquer / Ignorer »** en masse ;
  - le bouton **« Effacer la sélection »** (`Échap`).
- [ ] Gérer proprement les états en cours (`saving`), erreurs réseau/catalogue (`role="alert"`) et désactivation pendant l’enregistrement pour éviter les doubles soumissions.

### FB-05 · Rail latéral fixe des personnes, glisser-déposer et pinceau d’identité

- [ ] Créer `PeopleRail` en colonne latérale fixe à gauche de [`FaceReview.tsx`](../../src/components/FaceReview.tsx) avec champ de filtre instantané, avatars lisibles, compteurs et bouton **« + Nouvelle personne »** (répondant aussi au critère de création sans visage préalable de [REQ-UI-005](../requirements/08-user-interface/people-browser.md)).
- [ ] Conserver dans ce rail (ou en barre contextuelle dédiée) les actions existantes sur les personnes sélectionnées : renommer, scinder, fusionner (avec aperçu) et voir les photos / photos communes.
- [ ] Ajouter le **glisser-déposer (Drag & Drop)** :
  - permettre de glisser la sélection courante (badge « N visages ») ou l’en-tête d’un groupe entier vers n’importe quelle personne du rail ;
  - surligner clairement la cible au survol (`drop target`) et afficher le récapitulatif avant/lors de la confirmation ;
  - prévoir une zone de dépôt **« + Nouvelle personne »** ouvrant directement la saisie du nom pour créer et associer le lot déposé.
- [ ] Implémenter le mode **« Pinceau d’identité »** :
  - bouton « Épingler pour attribution rapide » sur une personne du rail ;
  - un bandeau indique la personne active ; les visages cliqués ou balayés sont pré-marqués avec un badge de cette personne ;
  - un bouton explicite **« Confirmer (N visages · M photos → <Nom>) »** (ou `Entrée`) valide tout le lot d’un coup, et `Échap` quitte le mode sans rien enregistrer.

### FB-06 · Refonte de la vue « À vérifier » en grille visuelle de masse

- [ ] Remplacer la liste texte de « À vérifier » dans [`FaceReview.tsx`](../../src/components/FaceReview.tsx) par un composant `FaceReviewGrid` regroupant les propositions par personne suggérée.
- [ ] Afficher chaque proposition sous forme de `FaceCard` (portrait du visage proposé, nom du fichier, bouton discret pour ouvrir dans `PhotoViewer` si besoin).
- [ ] Brancher la grille sur `useFaceSelection` et `FaceBulkActionBar` pour permettre :
  - **« Tout confirmer (N) »** en un clic sur un groupe de propositions ;
  - sélection par clic/pinceau/lasso pour **confirmer**, **rejeter** ou **réattribuer** un sous-ensemble en masse ;
  - maintien de l’actualisation temps réel sur l’événement `face_match_published` sans effacer une sélection active de l’utilisateur.

### FB-07 · Toast d’annulation (`Ctrl+Z`), accessibilité et couverture de tests

- [ ] Mettre en place une pile d’annulation de session et un **toast flottant** (durée ~8 s, bouton « Annuler » + raccourci `Ctrl+Z`) après chaque association ou masquage en masse.
- [ ] Préserver la position de défilement de la grille lors du retrait des visages fraîchement associés (mise à jour optimiste ou réconciliation douce au rafraîchissement).
- [ ] Vérifier l’accessibilité clavier complète (`Tab`, `Espace`, `Entrée`, `Échap`, `aria-selected`, `aria-live="polite"` sur les compteurs et toasts) conformément à [REQ-NFR-006](../requirements/11-non-functional/accessibility.md).
- [ ] Écrire les tests frontend couvrant : sélection pinceau/lasso, sélection transversale (groupes + isolés), création + association depuis la combobox, pastilles récentes, drag & drop vers le rail, pinceau d’identité, confirmation/rejet en masse dans « À vérifier » et annulation `Ctrl+Z`.

### FB-08 · Recette Windows et contrôle d’intégrité des originaux

- [ ] Sur un profil de recette Windows avec des copies isolées contenant plusieurs personnes, groupes d’inconnus, visages isolés et propositions « À vérifier » :
  - [ ] Sélectionner 10+ visages par balayage à la souris et les associer en 1 clic via une pastille récente, puis vérifier la persistance après redémarrage.
  - [ ] Sélectionner des visages répartis entre un groupe et les visages isolés, créer une nouvelle personne depuis la combobox avec `Entrée` et vérifier que seuls ces visages sont associés.
  - [ ] Glisser-déposer un lot sur une personne du rail latéral, puis tester `Ctrl+Z` / « Annuler » et vérifier le retour exact à l’état précédent.
  - [ ] Tester le mode « Pinceau d’identité » et vérifier qu’aucune association n’est persistée avant la confirmation explicite.
  - [ ] Confirmer en masse puis rejeter/réattribuer une sélection dans « À vérifier » sans ouvrir la visionneuse, puis ouvrir un cas ambigu dans `PhotoViewer`.
- [ ] Contrôler le manifeste des fichiers sources avant et après le parcours complet (noms, tailles, dates, empreintes SHA-256) pour attester la conformité absolue à [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) et [ADR-0020](../adr/0020-original-files-immutability.md).
