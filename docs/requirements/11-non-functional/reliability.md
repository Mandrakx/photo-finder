# REQ-NFR-005 — Résistance aux interruptions

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — IDX-012, IDX-013, CAT-008, QA-009, QA-010
- ADR — ADR-0005, ADR-0011, ADR-0012, ADR-0015

Enregistrer les étapes terminées, reprendre les travaux interrompus de façon idempotente et isoler les erreurs par photographie. Sur un NAS, distinguer fichier absent, source déconnectée et accès refusé.

## Critères d’acceptation

- [ ] Une coupure SMB conserve les entrées, miniatures et annotations disponibles et suspend uniquement les travaux concernés.
- [ ] Après redémarrage, reprendre les tâches interrompues à la dernière étape validée sans doublons. Une pause utilisateur subsiste.
- [ ] Le refus d’accès ou l’échec du décodage d’un fichier n’interrompt pas la suite de l’inventaire.
