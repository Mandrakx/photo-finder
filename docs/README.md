# Photo Finder

Application Windows prévue pour retrouver des photos par une phrase en français dans une collection locale ou sur NAS. La cible initiale est de 60 000 photos, avec une capacité visée de 500 000. L’inférence restera sur le poste équipé d’une RTX 3090.

**Les originaux et leurs dossiers sont toujours en lecture seule.** Toute action dont la destination est incertaine est refusée. Voir [l’exigence permanente](requirements/11-non-functional/original-files-immutability.md).

| Besoin | Document |
|---|---|
| Lancer l’application | [Profil habituel et profil de recette](lancement-windows.md) |
| Comprendre le produit | [Vision](requirements/00-product/product-vision.md) · [V1](requirements/00-product/scope-v1.md) · [V2](requirements/00-product/scope-v2.md) |
| Suivre le développement | [Plan à cocher](action-plan/implementation-plan.md) · [Dépendances](action-plan/dependencies.md) |
| Répartir les travaux | [Coordination](action-plan/agent-coordination.md) · [Instructions](../AGENTS.md) |
| Trouver un critère d’acceptation | [Exigences](requirements/README.md) · [Matrice](requirements/traceability-matrix.md) |
| Comprendre l’architecture | [Modules et interfaces](architecture/modules.md) · [Stockage local](architecture/local-storage.md) · [Registre des ADR](adr/README.md) |
| Examiner la livraison documentaire | [Rapport de cohérence](action-plan/documentation-review.md) |

Le plan décrit le développement à réaliser. Les critères chiffrés sont des cibles à mesurer. La V1 utilise les GPS existants et les lieux saisis à la main. Le géocodage est local, avec un coût de service visé de 0 € et un plafond strict inférieur à 50 € pour 60 000 photos.
