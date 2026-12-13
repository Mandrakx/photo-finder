# REQ-NFR-004 — Isolation et contrôle des accès

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — SEC-002, SEC-003, SEC-004, SEC-005, SEC-006, QA-014
- ADR — ADR-0001, ADR-0004, ADR-0020

Réserver le catalogue et ses dérivés au profil Windows courant. Utiliser les droits du compte pour le NAS sans stocker de mot de passe dans le catalogue. Rust contrôle les capacités accordées à l’interface et aux processus d’analyse. Respecter [REQ-SEC-001](original-files-immutability.md).

## Critères d’acceptation

- [ ] Une commande inconnue, un identifiant non résolu ou un paramètre hors contrat est rejeté avant toute opération sur fichier.
- [ ] Les outils tiers ne disposent pas de droits de modification des sources. L’interface ne peut exécuter de commande système arbitraire.
- [ ] La vérification des permissions et des destinations s’applique également aux caches, archives et fichiers temporaires.
