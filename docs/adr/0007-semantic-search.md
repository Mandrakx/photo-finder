# ADR-0007 — Aligner les images et les requêtes françaises

**Statut** — Proposed

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Une description comme « un chien sur une plage » doit retrouver des images sans annotation préalable.

## Décision

Évaluer SigLIP 2 Base, variante patch 16 à 224 pixels, pour encoder les images et les phrases dans un espace commun. Versionner ensemble poids, normalisation, traitement des images et tokenizer. Encoder une seule fois chaque révision d’image, puis encoder le texte restant après extraction des filtres.

## Options écartées

Une recherche par étiquettes seules ne couvre pas les relations entre concepts. La génération systématique de légendes ajoute une étape d’inférence par photo.

## Conséquences

Une similarité n’est pas une preuve d’identité ou de lieu. Les scores servent à ordonner les candidats compatibles. Un changement d’espace impose de recalculer les deux types de vecteurs.

## Validation et réexamen

Comparer le classement sur des requêtes en français annotées avec une référence lexicale. Documenter les échecs, la latence, les licences et le coût mémoire avant adoption.

[Tâches du plan](../action-plan/implementation-plan.md) — SRC-001, SRC-002, SRC-003, QA-006.
