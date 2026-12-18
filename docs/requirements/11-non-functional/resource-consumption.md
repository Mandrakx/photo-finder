# REQ-NFR-007 — Maîtrise des ressources

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — AI-007, AI-008, AI-011, IDX-002, IDX-009, QA-011
- ADR — ADR-0003, ADR-0012, ADR-0013, ADR-0015, [ADR-0034](../../adr/0034-background-scheduling.md)

Borner séparément les lectures réseau simultanées, le nombre d’images en mémoire, les lots GPU et le volume du cache. Afficher l’utilisation et permettre de régler la limite du cache et la concurrence NAS.

## Critères d’acceptation

- [ ] Une politique configurable et désactivable s’applique aux calculs lourds CPU et GPU, notamment la reconnaissance des visages. Vérifier séparément faible utilisation, horaires hebdomadaires et cumul des deux conditions.
- [ ] Dès qu’une condition cesse d’être remplie, finir le lot en cours et suspendre avant le suivant. Reprendre au prochain moment admissible sans doublon et sans lever une pause manuelle.
- [ ] Une nomination reste enregistrable à tout moment. La recherche différée est visible et la consultation des résultats indexés reste disponible.

- [ ] Une limite NAS fixée à une lecture par source est respectée pendant une indexation parallèle.
- [ ] Lorsque le cache atteint son quota, évincer uniquement les dérivés régénérables appartenant à l’application.
- [ ] Si l’espace libre devient insuffisant, suspendre les travaux concernés et signaler la cause sans utiliser le dossier source comme repli.
