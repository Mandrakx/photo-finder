# ADR-0019 — Distribuer une application Windows autonome

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

L’installation ne doit pas supposer que Python, les composants d’inférence ou les outils photographiques sont déjà configurés.

## Décision

Distribuer un installateur Windows avec l’application Tauri, le processus Python et ses dépendances épinglées. Vérifier les prérequis graphiques et système. Installer les modèles et données géographiques avec contrôle d’intégrité et d’attribution. Séparer binaires, catalogue, modèles et cache des répertoires sources.

## Options écartées

Demander une installation manuelle du moteur Python ajouterait des divergences de versions. Inclure systématiquement tous les modèles alourdirait chaque mise à jour.

## Conséquences

Prévoir des diagnostics lisibles si un composant manque. Les mises à niveau et désinstallations ciblent uniquement les artefacts applicatifs validés. Préserver le catalogue et les sauvegardes lors d’une désinstallation standard.

## Validation et réexamen

Valider installation propre, usage hors connexion après préparation, mise à niveau et désinstallation. Réexaminer la distribution si un composant ne peut être redistribué.

[Tâches du plan](../action-plan/implementation-plan.md) — DIST-004, DIST-005, DIST-006, DIST-007, DIST-008.
