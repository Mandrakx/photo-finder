# REQ-AI-002 — Utilisation de la RTX 3090

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — AI-002, AI-007, AI-008, AI-010, QA-011
- ADR — ADR-0003, ADR-0015

À l’initialisation, identifier le périphérique CUDA, sa mémoire disponible et les précisions utilisables. Adapter la taille de chaque lot à la mémoire libre. L’inventaire et les annotations doivent rester utilisables si CUDA est indisponible.

## Critères d’acceptation

- [ ] Le diagnostic indique le périphérique utilisé, la taille du lot et la mémoire occupée.
- [ ] En cas de saturation, libérer les ressources du lot puis diviser sa taille par deux, sans descendre sous une image.
- [ ] Si une seule image ne tient pas en mémoire, suspendre l’analyse concernée et proposer une reprise manuelle sans boucle automatique.
- [ ] Sans CUDA, la recherche par métadonnées et la galerie restent accessibles avec une indication claire des fonctions indisponibles.
