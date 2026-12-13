# REQ-AI-001 — Traitement des images par lots

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — AI-003, AI-008, AI-009, INT-003
- ADR — ADR-0003, ADR-0004, ADR-0015, ADR-0020

Rust prépare une image orientée à partir d’un flux en lecture seule. Le processus Python reçoit une référence temporaire au dérivé et calcule les résultats demandés. Rust valide puis enregistre chaque résultat sous la clé (photo, révision du contenu, analyse, version du modèle). Les recherches interactives passent avant le prochain lot de fond.

## Critères d’acceptation

- [ ] Un lot comportant une image illisible enregistre les autres résultats et signale l’échec individuel.
- [ ] Une réponse tardive pour une ancienne révision ne remplace jamais l’analyse courante.
- [ ] Après une interruption, la reprise ignore les résultats déjà validés et ne duplique ni détection ni vecteur.
- [ ] Une recherche lancée pendant une indexation démarre au plus tard à la fin du lot en cours, hors chargement du modèle.
