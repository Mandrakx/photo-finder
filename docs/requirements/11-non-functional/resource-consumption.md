# REQ-NFR-007 — Maîtrise des ressources

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — AI-007, AI-008, IDX-002, IDX-009, QA-011
- ADR — ADR-0003, ADR-0012, ADR-0013, ADR-0015

Borner séparément les lectures réseau simultanées, le nombre d’images en mémoire, les lots GPU et le volume du cache. Afficher l’utilisation et permettre de régler la limite du cache et la concurrence NAS.

## Critères d’acceptation

- [ ] Une limite NAS fixée à une lecture par source est respectée pendant une indexation parallèle.
- [ ] Lorsque le cache atteint son quota, évincer uniquement les dérivés régénérables appartenant à l’application.
- [ ] Si l’espace libre devient insuffisant, suspendre les travaux concernés et signaler la cause sans utiliser le dossier source comme repli.
