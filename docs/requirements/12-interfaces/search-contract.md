# REQ-API-004 — Recherche et filtres modifiables

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-006, SRC-010, SRC-011, INT-004
- ADR — ADR-0005, ADR-0006, ADR-0018

Au premier appel, `params` contient `query` et une taille `limit` comprise entre 1 et 100. Rust renvoie le texte visuel résiduel `visual_text`, les `filters` résolus (personnes, lieu, intervalle de dates, objets), les suggestions ambiguës, les résultats `items` et `next_cursor`. Chaque résultat expose `photo_id`, une référence de miniature, la disponibilité et un score de classement.

Après édition, envoyer explicitement `filters` et `visual_text` à la place de `query`. Utiliser des identifiants pour les personnes et lieux, un début inclus et une fin exclue pour les dates. Toutes les personnes demandées doivent être présentes. Appliquer les contraintes avant le classement visuel et départager les égalités par `photo_id`.

## Critères d’acceptation

- [ ] Pour « Marie à Rome en 2019 avec un vélo », une personne ou une ville ambiguë reste à confirmer.
- [ ] Retirer un filtre ne le réintroduit pas à la recherche suivante. Un changement de critères réinitialise le curseur.
- [ ] Sur un catalogue stable, le curseur opaque restitue une page sans répétition. Sa valeur est nulle à la dernière page.
