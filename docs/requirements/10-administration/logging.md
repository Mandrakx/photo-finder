# REQ-ADM-003 — Journalisation locale

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-009, DIST-003, QA-014
- ADR — ADR-0001, ADR-0015, ADR-0020

Enregistrer dans l’espace applicatif l’heure UTC, le niveau, le composant, l’identifiant de corrélation opaque et le code d’événement. Limiter la taille par rotation à cinq fichiers de 5 Mio maximum, journal actif compris.

## Critères d’acceptation

- [ ] Des erreurs simulées incluant un chemin UNC, un nom de personne ou des coordonnées ne révèlent aucune de ces données dans les journaux.
- [ ] Aucune photographie, empreinte faciale, requête utilisateur, donnée d’authentification ou sortie brute d’un outil tiers n’est enregistrée.
- [ ] La rotation ne touche que les journaux applicatifs. Une panne de journalisation laisse la galerie utilisable.
