# REQ-AI-003 — Installation des modèles locaux

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — AI-005, AI-006, DIST-006, DIST-007
- ADR — ADR-0001, ADR-0003, ADR-0016, ADR-0019

Maintenir un manifeste local indiquant pour chaque modèle sa provenance, sa licence, sa version, sa taille, son empreinte SHA-256 attendue et les paramètres de prétraitement. Télécharger les artefacts uniquement à la demande de l’utilisateur, dans un espace applicatif contrôlé.

## Critères d’acceptation

- [ ] Afficher la taille à télécharger et les conditions de licence avant installation.
- [ ] Un téléchargement incomplet ou dont l’empreinte diverge reste inactif. La version installée continue de fonctionner.
- [ ] Après installation, les analyses redémarrent hors connexion sans requête vers un registre distant.
- [ ] Un modèle manquant désactive uniquement les fonctions dépendantes et peut être installé séparément.
