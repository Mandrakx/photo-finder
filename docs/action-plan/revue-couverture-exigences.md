# Revue des exigences et de leur exécution

Revue A0 du 19 décembre 2026 à partir de `1135594`. La [matrice](../requirements/traceability-matrix.md) relie les **78 exigences identifiées** à des fiches ou à des plans d’action. Elle couvre 76 exigences V1 et 2 exigences V2. La [spécification du lanceur](../requirements/lanceur-plan-unique.md) suit ses propres recettes.

## État et suites

Les **82 fiches V1 `DONE`** ont un résultat validé au niveau de la fiche. Les **79 fiches ouvertes** sont réparties une fois chacune dans les huit chantiers du [plan parallèle](implementation-parallele.md#répartition-des-fiches-ouvertes). Leurs statuts restent 73 `TODO`, 3 `REVIEW`, 2 `BLOCKED` et 1 `PAUSED`. Les preuves restent consultables dans chaque [fiche V1](implementation-plan.md#tableau-de-bord). Une preuve partielle ou une branche intégrée reste soumise à la recette de la fiche.

Les quatre fiches ouvertes terminales du graphe, **CAT-010, FAC-013, INT-013 et DIST-010**, sont des prérequis explicites d’U11.20. Leurs dépendances transitives atteignent les 79 fiches ouvertes. **QA-015**, en amont de DIST-010, porte la validation finale par exigence. **DIST-007** reste en pause et continue de conditionner DIST-008. **CAT-010** et **UI-010** gardent leurs conditions de reprise dans le tableau de bord. Les six tâches V2 restent hors de la file V1, y compris les suggestions de lieux sans GPS.

| Périmètre revu | Suivi du travail ouvert |
|---|---|
| Produit, indexation et catalogue | Les parcours suivent les fiches IDX, CAT, INT et QA. U11.21 à U11.23 préparent séparément la reprise par lots, le décodage RAW et l’empreinte perceptuelle. INT-001 couvre le parcours d’import et INT-013 la comparaison des quasi-doublons. |
| Recherche, visages, objets et descriptions | U06 à U10 relient les traitements aux recettes de galerie. U07 peut préparer simultanément l’encodeur, la matrice CPU et les scènes. U08 attend la recherche visuelle et les tags. U09 étend la recherche aux descriptions actives. Les fiches SRC, FAC, OBJ, INT et QA gardent leurs critères. |
| Géographie et annotations | GEO et ANN portent les fonctions V1. U11.3 suit le GPS et les fiches GEO et INT-007 couvrent les lieux connus. Les parcours favoris, albums et identifications depuis la visionneuse ont une recette commune VC-06 dans U11.14. |
| Interface et accessibilité | REQ-UI-009 avait un plan détaillé FB-01 à FB-08. U11.1 et U11.5 à U11.11 rendent ce plan sélectionnable et portent sa recette Windows. U11.15 à U11.18 reprennent la recette des vignettes. U11.24 à U11.28 répartissent les écarts Look & Feel et UX-COV. U11.19 rassemble les preuves. |
| Moteur IA, administration et livraison | Les fiches AI, DIST et QA suivent les réglages, modèles, diagnostics, sauvegardes, restaurations et recettes Windows. U11.4 prépare le runtime Python embarqué. |
| Performance, fiabilité, intégrité des originaux et contrats | La matrice relie les exigences non fonctionnelles et les contrats à leurs fiches et recettes d’intégration. U11.18 couvre en complément les mesures Windows de défilement. Les dossiers sources restent en lecture seule et les recettes utilisent des données synthétiques ou copies isolées. |

## Parallélisme vérifié

Le [lanceur unique](lancer-plan-unique.ps1) dispose de 22 préparations déclarées et en retient jusqu’à trois par vague sur des chemins disjoints. Une vague peut traverser les jalons lorsqu’aucun prérequis ni ressource exclusive ne les relie. U00 ouvert garde ses créneaux. La revue A0 et les recettes qui utilisent les mêmes composants ou le premier plan Windows s’enchaînent suivant les dépendances.

- Sur le plan courant, la simulation retient **FAC-001** pour débloquer U06.3 et propose en parallèle **U07.1, U07.2 et U07.4**. Les trois préparations portent sur des fichiers distincts.
- Sur une projection synthétique de U11, la simulation forme une vague **U11.1, U11.2, U11.3**. Une fois leurs prérequis intégrés, la grille des inconnus et la barre d’action peuvent aussi partir en même temps. Le rail et « À vérifier » partagent `FaceReview.tsx` et ne peuvent appartenir à la même vague.
- La recette synthétique du lanceur vérifie le chevauchement de trois processus sur deux jalons, le refus d’un commit hors réservation, l’intégration successive et la comptabilisation d’un résultat du second jalon. Elle couvre Codex et Claude avec des doublures locales. Les lots produit restent soumis à leurs propres recettes.

[Réservations et dépendances exécutables](implementation-parallele.md#lots-exécutables-par-le-lanceur) · [ADR-0037](../adr/0037-parallel-launcher-waves.md)
