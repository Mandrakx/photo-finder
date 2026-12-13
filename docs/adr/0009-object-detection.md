# ADR-0009 — Localiser les objets et classer les scènes

**Statut** — Proposed

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Une scène globale et les objets visibles exigent des sorties distinctes. Le vocabulaire du détecteur reste limité.

## Décision

Évaluer RT-DETR pour produire des catégories, des zones dans l’image orientée et des scores. Conserver des identifiants de catégories stables et des libellés français séparés. Compléter les scènes et concepts ouverts par SigLIP 2. Séparer suggestions automatiques et mots-clés saisis.

## Options écartées

La classification globale seule ne situe pas plusieurs objets. Des légendes libres sont plus difficiles à filtrer par catégorie.

## Conséquences

Les catégories absentes du détecteur peuvent rester accessibles via la recherche sémantique. Conserver la version du modèle et les rejets manuels pour éviter de réintroduire les mêmes erreurs.

## Validation et réexamen

Évaluer précision, objets manqués et débit par lot sur des scènes variées. Vérifier les droits de redistribution avant de retenir les poids.

[Tâches du plan](../action-plan/implementation-plan.md) — OBJ-001, OBJ-002, OBJ-005, AI-006.
