# Revue documentaire du 13 décembre 2026

[Plan](implementation-plan.md) · [Dépendances](dependencies.md) · [Matrice](../requirements/traceability-matrix.md) · [Registre des ADR](../adr/README.md)

## Contrôles de structure

| Contrôle | Constat à la création |
|---|---|
| Référentiel | 74 exigences dans 13 domaines, dont 2 fiches V2 |
| Architecture | 20 ADR, dont 16 acceptés et 4 propositions expérimentales |
| Traçabilité | Chaque fiche est reliée à au moins une tâche et chaque tâche à une exigence et une décision |
| Avancement | 161 cases V1 et 6 cases V2, toutes ouvertes |
| Ordonnancement | Graphe sans cycle. DIST-010 dépend directement ou indirectement des 152 autres tâches V1 et d’aucune tâche V2 |
| Démarrage | ARCH-001, ARCH-003 et SEC-001 sont indépendantes |
| Coût de la géographie | Traitement local prévu, 0 € de services visés. Le plafond strict de moins de 50 € sur 60 000 photos est contrôlé par GEO-010 et QA-008 |

## Points résolus en revue croisée

- Le contrat de fichiers impose une nouvelle vérification de la destination si un lecteur change de cible. La perte du NAS permet de poursuivre uniquement les écritures dont l’isolation reste démontrée.
- CAT-002 attend SEC-005 pour protéger les migrations. DIST-006 exige le contrôle des licences et des empreintes. INT-004 attend les filtres par lieu et rayon.
- La reconnaissance de lieux déduits des images reste en V2. Une position manuelle demeure possible en V1.
- Les renvois Markdown locaux et les ancres de tâches font partie du contrôle documentaire.

## Limites

Cette livraison prépare l’implémentation. Aucune mesure de performance, validation de modèle ni preuve d’intégrité en fonctionnement n’est acquise. Les tâches SEC-011 à SEC-015 et QA-012 bloquent la livraison du logiciel en l’absence de preuves.

Les trois missions de rédaction ont reçu respectivement 20 000, 25 000 et 18 000 tokens maximum demandés pour 10, 12 et 10 minutes. Chaque revue disposait de 5 000 tokens et de 4 minutes. Les missions se sont terminées avant leurs échéances. L’outil de délégation ne fournit pas de plafond matériel ni de décompte vérifiable des tokens par agent.
