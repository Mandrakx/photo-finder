# Plan d’implémentation — Amélioration du Look & Feel

Le lanceur suit [U11.24 à U11.28 et U11.19](plan-action-unique.md#solde-de-livraison). Les critères et recettes ci-dessous servent à valider ces lots.

**Suivi après intégration.** Les lots P0 à P3 ont été intégrés à `main` le 18 décembre 2026 (`ecf1e2d` à `3f26cf1`). Leur présence dans Git ne vaut pas recette UX. Le conflit de P2 a conservé la détection des visages déjà présente dans la visionneuse. La refonte P2.2 a ensuite été appliquée à cette version (`2a77537` à `4c005cb`) : commandes en trois groupes, panneau latéral unique Métadonnées / Objets détectés / Visages et mise en évidence des zones depuis la liste. La branche `task/look-and-feel` est ainsi entièrement reprise. Voir le [plan de couverture UX](ux-coverage-plan.md), qui inclut aussi les changements récents de détection des visages et la future interface AI-011.

Plan d’action priorisé sous forme de TO-DO détaillée pour moderniser l’interface de **Photo Finder** tout en préservant l’accessibilité clavier ([REQ-NFR-006](../requirements/11-non-functional/accessibility.md)), le thème sombre ([REQ-UI-001](../requirements/08-user-interface/application-layout.md)) et l’intégrité stricte des originaux ([REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) — aucun impact sur les fichiers sources, modifications exclusivement frontend dans `src/`).

---

## Principes directeurs et contraintes non négociables

- **Accessibilité (`REQ-NFR-006`)** : conserver `:focus-visible`, les rôles ARIA, les raccourcis clavier, le support `@media (forced-colors: active)`, les cibles interactives confortables (`min-h-11` sur les contrôles principaux) et la lisibilité à **200 % de mise à l’échelle Windows**.
- **États indépendants de la couleur** : erreur, attente, désactivation, sélection et rubrique active doivent rester identifiables sans perception des couleurs (icône/coche, bordure, style de trait, graisse).
- **Respect des mouvements réduits** : toute transition ou animation de squelette doit être conditionnée à `@media (prefers-reduced-motion: no-preference)`.
- **Zéro dépendance lourde** : privilégier les variables CSS, Tailwind et des icônes SVG inline minimalistes (`aria-hidden="true"`).

---

## Vue d’ensemble des priorités

| Priorité | Lot | Objectif | Dépendances |
|---|---|---|---|
| **P0** | Socle visuel & correctifs | Palette photo neutre, variantes de boutons, harmonisation des contrôles natifs et correction des bugs CSS | Aucune |
| **P1** | Navigation, recherche, dossiers & galerie | Sidebar structurée, toolbar compacte, barre d’en-tête de galerie unifiée, tuiles photo épurées et arborescence des dossiers en split-view | P0 (et fusion de `task/int-014-dossiers` pour P1.6) |
| **P2** | Panneau de détails & visionneuse | Fiche photo structurée avec tags en pilules, visionneuse équilibrée et panneau latéral unifié Métadonnées / Objets | P0 |
| **P3** | Indexation, paramètres & finitions | Cartes de réglages et de tâches cohérentes, polissage final et recette complète | P0 |

---

## P0 — Socle visuel, design tokens et correctifs immédiats

### P0.1 · Refondre la palette et les niveaux de surface
- **Fichier** : `src/index.css`
- [ ] Remplacer la dominante bleu-gris par une palette sombre neutre calibrée pour la photo :
  - `--theme-canvas: #0f1115` (fond principal)
  - `--theme-surface: #171a21` (barres, panneaux, cartes)
  - `--theme-surface-elevated: #20242e` (survol, cartes imbriquées)
  - `--theme-hover: #262b36`
  - `--theme-selected: #1e334a`
  - `--theme-text: #f1f5f9` et `--theme-muted: #9aa5b4` (vérifier un contraste texte ≥ 4.5:1)
- [ ] Scinder `--theme-border` en deux niveaux :
  - `--theme-border-subtle: #2a303c` (séparateurs, conteneurs, cartes, tuiles au repos)
  - `--theme-border-strong: #4a5568` (champs de saisie et boutons interactifs)
- [ ] Ajouter les tokens d’accent et de succès :
  - `--theme-accent: #3b82f6`, `--theme-accent-hover: #2563eb`, `--theme-accent-text: #ffffff`, `--theme-focus: #93c5fd`
  - `--theme-success-surface`, `--theme-success-border`, `--theme-success-text`
- [ ] Vérifier et adapter le bloc `@media (forced-colors: active)` pour les nouvelles variables.

### P0.2 · Introduire une hiérarchie de boutons
- **Fichiers** : `src/components/ActionButton.tsx`, `src/index.css`
- [ ] Ajouter les props optionnelles `variant?: 'secondary' | 'primary' | 'ghost' | 'danger'` (défaut `'secondary'`) et `size?: 'md' | 'sm'` (défaut `'md'`) sur `ActionButton`.
- [ ] Définir les styles correspondants dans `src/index.css` :
  - `primary` : fond `--theme-accent`, texte `--theme-accent-text`, bordure assortie, survol `--theme-accent-hover`.
  - `secondary` : fond `--theme-surface`, bordure `--theme-border-strong`, survol `--theme-hover`.
  - `ghost` : fond transparent, bordure transparente, survol `--theme-hover`.
  - `danger` : bordure/texte d’avertissement discret, survol teinté `--theme-error-surface`.
- [ ] Conserver le comportement accessible existant (`aria-disabled`, `aria-busy`, bordure pointillée sur `aria-disabled="true"`).
- [ ] Appliquer les variantes aux actions clés dans l’application :
  - `primary` : `Rechercher`, `Ajouter un dossier`, `Indexer la sélection`, `Ouvrir la visionneuse`, `Enregistrer le texte`, `Analyser les objets`.
  - `ghost` : `Réinitialiser`, `Fermer`, `Ignorer`.
  - `danger` : `Retirer` (dossiers et filtres/tags le cas échéant).

### P0.3 · Harmoniser les contrôles natifs, la typographie et les transitions
- **Fichiers** : `src/index.css`, `src/components/StatusMessage.tsx`
- [ ] Ajouter `font-variant-numeric: tabular-nums` (classe utilitaire ou règle dédiée) pour tous les compteurs (`1 / N`, pourcentages de zoom, scores de confiance, quotas `Mio`, progressions d’indexation).
- [ ] Configurer `accent-color: var(--theme-accent)` pour les cases à cocher et radios.
- [ ] Styliser les barres `<progress>` (track `--theme-canvas`, bordure `--theme-border-subtle`, remplissage `--theme-accent`, hauteur régulière et coins arrondis).
- [ ] Configurer `scrollbar-color` et `scrollbar-width: thin` sur les zones défilantes (`.library-sidebar`, `.library-viewport`, `.viewer-metadata`, `.library-details`).
- [ ] Ajouter des transitions légères (`150ms ease`) sur `background-color`, `border-color`, `color` et `box-shadow` uniquement sous `@media (prefers-reduced-motion: no-preference)`.
- [ ] Ajouter une variante visuelle discrète de succès sur `.status-message[data-tone="ready"]` (ou conserver un style neutre léger + ton `success` si nécessaire) et un espacement cohérent lorsqu’un `StatusMessage` précède un autre bloc.

### P0.4 · Corriger les incohérences CSS déjà identifiées
- **Fichiers** : `src/components/IndexingDashboard.tsx`, `src/index.css`, `src/components/PersonalTags.tsx`, `src/components/PersonalText.tsx`
- [ ] Dans `src/components/IndexingDashboard.tsx`, remplacer `border` par une classe de carte utilisant `var(--theme-surface)` et `var(--theme-border-subtle)` (corrige la bordure gris clair `#e5e7eb` par défaut de Tailwind).
- [ ] Dans `src/index.css`, aligner `.viewer-metadata:focus-visible` sur `outline: 2px solid var(--theme-focus)`.
- [ ] Dans `src/components/PersonalTags.tsx` et `src/components/PersonalText.tsx`, remplacer les `<p role="alert">` / `<p role="status">` bruts par `StatusMessage` (ou une classe d’alerte inline cohérente).

---

## P1 — Navigation, recherche et galerie photo

### P1.1 · Créer un jeu minimal d’icônes SVG inline
- **Fichier** : `src/components/Icons.tsx` (nouveau)
- [ ] Créer des icônes SVG légères (`16px` / `18px`, `stroke="currentColor"`, `aria-hidden="true"`) pour :
  - Logo / marque `Photo Finder`, loupe (recherche), croix (réinitialiser / retirer), coche (sélection), panneau latéral (détails), métadonnées, détection d’objets, zoom +/−, plein écran, chevron gauche/droite/bas (déplier/replier l’arbre).
  - Rubriques de la sidebar : Photothèque, Dossiers, Favoris, Personnes, Objets, Lieux, Albums, Doublons, Chronologie, Indexation, Paramètres.

### P1.2 · Restructurer la barre latérale (Sidebar)
- **Fichiers** : `src/components/LibraryNavigation.tsx`, `src/index.css`
- [ ] Regrouper les 11 rubriques en 3 sections visuelles avec titres discrets (`text-xs uppercase tracking-wider text-[var(--theme-muted)]`) :
  - **Bibliothèque** : Photothèque, Dossiers, Favoris, Albums, Doublons
  - **Explorer** : Chronologie, Personnes, Objets, Lieux
  - **Système** (ancré en bas via `margin-top: auto`) : Indexation, Paramètres
- [ ] Ajouter une icône devant chaque libellé de rubrique.
- [ ] Remplacer le soulignement de `.library-link[aria-current="page"]` par `font-weight: 600` + fond `--theme-selected` + bordure gauche `--theme-accent` (garder un marqueur non basé sur la couleur seule).
- [ ] Adapter le mode responsive (`@media (max-width: 48rem)`) pour que le regroupement reste fluide en barre horizontale.

### P1.3 · Épurer la barre d’outils et la recherche
- **Fichiers** : `src/components/LibraryNavigation.tsx`, `src/components/SearchFilters.tsx`, `src/index.css`
- [ ] Ajouter le repère visuel de marque à côté du titre `Photo Finder`.
- [ ] Intégrer une icône loupe dans le champ de recherche principal (`#library-search-query`).
- [ ] Alléger la présentation du champ `Mot-clé exact` (champ compact clairement séparé ou bascule « Filtres avancés » / ligne secondaire si étroit) afin d’éviter le retour à la ligne brutal sur fenêtre moyenne.
- [ ] Styliser les filtres actifs dans `src/components/SearchFilters.tsx` comme des **chips/pilules** regroupées en ligne (`flex-wrap`) avec bouton `×` intégré au lieu de lignes empilées avec de gros boutons `Retirer`.

### P1.4 · Compacter l’en-tête de galerie pour maximiser la place des photos
- **Fichier** : `src/components/LibraryNavigation.tsx`
- [ ] Fusionner sur une seule barre d’en-tête de section :
  - À gauche : titre de section + compteur de résultats discret (`42 photos`, en `tabular-nums`).
  - À droite : sélecteur `Disponibilité` compact + bouton `Détails` (`aria-expanded`).
- [ ] Réserver le bandeau `StatusMessage` aux états nécessitant l’attention : recherche en cours, erreur, photothèque vide (avec lien/bouton `Ajouter un dossier`), analyse partielle, ou statut d’import.
- [ ] Encapsuler `importStatus` et le bouton `Ouvrir la photothèque` dans un conteneur espacé (`mb-4 flex flex-wrap items-center gap-3`) pour éviter tout collage entre bandeaux.

### P1.5 · Moderniser les tuiles de la grille virtualisée
- **Fichiers** : `src/components/VirtualPhotoGrid.tsx`, `src/index.css`, `src/gallery-layout.ts` (si ajustement d’espacement)
- [ ] Remplacer `ActionButton` sur `.photo-grid-tile` par un `<button type="button" className="photo-grid-tile">` dédié (conserver tous les attributs ARIA, `tabIndex`, `data-photo-index` et gestionnaires clavier/souris).
- [ ] Supprimer l’effet de double encadrement :
  - Fond `--theme-surface`, bordure fine `--theme-border-subtle`, coins arrondis (`rounded-lg`), `padding: 0.25rem` ou miniature bord à bord en haut de la carte.
  - Passer `.photo-grid-thumbnail img` en `object-fit: cover` pour un rendu galerie homogène.
- [ ] Refondre l’état sélectionné (`aria-pressed="true"`) :
  - Supprimer le soulignement du titre.
  - Afficher un anneau de sélection (`box-shadow: 0 0 0 2px var(--theme-accent)`) + un badge coche discret dans le coin supérieur de la miniature.
- [ ] Remplacer le texte `Chargement…` par un bloc squelette discret (`animate-pulse` uniquement hors `prefers-reduced-motion`).
- [ ] Afficher `Source indisponible` / `Fichier manquant` sous forme de petit badge superposé ou de pastille discrète sans écraser la miniature.
- [ ] Vérifier que les calculs de virtualisation (`ROW_STRIDE`, `TILE_GAP`, tests dans `tests/gallery-layout.test.mjs`) restent parfaitement alignés.

### P1.6 · Mettre en valeur l’arborescence des dossiers et de sélection d’indexation
- **Prérequis** : intégration sur `main` du worktree `.worktrees/int-014-dossiers` (`task/int-014-dossiers`).
- **Fichiers** : `src/components/FolderTree.tsx`, `src/index.css`
- [ ] Déplacer les règles `.folder-*` dans `@layer components` de `src/index.css`.
- [ ] Passer `.folder-workspace` en **split-view** sur écran large (`grid-template-columns: minmax(18rem, 24rem) minmax(0, 1fr)`, aligné en haut) avec carte d’arborescence défilante (`bg-[var(--theme-surface)]`, bordure `--theme-border-subtle`, `max-height: calc(100dvh - 10rem)`, `overflow: auto`) et grille des photos du dossier actif à droite ; revenir en colonne unique sous `48rem` (ou `64rem` à 200 %).
- [ ] Affiner les lignes de l’arbre :
  - Utiliser `--theme-border-subtle` pour les guides verticaux `.folder-children`.
  - Ajouter un survol doux (`--theme-hover`) sur `.folder-row` et `.folder-reveal`.
  - Remplacer `outline: 1px solid var(--theme-border)` sur `.folder-row[data-current="true"]` par fond `--theme-selected` + bordure gauche `--theme-accent` + `font-weight: 600` (cohérent avec la sidebar).
- [ ] Remplacer les caractères Unicode `▸`/`▾` de `.folder-reveal` par des icônes SVG de chevron (et une icône de dossier devant le nom) en conservant `aria-expanded` et les cibles cliquables `min-h-11`.
- [ ] Appliquer la hiérarchie des boutons : `Indexer la sélection` en `variant="primary"` et `Ajouter une racine` en `variant="secondary"`.
- [ ] Harmoniser la case à cocher tri-état `.folder-check` (`checked` et `indeterminate` / `aria-checked="mixed"`) avec `accent-color: var(--theme-accent)` et un contraste net.
- [ ] Styler `.folder-state` en badge discret avec `tabular-nums`, en distinguant visuellement *Indexation en cours…*, *Indisponible*, *Aucune photo indexée* et *N photos indexées*.
- [ ] Afficher un fil d’Ariane lisible (`racine / sous-dossier`) dans l’en-tête de `.folder-photos` et harmoniser les `<p role="status">` (*Chargement…*, *Dossier indisponible.*) avec `StatusMessage` / `.library-muted`.

---

## P2 — Panneau de détails et visionneuse plein écran

### P2.1 · Structurer et alléger le panneau de détails
- **Fichiers** : `src/components/LibraryNavigation.tsx`, `src/components/PersonalTags.tsx`, `src/components/PersonalText.tsx`, `src/index.css`
- [ ] Borner la hauteur de `.library-details` (`max-height: calc(100dvh - 6rem); overflow: auto;`) pour permettre un défilement interne propre sans couper les boutons du bas.
- [ ] Séparer visuellement les sections de la fiche (en-tête titre + statut de disponibilité, appareil, mots-clés importés, tags personnels, texte personnel, CTA `Ouvrir la visionneuse` en variante `primary`).
- [ ] Transformer les mots-clés importés et les tags personnels en **pilules (chips)** compactes :
  - Mots-clés importés : pilules cliquables `size="sm"` pour filtrer.
  - Tags personnels : pilule composite (libellé cliquable pour filtrer + bouton `×` intégré avec `aria-label="Retirer le tag personnel …"`), au lieu de deux gros boutons côte à côte.
- [ ] Améliorer le formulaire d’ajout de tag (`input` + bouton `Ajouter` alignés sur la même ligne si la largeur le permet).

### P2.2 · Épurer la visionneuse et unifier le panneau latéral
- **Fichiers** : `src/components/PhotoViewer.tsx`, `src/index.css`
- [ ] Ajouter une bordure fine (`--theme-border-subtle`) sur `.viewer-toolbar` (bas) et `.viewer-controls` (haut) et assombrir légèrement `.viewer-stage` (`#090b0e`) pour faire ressortir la photo.
- [ ] Réorganiser `.viewer-controls` en 3 groupes alignés (`justify-between`) :
  - Gauche : `Précédente` / `Suivante` + compteur `index / count` en `tabular-nums`.
  - Centre : groupe zoom `−` `100 %` `+` (avec bouton de réinitialisation `100 %` au clic quand `zoom > 1`).
  - Droite : `Plein écran` + indicateur discret d’état (`Aperçu de la miniature`, `Original indisponible`).
- [ ] **Déplacer « Objets détectés » dans le panneau latéral droit** (à la place de `.viewer-objects` dans `.viewer-controls`) :
  - Unifier le panneau droit en mode onglets/bascule `Métadonnées` | `Objets détectés` (conserver les deux boutons dans la toolbar ou basculer proprement) afin de ne jamais réduire la hauteur utile de la photo.
  - Présenter la liste des objets détectés sous forme de lignes propres (`O1`, libellé en gras, score aligné à droite en `tabular-nums`) et placer `Modèle … · Révision …` en pied de panneau discret (`text-xs library-muted`).
- [ ] Affiner les rectangles `.viewer-region` et `.viewer-object-region` (coins légèrement arrondis, étiquette plus lisible, surlignage léger au survol de l’élément correspondant dans la liste).

### P2.3 · Améliorer la lisibilité du panneau de métadonnées
- **Fichiers** : `src/components/PhotoMetadata.tsx`, `src/index.css`
- [ ] Mettre en avant les champs renseignés sous forme de liste compacte avec de petits badges de provenance (`Extraite`, `Corrigée`, `Suggérée`, `Date du fichier (secours)`).
- [ ] Regrouper les champs `Absente` dans un bloc repliable `<details><summary>Champs absents (N)</summary>…</details>` en bas de liste afin de réduire le bruit visuel tout en conservant l’exigence de distinction des valeurs absentes ([REQ-UI-003](../requirements/08-user-interface/photo-viewer.md)).

---

## P3 — Tableau de bord d’indexation, paramètres et finitions

### P3.1 · Moderniser le tableau de bord d’indexation
- **Fichier** : `src/components/IndexingDashboard.tsx`
- [ ] Présenter chaque tâche dans une carte structurée (`bg-[var(--theme-surface)] border border-[var(--theme-border-subtle)] rounded-lg p-4`) :
  - En-tête : nom de l’étape + badge d’état (En cours, En pause, Terminé, En erreur, En file d’attente).
  - Barre `<progress>` stylée en pleine largeur avec pourcentage/compteur en `tabular-nums`.
  - Ligne de métriques compacte (`réussis / total · erreurs` avec mise en évidence uniquement si `failed > 0`).
  - Action `Mettre en pause` / `Reprendre` alignée proprement.

### P3.2 · Harmoniser l’écran Paramètres
- **Fichiers** : `src/components/SourceSettings.tsx`, `src/components/ThumbnailSettings.tsx`, `src/main.tsx`
- [ ] Remplacer les bordures vives des `<fieldset>` par des cartes de réglages cohérentes (`bg-[var(--theme-surface)] border border-[var(--theme-border-subtle)] rounded-lg p-5`) avec en-tête de section propre.
- [ ] Styliser la liste des dossiers locaux en lignes distinctes (`bg-[var(--theme-canvas)]` ou séparateur `divide-y`), chemin lisible et boutons `Importer` (`secondary`) / `Retirer` (`danger`) alignés à droite.
- [ ] Présenter les cases à cocher de formats sous forme de petites tuiles cliquables (`rounded-md border px-3`) avec `accent-color`.
- [ ] Encapsuler le bloc **Moteur local** dans `src/main.tsx` dans la même carte de réglage avec un titre explicite `Moteur local`.

---

## Vérifications et critères d’acceptation

À exécuter après chaque lot (et en recette complète en fin de P3) :

- [ ] **Compilation TypeScript & bundle Vite** : `npm run build` passe sans erreur ni avertissement.
- [ ] **Tests frontend existants** : `node --test tests/*.test.mjs` passe intégralement (`gallery-layout`, `grid-thumbnails`, `indexing-monitor`, `indexing-progress`, `library-search`, `viewer-image`, et `folder-selection` après intégration de `task/int-014-dossiers`).
- [ ] **Navigation clavier complète (`REQ-NFR-006`)** : parcourir toolbar → sidebar → arborescence des dossiers (déplier/replier, case tri-état, ouverture d’un dossier) → grille (`Flèches`, `Entrée`, `Ctrl+Entrée`, `O`) → panneau de détails → visionneuse (`Flèches`, `+`/`−`/`0`, `Maj+Flèches`, `Échap`) sans souris ; vérifier la visibilité du focus sur chaque contrôle et la restauration du focus à la fermeture de la visionneuse.
- [ ] **Contraste & accessibilité** : vérifier les ratios de contraste (texte ≥ 4.5:1, contrôles ≥ 3:1), tester `forced-colors: active` et `prefers-reduced-motion: reduce`.
- [ ] **Mise à l’échelle et responsive** : contrôler le rendu à **200 % de mise à l’échelle Windows** et sous le breakpoint `48rem` (aucun texte coupé ni bouton inaccessible).
- [ ] **Intégrité des originaux (`REQ-SEC-001`)** : confirmer qu’aucune commande UI n’expose de suppression, renommage ou déplacement de fichier original.
