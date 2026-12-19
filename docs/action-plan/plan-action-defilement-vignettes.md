# Plan d’action — Défilement fluide des vignettes

Le lanceur suit [U11.15 à U11.18](plan-action-unique.md#solde-de-livraison). Les critères et recettes ci-dessous servent à valider ces lots.

19 décembre 2026 · PLAN-VIGNETTES · À lancer · [Post-mortem et reproduction](post-mortem-defilement-vignettes-2026-12-19.md)

**Objectif prioritaire** — Revenir sur un écran récemment consulté sans case vide, sans nouvelle demande native pour les images encore en mémoire et sans afficher une photo périmée. Conserver la grille virtuelle et le cache JPEG persistant.

**Premier lot livrable** — VIG-01 à VIG-04 dans l’ordre, puis contrôle VIG-07. VIG-05 traite les déplacements rapides sur des images nouvelles. VIG-06 dépend des mesures. Rejouer VIG-07 sur la version finale. Les identifiants sont locaux à cette feuille de route. A0 réserve les chemins avant chaque réalisation et consigne les preuves avant de cocher. Aucune priorité du plan unique n’est modifiée.

## VIG-01 · P0 · Mesurer avant de modifier

Prérequis — Base de référence `1621437`. Fichiers — `tests/grid-thumbnails.test.mjs`, `src-tauri/tests/support/gallery-grid.ps1`, instrumentation temporaire de la grille, du chargeur et de `Library::render_snapshot`.

- [ ] Transformer la simulation du post-mortem en test reproductible. Avec six colonnes, utiliser les positions 0 → 192 → 1 920 → 0 px et attendre la fin des lectures entre étapes. Conserver la référence de 126 appels pour 90 identifiants, dont 36 appels au retour, dans les preuves.
- [ ] Préparer 1 000 images synthétiques visuellement distinctes avec numéro lisible. Vérifier que les fichiers du corpus restent inchangés. Employer un profil de test séparé.
- [ ] Enregistrer par identifiant les entrées dans la fenêtre visible, montages, démontages, changements de clé, files d’attente, appels Tauri, succès SQLite, décodages d’originaux et erreurs. Distinguer préchauffage et demandes de la grille.
- [ ] Sur Windows en version de production, enregistrer dix passages dans Dossiers et Recherche. Relever dimensions réelles, fréquence écran, version WebView2, quota, état de l’import et mémoire des processus. Filmer les transitions et rapprocher les images des événements.
- [ ] Classer chaque disparition observée selon que la ligne revient après démontage, reste montée ou change de clé. Si la ligne reste affichée, examiner aussi le rafraîchissement de la liste parente et la peinture WebView2.

**Sortie** — Trace de référence et tableau de mesures par scénario. Si le défaut visuel reste intermittent, documenter les conditions essayées et distinguer la reproduction des appels de celle du clignotement.

## VIG-02 · P0 · Partager les lectures et conserver les URL récentes

Après VIG-01. Fichiers — `src/photo-image-loader.ts`, `src/main.tsx`, `tests/grid-thumbnails.test.mjs`.

- [ ] Isoler la politique de cache de `photo_thumbnail`. Garder les grands aperçus `photo_preview` hors de ce cache. Préserver le désabonnement des consommateurs existants.
- [ ] Définir une clé qui distingue photo, révision et variante de rendu. À défaut de révision par photo, utiliser une génération de session invalidée après réindexation. Vérifier le cas Dossiers où `thumbnailRef` vaut seulement l’identifiant.
- [ ] Partager une seule lecture par clé entre les abonnés. Si le dernier part avant démarrage, retirer la tâche. Si la lecture a commencé, permettre à un nouvel abonné de la rejoindre. Ignorer les réponses invalidées et permettre une nouvelle tentative après erreur.
- [ ] Conserver les URL prêtes par ordre de dernière utilisation. Tester un budget initial de 128 entrées et 32 Mio de Blobs. À la première limite atteinte, évincer les entrées inactives les plus anciennes. Si toutes sont utilisées, différer la réduction jusqu’au prochain départ.
- [ ] Révoquer chaque URL une seule fois après éviction, invalidation ou fermeture et après le dernier utilisateur. Adapter le test qui impose actuellement la révocation immédiate. Tester deux abonnés, désabonnement en cours, erreur, dépassement de chaque plafond et fermeture.
- [ ] Garder trois lectures en parallèle au départ. Vérifier que deux demandes simultanées du même contenu sous la même clé occupent un seul créneau.

**Sortie** — Pour les 90 clés synthétiques tenant dans le budget, 90 lectures au total et zéro lecture au retour. Aucune URL encore affichée n’est révoquée.

## VIG-03 · P0 · Afficher dès le premier rendu React

Après VIG-02. Fichiers — `src/components/VirtualPhotoGrid.tsx`, `src/photo-image-loader.ts`, `src/main.tsx`.

- [ ] Fournir un accès synchrone et sans effet de bord à une URL prête, avec abonnement aux changements de la clé courante. Gérer l’acquisition et la libération hors du rendu. Tester une éviction entre rendu et abonnement.
- [ ] Dans `Thumbnail`, rendre immédiatement l’image présente. Réserver le squelette aux demandes réellement en attente. Conserver les URL directes du mode sans catalogue.
- [ ] Vérifier qu’une réponse tardive de A ne remplace jamais B. Réinitialiser l’état d’erreur lors d’un changement de clé. Tester montages et démontages répétés, y compris en mode strict React.
- [ ] Filmer le retour chaud. Si l’URL est déjà fournie mais que les pixels tardent, mesurer le décodage WebView2 et essayer le pré-décodage borné des seules lignes proches. Comparer le gain et la mémoire avant adoption.

**Sortie** — Aucun squelette au remontage d’une entrée prête, aucun éclair blanc sur les retours filmés. Un événement de chargement seul ne prouve pas que les pixels sont affichés.

## VIG-04 · P0 · Éviter les invalidations inutiles et les images périmées

Après VIG-03. Fichiers — `src/main.tsx`, `src/components/{FolderTree,LibraryNavigation,VirtualPhotoGrid,PhotoViewer}.tsx`.

- [ ] Tracer les changements de `importRevision`, de disponibilité et de référence. Vérifier si une actualisation sans modification du contenu remonte toutes les tuiles.
- [ ] Stabiliser les clés pour les contenus dont la révision est prouvée inchangée. Dissocier le badge de disponibilité du contenu visuel quand le JPEG reste valide.
- [ ] Si la révision fine manque, conserver l’invalidation prudente après import. Coordonner avec A0 toute évolution de contrat nécessaire avant réalisation. Ne jamais réutiliser une image sur la seule foi d’un identifiant après changement de contenu.
- [ ] Simuler dans le catalogue de test une nouvelle révision pendant une lecture puis une source hors ligne. Contrôler grille, portraits et repli de la visionneuse sur miniature.

**Sortie** — Aucun contenu obsolète, aucune remise à zéro collective au simple défilement. Les invalidations globales encore nécessaires sont documentées.

## VIG-05 · P1 · Privilégier ce qui entre à l’écran

Après VIG-04. Fichiers — `src/gallery-layout.ts`, `src/components/VirtualPhotoGrid.tsx`, `src/photo-image-loader.ts`, tests de grille.

- [ ] Distinguer les lignes visibles, la marge devant le mouvement et la marge arrière. Servir les visibles en premier sans dégrader le focus clavier.
- [ ] Reclasser les demandes en attente dès une inversion de direction. Supprimer celles sans consommateur. Tester avec trois lectures lentes, un saut lointain puis un retour immédiat.
- [ ] Comparer la marge actuelle de deux lignes à une anticipation directionnelle bornée. Mesurer attente au 95ᵉ percentile, lectures inutilisées, mémoire et trames lentes. Retenir la variante la plus simple qui améliore les résultats.

**Sortie** — Au premier créneau libre, une demande visible passe avant toute demande spéculative. Le délai des nouvelles tuiles diminue ou reste stable sans dégrader le retour chaud.

## VIG-06 · P2 · Optimiser le moteur uniquement si les traces le justifient

Après VIG-05. Fichiers — `src-tauri/src/library.rs`, `src-tauri/src/library/thumbnail_cache.rs`, `src-tauri/src/gallery.rs`.

- [ ] Si les succès disque restent lents, séparer consultation du catalogue, verrou SQLite, lecture, contrôle du JPEG, écriture de `touched` et transfert Tauri.
- [ ] Si les écritures dominent, expérimenter leur regroupement. Vérifier éviction des moins récemment utilisées, quota, persistance après redémarrage et réparation d’entrée corrompue.
- [ ] Si le coût vient des absences en cache, mesurer couverture du préchauffage, erreurs de stockage et concurrence avec l’import. Prioriser les demandes visibles devant les travaux de fond.
- [ ] Conserver uniquement les changements dont le gain est reproductible. Si le moteur ne domine pas, consigner les mesures et fermer ce lot sans modification Rust.

**Sortie** — Comparatif chiffré ou justification de non-intervention. Un succès disque valide ne provoque aucune ouverture de l’original par la grille.

## VIG-07 · P0 · Recette et décision de livraison

Après VIG-04 puis après chaque optimisation retenue. Supports — `src-tauri/tests/qualify-gallery-webview.ps1`, `src-tauri/tests/support/gallery-grid.ps1` et tests Node.

- [ ] Exécuter `node --test tests/grid-thumbnails.test.mjs tests/gallery-layout.test.mjs`, `npm run build` et les tests Rust concernés si le moteur change.
- [ ] Refaire les dix passages de VIG-01 à configuration identique. Ajouter défilement continu, touches Page et flèches prises en charge, redimensionnement, sélection, ouverture et fermeture de la visionneuse.
- [ ] Parcourir plus de 128 images puis répéter le trajet. Contrôler les évictions, la stabilisation mémoire après repos et la libération à la fermeture. Mesurer aussi la mémoire des pixels décodés.
- [ ] Compléter la grille de décision ci-dessous. Reporter séparément Dossiers et Recherche. Documenter les écarts et rouvrir le lot concerné si une condition échoue.
- [ ] Joindre les commits, commandes, captures, mesures et comparaison du manifeste du corpus. A0 valide le résultat avant clôture. En cas de régression, retirer le changement fautif en conservant le cache disque et les tests de référence.

| Scénario | Critère de sortie | Avant | Après |
|---|---|---|---|
| Retour chaud, 36 tuiles toujours en mémoire | 0 nouvel appel natif, 0 case vide | 36 appels simulés, rendu à mesurer | À mesurer |
| Déplacement d’une ligne | Aucune tuile commune ne disparaît | À mesurer | À mesurer |
| Cache disque valide après redémarrage | 0 ouverture d’original par la grille | À mesurer | À mesurer |
| Cache froid et import actif | Visible prioritaire, aucune photo incorrecte, délai p95 sans régression | À mesurer | À mesurer |
| Source hors ligne | JPEG valide affiché, absence signalée sans boucle | À mesurer | À mesurer |
| Réindexation et réponse tardive | 0 image périmée | À mesurer | À mesurer |
| Session prolongée | Budget respecté après libération des tuiles, mémoire stabilisée | À mesurer | À mesurer |

**Cible de fluidité proposée** — Pour les succès mémoire à 60 Hz, viser un délai au 95ᵉ percentile inférieur ou égal à une trame (16,7 ms) entre entrée visible et présentation. Comparer aussi la proportion de trames lentes. Publier les mesures réelles et la fréquence de l’écran.

**Intégrité des originaux** — [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) s’applique à tous les lots. Aucun essai sur une photothèque réelle. Aucune écriture dans les dossiers sources. Caches, temporaires et traces dans le profil de test uniquement.
