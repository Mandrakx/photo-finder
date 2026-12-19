# REQ-API-003 — Événements de progression

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-008, IDX-013, UI-009
- ADR — ADR-0004, ADR-0015

Publier un instantané `indexing_progress` par travail avec `version`, `job_id`, `source_id`, `sequence` croissante, `state`, `stage`, `completed`, `failed` et `total`. Les compteurs portent sur l’étape courante. `total` vaut `null` pendant un inventaire de taille inconnue. Les états sont `queued`, `running`, `paused`, `waiting_source`, `completed` et `failed`. Une fin avec erreurs individuelles conserve le compteur d’échecs.

## Instantanés V1

L’événement Tauri `indexing_progress` transporte directement l’[instantané V1](../../../contracts/v1/indexing-progress.schema.json). Les commandes `get_job`, `pause_job`, `resume_job`, `run_face_job_now` et `run_scheduled_job_now` utilisent la même forme dans leur champ `result`, ou une [erreur publique](error-handling.md) dans leur champ `error`. Les identifiants sont opaques. L’événement contient uniquement les champs du schéma.

Dans Indexation, « Exécuter maintenant » appelle `run_scheduled_job_now`. Pour une détection faciale en file ou le lot dont le répartiteur signale l’attente, la commande autorise la séquence courante. Le passage en cours consomme cette dérogation. Une pause conserve sa priorité. Les autres demandes suivent les réglages du profil.

Le moteur attribue la séquence 1 au premier instantané et l’incrémente pour chaque changement publié. Il conserve la séquence par `job_id` lors d’une reprise ou d’un changement d’étape. Une lecture `get_job` restitue l’instantané courant avec sa séquence. Les étapes sont `discovery` pour la découverte, `reading` pour la lecture, `thumbnails` pour les miniatures et `analysis` pour l’analyse. Les changements d’étape réinitialisent les compteurs. Le moteur vérifie l’invariant `completed + failed <= total` quand le total est connu. Les mêmes contrôles sont appliqués par le [consommateur TypeScript](../../../src/indexing-progress.ts).

L’interface traite les événements séparément pour chaque travail. Un écart de séquence déclenche `get_job` et l’instantané reçu reste affichable pendant l’appel. Après reconnexion, l’interface se réabonne puis recharge les travaux suivis. Une réponse arrivée après un instantané de séquence supérieure est ignorée. La réception d’un événement ou d’un instantané ne déclenche aucune reprise. Une pause utilisateur demeure effective au retour d’une source jusqu’à une reprise explicite.

Les [exemples synthétiques](../../../contracts/v1/examples/indexing-progress.json) mêlent deux travaux sur une source locale et une source réseau. Le [test du consommateur](../../../tests/indexing-progress.test.mjs) vérifie la pause, la reprise, la fin avec erreurs individuelles, les trous de séquence et les instantanés périmés.

## Critères d’acceptation

- [ ] L’interface ignore les séquences anciennes ou répétées et récupère l’état par `get_job` après reconnexion ou trou de séquence.
- [ ] Lorsque le total est connu, les réussites et échecs sont disjoints et leur somme ne dépasse pas le total.
- [ ] La pause prend effet après le lot en cours. Un retour réseau ne relance pas un travail mis en pause par l’utilisateur.
