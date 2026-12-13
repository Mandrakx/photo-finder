# REQ-API-002 — Protocole du processus IA

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-007, AI-003, AI-004, SEC-006
- ADR — ADR-0003, ADR-0004, ADR-0020

Rust pilote un processus Python local par entrées et sorties standard. Un message JSON UTF-8 par ligne, aucune trace sur la sortie protocolaire. Les requêtes portent `version`, `id`, `method`, `params`. Les réponses reprennent `version` et `id` avec `result` ou [`error`](error-handling.md). Les identifiants sont opaques.

```json
{"version":1,"id":"r7","method":"infer","params":{"model":"siglip2","model_version":"v1","items":[{"item_id":"i3","input_ref":"tmp9"}]}}
```

Au démarrage, `hello` retourne les versions, modèles et périphériques disponibles. `infer` reçoit des références limitées à des dérivés temporaires ou le texte à encoder. Son résultat contient `model_version` et `items`, chaque élément liant `item_id` à une sortie ou erreur. Les rectangles sont normalisés sur l’image orientée sous forme `[x,y,largeur,hauteur]` depuis le coin supérieur gauche. Les vecteurs contiennent des nombres finis de dimension conforme au manifeste.

## Critères d’acceptation

- [ ] Une version incompatible bloque l’inférence et laisse le catalogue utilisable.
- [ ] Un élément invalide est isolé. Rust écarte les réponses inconnues, périmées, dupliquées ou de dimension incorrecte.
- [ ] Aucun chemin original ne transite vers le processus. Après arrêt ou expiration du travail, les références sont révoquées et les dérivés temporaires retirés.
