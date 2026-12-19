# Exigences de Photo Finder

[Vision](00-product/product-vision.md) · [Glossaire](glossary.md) · [Matrice](traceability-matrix.md) · [Plan](../action-plan/implementation-plan.md) · [Revue de couverture](../action-plan/revue-couverture-exigences.md)

Les 78 fiches ont des identifiants stables. MUST est impératif, SHOULD est prioritaire, COULD est optionnel et WON’T V1 est différé. Les cases des critères décrivent les vérifications à effectuer. Le plan mesure la réalisation. [REQ-SEC-001](11-non-functional/original-files-immutability.md) est impérative dans toutes les versions.


## Outillage de développement

- [Spécification du lanceur du plan d’action unique](lanceur-plan-unique.md)

## Produit

- [REQ-PRD-001 — Une photothèque personnelle sous Windows](00-product/product-vision.md)
- [REQ-PRD-002 — Périmètre de la première version](00-product/scope-v1.md)
- [REQ-PRD-003 — Extension facultative de la localisation](00-product/scope-v2.md)
- [REQ-PRD-004 — Parcours de référence](00-product/user-stories.md)

## Indexation

- [REQ-IDX-006 — Doublons exacts](01-indexing/duplicate-detection.md)
- [REQ-IDX-009 — Quasi-doublons visuels](01-indexing/near-duplicate-detection.md)
- [REQ-IDX-003 — Parcours récursif des sources](01-indexing/filesystem-scanning.md)
- [REQ-IDX-004 — Actualisation du catalogue](01-indexing/incremental-indexing.md)
- [REQ-IDX-005 — Lecture des métadonnées](01-indexing/metadata-extraction.md)
- [REQ-IDX-007 — Continuité sur NAS](01-indexing/network-storage.md)
- [REQ-IDX-001 — Dossiers locaux et partages Windows](01-indexing/source-management.md)
- [REQ-IDX-002 — Formats et décodage](01-indexing/supported-formats.md)
- [REQ-IDX-008 — Miniatures locales](01-indexing/thumbnail-generation.md)

## Catalogue

- [REQ-CAT-004 — Cohérence et reprise](02-catalog/data-integrity.md)
- [REQ-CAT-001 — Identité des données](02-catalog/data-model.md)
- [REQ-CAT-003 — Évolution du schéma](02-catalog/database-migrations.md)
- [REQ-CAT-005 — Bases dérivées reconstructibles](02-catalog/derived-databases.md)
- [REQ-CAT-002 — Cycle de vie d’une photographie](02-catalog/photo-lifecycle.md)

## Recherche

- [REQ-SRC-004 — Filtres combinés](03-search/combined-filters.md)
- [REQ-SRC-003 — Recherche dans les champs écrits](03-search/full-text-search.md)
- [REQ-SRC-001 — Recherche par phrase en français](03-search/natural-language-search.md)
- [REQ-SRC-006 — Classement et pagination](03-search/result-ranking.md)
- [REQ-SRC-002 — Rapprochement texte et image](03-search/semantic-search.md)
- [REQ-SRC-005 — Photos visuellement proches](03-search/similarity-search.md)

## Visages

- [REQ-FAC-003 — Groupes de visages similaires](04-face-recognition/face-clustering.md)
- [REQ-FAC-001 — Localisation des visages](04-face-recognition/face-detection.md)
- [REQ-FAC-002 — Empreintes des visages](04-face-recognition/face-embeddings.md)
- [REQ-FAC-005 — Correction des visages](04-face-recognition/manual-corrections.md)
- [REQ-FAC-004 — Identités et homonymes](04-face-recognition/person-management.md)

## Objets et scènes

- [REQ-OBJ-003 — Étiquettes proposées et corrections](05-object-recognition/automatic-tagging.md)
- [REQ-OBJ-004 — Description de scène par IA locale](05-object-recognition/scene-description.md)
- [REQ-OBJ-001 — Objets et régions détectés](05-object-recognition/object-detection.md)
- [REQ-OBJ-002 — Catégories de scènes](05-object-recognition/scene-classification.md)

## Géographie

- [REQ-GEO-003 — Recherche par lieu et distance](06-geolocation/geographic-search.md)
- [REQ-GEO-001 — Coordonnées GPS extraites](06-geolocation/gps-extraction.md)
- [REQ-GEO-005 — Correction volontaire d’un lieu](06-geolocation/manual-geolocation.md)
- [REQ-GEO-004 — Carte de la photothèque](06-geolocation/map-navigation.md)
- [REQ-GEO-002 — Géocodage inversé local](06-geolocation/offline-reverse-geocoding.md)
- [REQ-GEO-006 — Suggestion de lieux sans GPS](06-geolocation/visual-geolocation-v2.md)

## Annotations

- [REQ-ANN-004 — Albums virtuels](07-annotations/albums.md)
- [REQ-ANN-006 — Export séparé des annotations](07-annotations/annotation-export.md)
- [REQ-ANN-005 — Édition de plusieurs fiches](07-annotations/batch-editing.md)
- [REQ-ANN-001 — Édition des fiches et des régions](07-annotations/manual-annotations.md)
- [REQ-ANN-003 — Notes et favoris](07-annotations/ratings-and-favorites.md)
- [REQ-ANN-002 — Mots-clés personnels](07-annotations/tags.md)

## Interface utilisateur

- [REQ-UI-001 — Navigation générale](08-user-interface/application-layout.md)
- [REQ-UI-007 — Tableau de bord des travaux](08-user-interface/indexing-dashboard.md)
- [REQ-UI-005 — Galerie des personnes](08-user-interface/people-browser.md)
- [REQ-UI-002 — Galerie virtualisée](08-user-interface/photo-gallery.md)
- [REQ-UI-003 — Visionneuse et détails](08-user-interface/photo-viewer.md)
- [REQ-UI-004 — Barre unique et filtres modifiables](08-user-interface/search-interface.md)
- [REQ-UI-008 — Réglages de la photothèque](08-user-interface/settings.md)
- [REQ-UI-009 — Association rapide et en masse des visages](08-user-interface/face-bulk-association.md)
- [REQ-UI-006 — Chronologie](08-user-interface/timeline.md)

## Moteur IA

- [REQ-AI-002 — Utilisation de la RTX 3090](09-ai-engine/gpu-management.md)
- [REQ-AI-001 — Traitement des images par lots](09-ai-engine/inference-pipeline.md)
- [REQ-AI-003 — Installation des modèles locaux](09-ai-engine/model-management.md)
- [REQ-AI-004 — Migration des analyses](09-ai-engine/model-upgrades.md)

## Administration

- [REQ-ADM-001 — Sauvegarde quotidienne du catalogue](10-administration/backup.md)
- [REQ-ADM-004 — Diagnostic local et export volontaire](10-administration/diagnostics.md)
- [REQ-ADM-005 — Installation et maintenance Windows](10-administration/installation.md)
- [REQ-ADM-003 — Journalisation locale](10-administration/logging.md)
- [REQ-ADM-002 — Restauration du catalogue](10-administration/restore.md)

## Exigences non fonctionnelles

- [REQ-NFR-006 — Navigation au clavier et lisibilité](11-non-functional/accessibility.md)
- [REQ-NFR-008 — Budget de géolocalisation](11-non-functional/operating-costs.md)
- [REQ-SEC-001 — Immutabilité absolue des originaux](11-non-functional/original-files-immutability.md)
- [REQ-NFR-001 — Temps de réponse et débit](11-non-functional/performance.md)
- [REQ-NFR-003 — Confidentialité et fonctionnement local](11-non-functional/privacy.md)
- [REQ-NFR-005 — Résistance aux interruptions](11-non-functional/reliability.md)
- [REQ-NFR-007 — Maîtrise des ressources](11-non-functional/resource-consumption.md)
- [REQ-NFR-002 — Capacité de la photothèque](11-non-functional/scalability.md)
- [REQ-NFR-004 — Isolation et contrôle des accès](11-non-functional/security.md)

## Contrats

- [REQ-API-005 — Erreurs et reprises](12-interfaces/error-handling.md)
- [REQ-API-006 — Contrat de lecture et d’écriture](12-interfaces/filesystem-access-contract.md)
- [REQ-API-001 — Commandes de l’interface Windows](12-interfaces/frontend-backend-contract.md)
- [REQ-API-003 — Événements de progression](12-interfaces/indexing-events.md)
- [REQ-API-002 — Protocole du processus IA](12-interfaces/rust-python-contract.md)
- [REQ-API-004 — Recherche et filtres modifiables](12-interfaces/search-contract.md)
