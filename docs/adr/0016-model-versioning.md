# ADR-0016 — Identifier les modèles et isoler les générations

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Deux modèles de même dimension peuvent produire des vecteurs incompatibles. Les poids peuvent évoluer indépendamment de l’application.

## Décision

Décrire chaque modèle par sa révision, l’empreinte attendue, les prétraitements, le vocabulaire et la licence. Vérifier les artefacts avant chargement. Recalculer les seules analyses impactées dans une génération distincte et basculer après vérification. Maintenir les corrections humaines indépendamment.

## Options écartées

Remplacer les poids en place rendrait les résultats mixtes difficiles à interpréter. Refaire intégralement le catalogue gaspillerait les extractions encore valides.

## Conséquences

Prévoir de l’espace pour la transition. Si l’espace manque, différer la migration et conserver la génération fonctionnelle. Une interruption ne doit pas rendre le dernier index valide inutilisable.

## Validation et réexamen

Simuler poids endommagés, migration interrompue et retour à la génération antérieure. Réexaminer le manifeste lors de l’ajout d’un fournisseur.

[Tâches du plan](../action-plan/implementation-plan.md) — AI-005, AI-006, CAT-007.
