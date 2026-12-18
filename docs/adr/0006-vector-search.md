# ADR-0006 — Accélérer la recherche par similarité

**Statut** — Superseded · Voir [ADR-0030](0030-hybrid-photo-search.md) pour les images et [ADR-0028](0028-face-retrieval.md) pour les visages.

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Comparer chaque requête à chaque vecteur de la collection peut pénaliser les recherches interactives.

## Décision

Évaluer USearch avec HNSW et distance cosinus. Séparer images, visages et versions incompatibles. Associer chaque vecteur à un identifiant stable et à sa révision. Conserver assez de données locales pour reconstruire les index sans perdre les corrections. Publier chaque génération complète par bascule atomique dans le stockage applicatif.

## Options écartées

Une recherche exhaustive fournit une référence de qualité et reste utile pour les petits ensembles filtrés. Un serveur vectoriel dédié ajoute un service local.

## Conséquences

L’approximation peut omettre des voisins. Appliquer les filtres impératifs même si le nombre de candidats devient insuffisant, puis élargir la recherche compatible. Exclure les entrées périmées.

## Validation et réexamen

Comparer les premiers résultats à la recherche exhaustive sur les mêmes données. Mesurer rappel, mémoire, taille et latence à chaud avec filtres sélectifs avant acceptation.

[Tâches du plan](../action-plan/implementation-plan.md) — SRC-004, QA-005, QA-011.
