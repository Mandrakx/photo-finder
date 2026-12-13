# ADR-0017 — Sauvegarder et restaurer le catalogue indépendamment des photos

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Les annotations et rapprochements manuels sont irremplaçables. Un fichier SQLite copié seul en mode WAL peut omettre des transactions.

## Décision

Produire quotidiennement un instantané cohérent par l’API de sauvegarde SQLite dans un emplacement validé. Rattraper la sauvegarde à la prochaine ouverture si nécessaire. Inclure les réglages nécessaires, les versions et un manifeste d’intégrité. Exclure les originaux et les caches reconstructibles.

## Options écartées

Copier la base en activité sans protocole de sauvegarde ou utiliser les exports comme sauvegarde complète ne garantit pas la cohérence.

## Conséquences

Vérifier une restauration dans un espace applicatif isolé avant bascule, suspendre les traitements et conserver un retour arrière. Reconstituer les caches si nécessaire. Une source absente reste hors ligne.

## Validation et réexamen

Rejouer les corrections après restauration et refuser les archives invalides ou chemins hors destination. Réexaminer la stratégie si la restauration devient trop longue.

[Tâches du plan](../action-plan/implementation-plan.md) — DIST-001, DIST-002.
