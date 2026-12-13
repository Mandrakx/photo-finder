# ADR-0008 — Proposer des groupes de visages à nommer

**Statut** — Proposed

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Les visages changent selon l’âge, la pose et l’éclairage. Une fusion erronée peut contaminer un groupe entier.

## Décision

Évaluer YuNet pour les zones et repères du visage, puis SFace pour l’empreinte après alignement. Regrouper les voisins compatibles de manière prudente. Distinguer observation, suggestion de groupe et identité attribuée par l’utilisateur. Conserver les séparations, exclusions et ajouts manuels lors des recalculs.

## Options écartées

Nommer automatiquement chaque nouveau visage accélérerait le traitement au prix d’erreurs difficiles à repérer. Un regroupement exhaustif par paires serait coûteux à grande échelle.

## Conséquences

Un visage ambigu peut rester isolé. Présenter les candidats douteux à l’utilisateur. Restreindre les empreintes et portraits dérivés au stockage local.

## Validation et réexamen

Sur un corpus autorisé, mesurer notamment les regroupements de personnes différentes, puis rejouer les corrections après réindexation. Vérifier les licences des poids avant adoption.

[Tâches du plan](../action-plan/implementation-plan.md) — FAC-001, FAC-003, FAC-006, QA-007.
