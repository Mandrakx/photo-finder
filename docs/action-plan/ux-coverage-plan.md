# Plan de couverture UX après intégration

Le lanceur suit [U11.24 à U11.28 et U11.19](plan-action-unique.md#solde-de-livraison). Les critères et recettes ci-dessous servent à valider ces lots.

**Statut** — À faire · actualisé le 19 décembre 2026

**Plan parent :** [Look & Feel](look-and-feel-plan.md) · **Suivi produit :** [Visages et personnes](plan-visages.md)

## But

Vérifier et terminer l’application des règles Look & Feel sur toutes les interfaces présentes dans `main`, y compris les fonctions ajoutées après la base du chantier UX. Les commits P0 à P3 sont intégrés, mais leur présence ne prouve ni que chaque nouvelle interface a reçu le même traitement, ni que le parcours complet a été vérifié dans l’application.

La comparaison de référence commence à `97cf86e`, ancêtre commun du chantier UX et de `main`. Elle couvre les commits Look & Feel P0–P3, la détection de visages FAC-001 et les changements AI-011 de planification des calculs. L’audit porte sur toute l’interface actuelle, pas seulement sur les fichiers déjà modifiés par P0–P3.

## Lots

### UX-COV-01 · Inventorier les surfaces actuelles

- [ ] Parcourir chaque surface visible : navigation, recherche et filtres, grille, dossiers, détails, métadonnées et annotations, visionneuse, indexation, sources, miniatures, moteur local et paramètres.
- [ ] Pour chaque surface, relever les états normal, sélectionné, attente, vide, indisponible, erreur et opération en cours qui existent réellement.
- [ ] Relier les composants touchés à P0–P3 et à leurs fonctionnalités récentes. Ajouter au plan parent toute interface existante qui n’y figure pas.
- [ ] Relever les réglages de planification déjà raccordés dans Performances et les états des cartes d’Indexation. Réutiliser les preuves U06-J à U06-L pour repérer les écarts de présentation et d’accessibilité. [Recettes AI-011](implementation-plan.md#ai-011)

**Sortie :** inventaire des composants et parcours, avec chaque élément marqué intégré, à corriger ou dépendant d’une fonction produit ouverte.

### UX-COV-02 · Terminer P2.2 sur la visionneuse actuelle

- [ ] Reprendre la visionneuse qui contient déjà les cadres de visages sélectionnables. Appliquer le panneau latéral unifié Métadonnées / Objets détectés décrit dans P2.2 sans retirer la détection des visages.
- [ ] Donner aux commandes Métadonnées, Objets et Visages un état actif explicite, un nom accessible et un comportement clavier cohérent. Sur petit écran, conserver l’accès à l’image et aux commandes sans chevauchement.
- [ ] Harmoniser les cadres d’objets, de visages et d’annotations avec leurs listes ou états associés. Les cadres suivent le zoom ; la sélection et le focus restent distinguables sans dépendre uniquement de la couleur.
- [ ] Vérifier les états de détection déjà présents : lecture, analyse en cours, résultat vide, erreur, aperçu indisponible et visage sélectionné.
- [ ] Garder le parcours de nommage d’une personne lié à FAC-012 et aux fonctions produit prévues. Ne pas ajouter de commande qui simule une confirmation ou une recherche de personne indisponible.

**Sortie :** la visionneuse offre une présentation cohérente des métadonnées, objets et visages, avec les fonctions actuelles préservées.

### UX-COV-03 · Qualifier l’interface de planification AI-011

- [ ] Vérifier que l’interface propose les réglages de planification et les états requis par [REQ-UI-008](../requirements/08-user-interface/settings.md) et [ADR-0034](../adr/0034-background-scheduling.md) : activation, modes, plages, charge, raison d’attente, prochaine reprise et exécution ponctuelle.
- [ ] Comparer les réglages et états affichés au contrat de persistance et aux réponses des commandes Tauri AI-011. Relever les champs ou états attendus dont le réglage ou l’affichage reste incomplet.
- [ ] Uniformiser les contrôles avec les cartes, boutons, compteurs, messages d’état et règles clavier du plan Look & Feel.
- [ ] Vérifier la restauration des valeurs après redémarrage et la mise à jour immédiate des états quand les réglages changent.

**Sortie** — Les réglages dans Performances et les états dans Indexation sont visibles, compréhensibles et vérifiés au clavier. Chaque écart restant renvoie à son critère produit.

### UX-COV-04 · Fermer les écarts sur les autres surfaces

- [ ] Relire les changements P0–P3 dans `ActionButton`, `LibraryNavigation`, `SearchFilters`, `VirtualPhotoGrid`, `FolderTree`, `PhotoMetadata`, `PersonalTags`, `PersonalText`, `IndexingDashboard`, `SourceSettings`, `ThumbnailSettings` et `main.tsx`.
- [ ] Confirmer que chaque bouton principal, secondaire, discret et destructif utilise la bonne variante, que les états sont annoncés, et que les messages d’erreur et de statut ont une présentation uniforme.
- [ ] Confirmer que l’import, l’indexation, le cache miniature et les réglages de sources restent lisibles avec des noms ou chemins longs, des listes vides et des erreurs.
- [ ] Corriger les écarts visibles découverts lors de l’inventaire et ajouter au plan parent les éléments réutilisables manquants.

**Sortie :** aucune surface visible actuelle n’est omise de l’inventaire ; les écarts constatés ont une correction ou une dépendance explicitement suivie.

### UX-COV-05 · Fiabiliser le lanceur du plan

- [ ] Modifier `lancer-look-and-feel.ps1` pour qu’il distingue des commits présents dans le worktree des changements effectivement intégrés à la base cible.
- [ ] Un retour code 0 doit indiquer clairement si les lots ont été exécutés, s’ils sont déjà intégrés et qualifiés, ou s’ils sont seulement committés dans une branche de travail.
- [ ] Éviter qu’un ancien commit de validation masque une mise à jour du plan ou un changement UX plus récent à couvrir.
- [ ] Consigner le commit de départ, la branche traitée, le commit final et le résultat de recette dans le journal de série.

**Sortie :** une simulation, un lot déjà terminé et une reprise affichent un état qui correspond à la réalité de Git et du plan.

## Recette globale et critères de clôture

- [ ] Construire l’application et exécuter les vérifications frontend existantes après les corrections.
- [ ] Dans WebView2, parcourir avec des données synthétiques : rechercher et filtrer, ouvrir une photo, afficher ses métadonnées, ses objets et ses visages, sélectionner un visage, fermer la visionneuse et retrouver le focus et la sélection.
- [ ] Vérifier les états vides, chargement, erreur et source indisponible, puis rejouer les parcours après redémarrage lorsque la fonction persiste des données.
- [ ] Vérifier clavier seul, focus visible, contrastes, `forced-colors`, `prefers-reduced-motion`, largeur étroite et mise à l’échelle Windows à 200 %.
- [ ] Pour AI-011, vérifier les états de planification et les réglages persistants à partir des recettes U06-J à U06-L, puis couvrir les états et écarts relevés dans UX-COV-03.
- [ ] Comparer le manifeste des copies synthétiques avant et après les parcours : noms, tailles, dates et empreintes inchangés ; aucun fichier ajouté. N’utiliser aucune photographie originale pour la recette.
- [ ] Mettre à jour les statuts, preuves et cases du plan parent après revue. Ne clore un lot que si sa sortie et ses critères sont démontrés dans l’application.

## Ordre et dépendances

1. UX-COV-01 établit l’inventaire et le périmètre à partir de `main`.
2. UX-COV-02 et UX-COV-04 traitent les interfaces déjà présentes ; réserver leurs chemins avant chaque lot de code et travailler dans un worktree dédié.
3. UX-COV-03 peut commencer après l’inventaire, sur les réglages et commandes déjà raccordés. Consigner les dépendances restantes par état ou réglage.
4. UX-COV-05 peut avancer séparément dans le lanceur et ses journaux.
5. La recette globale clôt les lots visibles et met à jour les preuves.

Les contrats partagés et les exigences produit ne sont pas modifiés par ce plan. Toute évolution nécessaire passe par la coordination A0 et les décisions de conception correspondantes.
