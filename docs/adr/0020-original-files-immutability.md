# ADR-0020 — Garantir la lecture seule absolue des originaux

**Statut** — Accepted

[Registre](README.md) · [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) · [Contrat de fichiers](../requirements/12-interfaces/filesystem-access-contract.md)

## Contexte

L’utilisateur exige que Photo Finder ne modifie ni ne supprime jamais un original. La règle s’applique à toutes les versions, aux outils externes, à la maintenance et aux scénarios d’erreur.

## Décision

Concentrer les lectures dans un module Rust sans capacité de mutation. Distinguer les types de sources et de destinations. Ouvrir les originaux pour lecture exclusivement. Interdire toute création dans leurs dossiers, y compris temporaires et fichiers annexes. Interdire déplacement, renommage, mise à la corbeille, écriture de métadonnées et modification des droits ou des dates. Ne fournir aux outils externes que des dérivés ou copies temporaires isolées.

## Options écartées

Un avertissement ou une comparaison textuelle de préfixes ne protège pas des alias, jonctions, liens physiques et changements de cible. Aucun mode d’écriture, même sur confirmation, n’est autorisé.

## Conséquences

Valider les racines dans les deux sens à l’inscription et avant chaque mutation. Vérifier les identités réelles, les parents et la cible par des handles stables, y compris pour les chemins réseau. Refuser les redirections douteuses, les fichiers partagés par liens physiques et toute identité indémontrable. Créer les exports exclusivement sans écrasement. Limiter le retrait et les doublons au catalogue. Bloquer l’opération dès qu’une garantie manque.

## Validation et réexamen

Condition de livraison permanente. Vérifier droits demandés, tentatives de mutation, noms, contenus, métadonnées et arborescences sur des jeux synthétiques, y compris en cas de panne. Seuls les mécanismes de protection peuvent être révisés, jamais l’invariant.

[Tâches du plan](../action-plan/implementation-plan.md) — SEC-001 à SEC-015, QA-012.
