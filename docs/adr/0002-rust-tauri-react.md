# ADR-0002 — Séparer le moteur Windows et l’interface

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Une galerie de 500 000 photos ne peut ni charger tous les éléments dans la vue, ni monopoliser son fil d’exécution lors de l’indexation.

## Décision

Confier l’orchestration et les accès locaux au moteur Rust de Tauri 2. React et TypeScript affichent une grille virtualisée avec Tailwind CSS. La vue demande des pages et des miniatures par identifiant. Le moteur autorise chaque opération métier. N’exposer aucune commande générique d’écriture, de suppression ou d’exécution de shell.

## Options écartées

Une application Electron impliquerait d’embarquer son propre navigateur. Une interface entièrement native renoncerait à la bibliothèque de composants React retenue.

## Conséquences

La frontière Tauri impose des contrats typés et une gestion explicite des erreurs. Le moteur peut poursuivre les travaux quand l’utilisateur change de vue.

## Validation et réexamen

Vérifier le démarrage et le défilement sur une grande collection. Réexaminer le rendu si la grille ne tient pas la cible sur la machine de référence.

[Tâches du plan](../action-plan/implementation-plan.md) — ARCH-001, ARCH-002, UI-004.
