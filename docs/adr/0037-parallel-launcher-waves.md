# ADR-0037 — Préparer des lots indépendants de plusieurs jalons

**Statut** — Retenu pour PLAN-EXEC-COUVERTURE.

Le plan unique conserve un objectif prioritaire pour chaque session A0. Une mission de prérequis, une recette Windows ou une préparation isolée peuvent laisser des créneaux inutilisés alors que d’autres jalons disposent de lots prêts.

Avec `-Parallele`, la table des réservations permet d’utiliser les créneaux disponibles pour des lots des jalons suivants. Une ligne engage A0 à déclarer tous les prérequis du lot ainsi que ses chemins et ressources. Le lanceur valide les dépendances dans Git, vérifie les conflits entre chemins et ressources, et s’arrête à la première action séquentielle dans chaque jalon. Tant qu’U00 est ouvert, seuls ses lots peuvent entrer dans une vague.

Les agents préparent au maximum trois propositions sur la même base Git. La session A0 traite l’objectif prioritaire et vérifie puis intègre une proposition à la fois. Les validations des différents jalons sont comptées à partir des preuves intégrées dans Git. Les recettes sur poste Windows au premier plan et les intégrations qui modifient des fichiers communs passent en séquence.

[ADR-0036 · Pilotage local](0036-local-launcher-control.md) · [Contrat du lanceur](../requirements/lanceur-plan-unique.md#préparation-parallèle) · [Lots exécutables](../action-plan/implementation-parallele.md#lots-exécutables-par-le-lanceur)
