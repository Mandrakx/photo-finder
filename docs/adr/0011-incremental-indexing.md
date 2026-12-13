# ADR-0011 — Indexer les changements par révision de fichier

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Le premier passage traite 60 000 photos. Une nouvelle ouverture doit éviter les décodages et inférences inutiles.

## Décision

Inventorier par source et rapprocher les entrées par chemin, taille et date de modification. Exploiter les événements locaux et proposer une revérification complète des empreintes BLAKE3 en cas de doute. Ne publier les analyses que pour une révision stable entre début et fin de lecture. Confirmer les déplacements sans ambiguïté et conserver les chemins des doublons séparément.

## Options écartées

Une empreinte recalculée à chaque passage saturerait le NAS. Le seul nom de fichier ne permet pas de reconnaître un déplacement.

## Conséquences

Un remplacement conservant taille et date peut exiger une vérification complète. Une absence n’est établie qu’après inventaire réussi du périmètre concerné. Ni les doublons ni les entrées manquantes ne provoquent de suppression physique.

## Validation et réexamen

Vérifier déplacement, doublon exact, fichier modifié pendant la lecture et reprise d’un inventaire partiel. Réexaminer la stratégie si les rescans saturent les sources.

[Tâches du plan](../action-plan/implementation-plan.md) — IDX-010, IDX-011, IDX-014.
