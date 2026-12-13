# ADR-0004 — Versionner les échanges entre Rust et Python

**Statut** — Accepted

[Registre](README.md) · [Contrat Rust/Python](../requirements/12-interfaces/rust-python-contract.md)

## Contexte

Le moteur doit pouvoir suivre plusieurs traitements sans confondre résultats, progression et diagnostics.

## Décision

Utiliser les flux standard du processus enfant. Une ligne UTF-8 transporte un message JSON versionné avec identifiant de corrélation. Réserver la sortie standard au protocole et la sortie d’erreur aux diagnostics expurgés. Vérifier la compatibilité au démarrage. Pour les données volumineuses, transmettre une référence temporaire bornée à l’espace applicatif prévu.

## Options écartées

Un port HTTP local ajoute une surface d’accès. Des images encodées directement dans JSON créeraient des copies coûteuses.

## Conséquences

Limiter la taille des messages. Refuser les versions incompatibles et ignorer les résultats tardifs des tâches annulées. Après une rupture, remettre en file uniquement les travaux encore valides.

## Validation et réexamen

Contrôler la corrélation des résultats, les messages invalides et la reprise après rupture. Envisager un transport binaire si la sérialisation domine les mesures.

[Tâches du plan](../action-plan/implementation-plan.md) — ARCH-007, AI-004.
