# REQ-ADM-005 — Installation et maintenance Windows

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — DIST-004, DIST-005, DIST-006, DIST-007, DIST-008, DIST-009, DIST-010
- ADR — ADR-0003, ADR-0019, ADR-0020

Fournir un installateur Windows x64 comprenant le processus IA et son environnement Python isolé. Documenter les prérequis système, le matériel compatible, l’espace nécessaire, l’installation des modèles et les attributions. Détecter les dépendances manquantes avant activation des fonctions concernées.

## Critères d’acceptation

- [ ] Sur un poste sans Python de développement, l’installation ouvre la galerie et explique la configuration de CUDA et des modèles.
- [ ] La mise à niveau sauvegarde le catalogue avant migration et conserve les préférences.
- [ ] La désinstallation ne touche jamais aux sources et conserve le catalogue utilisateur par défaut.
- [ ] Quand les modèles et les données de lieux sont installés, un démarrage hors ligne permet l’analyse et la recherche.
