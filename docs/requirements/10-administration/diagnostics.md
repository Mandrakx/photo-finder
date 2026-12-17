# REQ-ADM-004 — Diagnostic local et export volontaire

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — DIST-003, AI-002, QA-011
- ADR — ADR-0001, ADR-0003, ADR-0015, ADR-0020

Présenter versions de l’application, du schéma et des modèles, état de CUDA, espace disponible, files de travaux, dernière sauvegarde et erreurs agrégées. Afficher les sources sous identifiants opaques dans les rapports.

Le rapport expurgé utilise les codes du registre, agrège les erreurs et représente les sources par UUID. Un composant arrêté fournit un état d’indisponibilité explicite. L’export en création exclusive reprend le contenu de l’aperçu.

## Critères d’acceptation

- [ ] Le diagnostic fonctionne lorsque le processus IA est arrêté et signale les composants injoignables.
- [ ] L’utilisateur peut consulter le contenu expurgé puis choisir une destination hors sources pour l’export.
- [ ] Le rapport ne contient ni contenu photographique, ni chemins privés, ni vecteurs, ni coordonnées, ni identifiants de connexion. Il reste local.
