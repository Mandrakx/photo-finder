# ADR-0014 — Donner priorité aux corrections humaines

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Un lieu déduit du GPS peut être imprécis et un groupe de personnes mal classé. L’utilisateur doit pouvoir corriger le catalogue durablement.

## Décision

Conserver séparément métadonnées lues, résultats des modèles et valeurs manuelles. Distinguer absence de correction et rejet explicite. Appliquer les changements par lots en transaction. Enregistrer les zones dans le repère orienté de la révision. Exporter sur demande vers un emplacement validé hors des sources.

## Options écartées

Une mise à jour EXIF ou un fichier XMP adjacent toucherait les originaux ou leurs dossiers. Une valeur unique écrasée par le prochain traitement perdrait les corrections.

## Conséquences

Les recherches exploitent les valeurs effectives. La réinitialisation d’une correction révèle la valeur sous-jacente. Réexaminer les zones si la photo change. La sauvegarde du catalogue est indispensable.

## Validation et réexamen

Vérifier une correction, un rejet et une modification par lot après réindexation et restauration. Réexaminer la représentation si de nouveaux types de zones apparaissent.

[Tâches du plan](../action-plan/implementation-plan.md) — ANN-005, ANN-007, ANN-008.
