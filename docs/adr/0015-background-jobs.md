# ADR-0015 — Rendre les travaux de fond persistants et reprenables

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Une indexation complète peut durer plusieurs sessions. Les recherches doivent garder la priorité sur les lots de fond.

## Décision

Persister dans SQLite les étapes, leur cible, leur version, les tentatives et l’état. Dédupliquer les tâches par opération, révision et configuration. Ne publier le résultat qu’une fois et pour la bonne révision. À la reprise, requalifier le travail interrompu. Traiter les requêtes interactives avant le prochain lot.

## Options écartées

Une file uniquement en mémoire perdrait sa progression. Un service de file externe compliquerait le déploiement individuel.

## Conséquences

La pause arrête la prise de nouveaux lots. Borner les reprises automatiques et signaler les erreurs permanentes. Une source déconnectée attend son retour sans boucle de tentatives. Une requête en lecture ne reste pas bloquée par une transaction d’inférence.

## Validation et réexamen

Interrompre chaque étape sur des données synthétiques et vérifier l’absence de doublons et de résultats périmés. Ajuster les lots selon la latence.

[Tâches du plan](../action-plan/implementation-plan.md) — CAT-008, IDX-013, AI-009, QA-010.
