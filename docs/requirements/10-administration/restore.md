# REQ-ADM-002 — Restauration du catalogue

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — DIST-002, QA-010, SEC-010
- ADR — ADR-0005, ADR-0017, ADR-0020

Après sélection et confirmation, contrôler les empreintes, les chemins internes et la compatibilité du schéma dans un espace isolé. Suspendre les écritures, sauvegarder l’état courant, migrer la copie si nécessaire puis remplacer uniquement les données applicatives validées. Réconcilier les index dérivés à la reprise.

## Critères d’acceptation

- [ ] Une archive altérée, plus récente que le schéma pris en charge ou comportant un chemin sortant de l’espace contrôlé est refusée avant la bascule.
- [ ] En cas d’interruption de la bascule, le redémarrage récupère un catalogue cohérent.
- [ ] Les annotations et groupes validés réapparaissent même avec un NAS déconnecté. Aucune restauration ne crée ni ne remplace de fichier dans une source.
