# REQ-ADM-001 — Sauvegarde quotidienne du catalogue

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — DIST-001, SEC-004
- ADR — ADR-0005, ADR-0017, ADR-0020

Créer une sauvegarde cohérente au premier démarrage de la journée puis chaque jour si l’application reste ouverte. Utiliser l’API de sauvegarde SQLite pour intégrer les transactions validées en mode WAL. Conserver catalogue, réglages utiles, annotations et décisions manuelles dans un espace local validé hors sources. Les originaux et caches régénérables sont exclus.

Le format local `.pfb` contient un manifeste versionné, un instantané SQLite et les réglages JSON. Le manifeste enregistre l’horodatage UTC, la version de schéma, la taille et le SHA-256 de chaque membre. Le format utilise deux membres fixes et ne stocke aucun chemin d’archive. La vérification contrôle les deux membres avant de les rendre disponibles. La sauvegarde quotidienne raisonne en jours UTC et crée chaque archive sous un nom libre dans une destination validée.

## Critères d’acceptation

- [ ] Une transaction en cours ne laisse aucune donnée partielle dans la sauvegarde.
- [ ] Chaque archive terminée inclut une date, une version de schéma et une empreinte par élément.
- [ ] Après manque d’espace ou interruption, la dernière sauvegarde valide reste disponible. L’interface indique l’échec et permet une relance.
- [ ] Un répertoire de sauvegarde recouvrant une source, y compris via un alias, est refusé.
