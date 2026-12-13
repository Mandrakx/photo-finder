# ADR-0010 — Résoudre les coordonnées GPS hors connexion

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Le coût des services de géolocalisation doit rester strictement inférieur à 50 € pour 60 000 photos. Les photos sans GPS peuvent rester sans lieu en V1.

## Décision

Importer GeoNames et des limites administratives réutilisables avec leurs attributions. Utiliser un index spatial pour les candidats, le point dans le polygone pour le pays et la région, puis une recherche de proximité pour la localité. Conserver position GPS, précision disponible et lieu corrigé séparément. La saisie humaine prime à l’affichage.

## Options écartées

Une API par photo introduit coût variable et transmission de coordonnées. La ville la plus proche seule ne garantit pas le bon pays près d’une frontière.

## Conséquences

Cible de 0 € de services. Fournir un fond de carte local et laisser inconnus les champs non résolus. Aucun appel de secours en ligne. Réserver les estimations visuelles et temporelles à la V2.

## Validation et réexamen

Contrôler frontières, mer, coordonnées invalides, absence de réseau et coût nul. Réexaminer les jeux de données si la couverture est insuffisante.

[Tâches du plan](../action-plan/implementation-plan.md) — GEO-002, GEO-003, GEO-005, GEO-010.
