# ADR-0013 — Conserver les miniatures sur SSD local

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

La galerie doit défiler sans redécoder les RAW ni relire un partage à chaque affichage.

## Décision

Créer à la demande et en arrière-plan des miniatures orientées. Utiliser une clé incluant la révision du contenu, la taille et la version de transformation. Écrire dans le cache applicatif validé, puis publier après succès. Favoriser les éléments visibles et borner le cache par un quota configurable.

## Options écartées

Les fichiers annexes près des photos violeraient l’intégrité des sources. Conserver tous les aperçus en mémoire serait incompatible avec les grandes collections.

## Conséquences

Évincer les miniatures les moins récemment utilisées uniquement dans le cache. Une miniature évincée reste indisponible jusqu’au retour de la source. Une entrée corrompue est régénérable.

## Validation et réexamen

Mesurer le défilement, l’occupation et la reconstruction après éviction. Réexaminer la politique si les aperçus hors ligne manquent trop souvent.

[Tâches du plan](../action-plan/implementation-plan.md) — IDX-009, UI-004.
