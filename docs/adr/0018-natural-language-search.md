# ADR-0018 — Extraire des filtres français modifiables

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Une phrase peut contenir des personnes, un lieu, une période et une description sans syntaxe imposée.

## Décision

Résoudre localement les noms du catalogue et les lieux connus. Appliquer des règles françaises aux dates et périodes. Afficher des filtres modifiables. En cas d’ambiguïté, proposer les candidats avant tout filtrage exclusif. Rechercher le texte résiduel par FTS5 et similarité. Si seuls des filtres restent, utiliser le catalogue directement.

## Options écartées

Un modèle génératif distant exposerait les requêtes. La seule similarité visuelle ne garantit ni la présence de deux personnes ni le respect d’une année précise.

## Conséquences

Toutes les personnes demandées conjointement doivent être présentes. Un score ne contourne jamais un filtre confirmé. Les critères non résolus restent visibles et modifiables.

## Validation et réexamen

Évaluer homonymes, accents, villes ambiguës, périodes et suppression d’un filtre. Réexaminer les règles à partir de requêtes françaises mal interprétées.

[Tâches du plan](../action-plan/implementation-plan.md) — SRC-007, SRC-008, SRC-009, SRC-010, QA-006.
