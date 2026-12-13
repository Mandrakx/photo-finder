# REQ-AI-004 — Migration des analyses

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — AI-005, CAT-007, SRC-004, FAC-005
- ADR — ADR-0006, ADR-0016

Versionner le modèle, le prétraitement, la dimension des vecteurs et la métrique. Construire séparément l’index cible et enregistrer les étapes validées. Pendant la migration, interroger l’ancien index avec son encodeur compatible.

## Critères d’acceptation

- [ ] Un changement limité au détecteur d’objets ne relance pas les analyses faciales ou sémantiques.
- [ ] Un arrêt en cours de reconstruction conserve l’index actif et permet de reprendre la migration.
- [ ] Ne basculer qu’après rapprochement des identifiants, couverture et dimensions, en tenant compte des modifications intervenues pendant la migration.
- [ ] Les noms, exclusions, associations validées et corrections manuelles survivent à la bascule. Les correspondances incertaines sont présentées pour révision.
