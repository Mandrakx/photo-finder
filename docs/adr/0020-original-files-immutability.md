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

Ouvrir les sources en lecture seule. Écrire uniquement dans le profil applicatif ou un dossier d’export distinct des sources, sans écrasement. Limiter le retrait et les doublons au catalogue. Les moyens sont proportionnés à un usage personnel local selon [ADR-0027](0027-proportionate-security.md) : pas de preuve d’identité par handles, de cas adverses ni de confinement obligatoire pour les nouveaux travaux.

## Validation et réexamen

Condition de livraison permanente. Vérifier noms, tailles, dates et empreintes d’un dossier de copies avant et après les parcours (SEC-011). Seuls les mécanismes de protection peuvent être révisés, jamais l’invariant.

[Tâches du plan](../action-plan/implementation-plan.md) — SEC-001 à SEC-011, SEC-013.
