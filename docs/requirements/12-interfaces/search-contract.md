# REQ-API-004 — Recherche et filtres modifiables

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-006, SRC-010, SRC-011, INT-004
- ADR — ADR-0005, ADR-0006, ADR-0018

Au premier appel, `params` contient `query` et une taille `limit` comprise entre 1 et 100. Rust renvoie le texte visuel résiduel `visual_text`, les `filters` résolus (personnes, lieu, intervalle de dates, objets), les suggestions ambiguës, les résultats `items` et `next_cursor`. Chaque résultat expose `photo_id`, une référence de miniature, la disponibilité et un score de classement.

Après édition, envoyer explicitement `filters` et `visual_text` à la place de `query`. Utiliser des identifiants pour les personnes et lieux, un début inclus et une fin exclue pour les dates. Toutes les personnes demandées doivent être confirmées sur la photo. Un filtre exact de tag vise un tag actif du catalogue.

Dans la recherche hybride à raccorder, `visual_text` conserve le texte résiduel pour le plein texte, la proximité avec la description active et la proximité avec l’image. Appliquer les filtres avant la sélection des candidats de chaque source et départager les égalités par `photo_id`. Indiquer quelles sources contribuent au résultat et signaler une couverture partielle. Le détail des champs et leur intégration aux DTO relèvent de SRC-010, SRC-011 et INT-004. [ADR-0035](../../adr/0035-scene-descriptions-in-search.md)

Le [parseur Rust de dates](../../../crates/search/src/dates.rs) transforme une période française en jours calendaires locaux au format `YYYY-MM-DD`. Il reconnaît les années isolées ou introduites par « en », les mois et jours explicites, les intervalles fermés (« de 2019 à 2021 », « du 28 février au 2 mars 2020 ») et les saisons météorologiques. « Été 2022 » produit `2022-06-01` inclus et `2022-09-01` exclu. L’hiver commence en décembre de l’année indiquée. Un intervalle couvre la dernière période citée en avançant sa borne de fin au premier jour suivant.

Une période invalide, plusieurs périodes candidates ou un nombre sans contexte qui pourrait désigner autre chose laissent le texte disponible pour la recherche libre. Après extraction, le texte résiduel conserve les autres termes pour les étapes suivantes de résolution des critères.

Le [parseur Rust de personnes](../../../crates/search/src/people.rs) rapproche les noms et alias fournis par le catalogue, quels que soient la casse et les accents. Il privilégie le nom complet lorsqu’il recouvre un nom plus court. Les personnes identifiées deviennent des identifiants distincts dans `filters.person_ids`. Quand plusieurs identifiants partagent le même nom ou alias, le terme reste dans `visual_text` et les candidats sont proposés dans une suggestion `person`.

## Critères d’acceptation

- [ ] Pour « Marie à Rome en 2019 avec un vélo », une personne ou une ville ambiguë reste à confirmer.
- [ ] Retirer un filtre ne le réintroduit pas à la recherche suivante. Un changement de critères réinitialise le curseur.
- [ ] Sur un catalogue stable, le curseur opaque restitue une page sans répétition. Sa valeur est nulle à la dernière page.
- [ ] Une requête combine tags exacts, identifiants de personnes confirmées et texte résiduel. Un détail de scène peut correspondre via la description active tout en respectant les filtres.
