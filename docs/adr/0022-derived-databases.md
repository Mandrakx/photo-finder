# ADR-0022 — Séparer le catalogue de référence des bases dérivées reconstructibles

**Statut** — Proposed

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Le catalogue SQLite ([ADR-0005](0005-sqlite-catalog.md)) contient des corrections humaines irremplaçables. Empreintes perceptuelles, index vectoriels et données de similarité se recalculent à partir des photos. Les sauvegarder avec le catalogue l’alourdit, et une corruption d’une donnée dérivée ne doit pas menacer les corrections.

## Décision

Distinguer deux classes de stockage locales. Le **catalogue de référence** garde sources, photos, annotations, personnes, corrections et décisions de groupes. Les **bases dérivées** (empreintes perceptuelles, caches d’analyse, index sérialisés des [ADR-0006](0006-vector-search.md)) résident dans des fichiers séparés du stockage applicatif, un par fonction. Les miniatures restent dans le cache de fichiers de l’[ADR-0013](0013-thumbnail-cache.md).

Chaque base dérivée enregistre dans une table de réglages sa version de schéma et la version minimale requise pour la lire. Si la version du fichier dépasse celle de l’application, l’ouverture est refusée avec un message explicite, sans écriture. Une base absente, illisible ou d’une génération incompatible se reconstruit depuis le catalogue et les photos, via les travaux de fond ([ADR-0015](0015-background-jobs.md)). La reconstruction ne touche jamais le catalogue de référence. Les bases dérivées sont exclues de la sauvegarde ([ADR-0017](0017-backup-and-recovery.md)) et le restaurateur les recrée. Une décision humaine ne vit jamais uniquement dans une base dérivée.

## Options écartées

Un fichier unique simplifie les jointures mais alourdit sauvegardes, migrations et récupérations. Une base serveur est hors périmètre pour un poste unique ([ADR-0001](0001-local-first.md)).

## Conséquences

Sauvegarde plus légère et reconstruction sans risque. Pas de transaction croisée entre fichiers : les liens se font par identifiants stables et la cohérence se vérifie à l’ouverture. Les sources restent en lecture seule.

## Validation et réexamen

Supprimer une base dérivée et vérifier qu’elle se reconstruit sans perte de correction. Ouvrir une base plus récente que l’application et vérifier le refus. Réexaminer si la reconstruction dépasse un délai acceptable sur 500 000 photos.

[Tâches du plan](../action-plan/implementation-plan.md) — CAT-009, CAT-010.
