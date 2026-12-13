# ADR-0005 — Conserver le catalogue de référence dans SQLite

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Un seul poste doit pouvoir interroger le catalogue pendant l’enregistrement des analyses, y compris si un NAS disparaît.

## Décision

Placer SQLite sur SSD local, activer WAL, les clés étrangères et FTS5. Sérialiser les écritures courtes et autoriser les lectures concurrentes. Attribuer une identité stable à chaque entrée et distinguer chemin, empreinte du contenu et version analysée. Séparer données extraites, prédictions et corrections humaines. Versionner le schéma par migrations transactionnelles.

## Options écartées

Un serveur SQL ajoute un service à administrer pour un usage individuel. Une base WAL partagée sur NAS dépendrait de mécanismes de verrouillage distants.

## Conséquences

Surveiller la croissance du journal et prendre une sauvegarde cohérente avant migration. Les caches externes restent reconstruisibles. Les clés des photos ne changent pas lors d’un déplacement reconnu.

## Validation et réexamen

Contrôler la cohérence après interruption et la latence sous indexation concurrente. Réexaminer le stockage si plusieurs postes doivent écrire simultanément.

[Tâches du plan](../action-plan/implementation-plan.md) — CAT-001, CAT-002, CAT-003, CAT-006.
