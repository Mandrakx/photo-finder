# ADR-0012 — Traiter chaque NAS comme une source intermittente

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Un lecteur mappé peut être déconnecté ou changer de cible. Les notifications distantes ne sont pas garanties.

## Décision

Accepter les chemins UNC et partages SMB avec les accès Windows de la session. Identifier la source indépendamment de la lettre de lecteur. Borner les lectures simultanées par partage et planifier des inventaires périodiques. Distinguer déconnexion, accès refusé et absence confirmée.

## Options écartées

Une copie locale intégrale double les besoins de stockage. Dépendre uniquement des notifications distantes peut laisser le catalogue obsolète.

## Conséquences

Le catalogue et les miniatures disponibles restent consultables hors ligne. Suspendre les tâches de la source indisponible sans altérer ses entrées. Confirmer son identité avant de reprendre. En cas d’identité incertaine, bloquer la reprise.

## Validation et réexamen

Simuler un partage en lecture seule, une coupure, un changement de cible et un accès refusé. Ajuster le parallélisme aux débits observés.

[Tâches du plan](../action-plan/implementation-plan.md) — IDX-002, IDX-012, QA-009.
