# REQ-API-002 — Protocole du processus IA

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — ARCH-007, AI-003, AI-004, SEC-006
- ADR — ADR-0003, ADR-0004, ADR-0020

Rust pilote un processus Python local par entrées et sorties standard. Le [schéma V1 des messages](../../../contracts/v1/worker.schema.json) décrit les requêtes et réponses. Chaque trame tient dans une ligne JSON UTF-8 d’au plus 64 Kio, saut de ligne compris. Le worker réserve la sortie standard aux réponses et écrit les diagnostics expurgés sur `stderr`. Une trame trop longue ou incomplète ferme la session. Une trame non interprétable reçoit un diagnostic expurgé sur `stderr` et le worker reprend à la trame suivante.

Les requêtes portent `version`, `id`, `method`, `params`. Les réponses portent la version du protocole utilisée, l’`id` de la requête et exactement un champ `result` ou [`error`](error-handling.md). Les identifiants opaques contiennent de 1 à 64 lettres ASCII, chiffres, tirets ou soulignements. Le moteur génère un identifiant unique pour chaque requête en cours et corrèle les réponses par cet identifiant. Une version incompatible entraîne `VERSION_MISMATCH`. Une méthode ou des paramètres invalides entraînent `INVALID_REQUEST` si l’identifiant est exploitable. L’erreur porte en plus son propre `correlation_id` pour les diagnostics locaux.

```json
{"version":1,"id":"r7","method":"infer","params":{"model":"siglip2","model_version":"v1","items":[{"item_id":"i3","input_ref":"tmp9"}]}}
```

Au démarrage, `hello` reçoit des paramètres vides et retourne les versions, modèles et périphériques disponibles. Le worker de référence implémente cette négociation. `infer` recevra des jetons opaques pour des dérivés temporaires ou le texte à encoder. Son résultat contiendra `model_version` et `items`, chaque élément liant `item_id` à une sortie ou erreur. Rust vérifiera que chaque `item_id` correspond à la requête attendue. Les rectangles sont normalisés sur l’image orientée sous forme `[x,y,largeur,hauteur]` depuis le coin supérieur gauche. Les vecteurs contiennent des nombres finis de dimension conforme au manifeste. [Worker d’inférence](../../action-plan/implementation-plan.md#ai-003) · [Raccordement Rust](../../action-plan/implementation-plan.md#ai-004)

## Critères d’acceptation

- [ ] Une version incompatible bloque l’inférence et laisse le catalogue utilisable.
- [ ] Un élément invalide est isolé. Rust écarte les réponses inconnues, périmées, dupliquées ou de dimension incorrecte.
- [ ] Aucun chemin original ne transite vers le processus. Après arrêt ou expiration du travail, les références sont révoquées et les dérivés temporaires retirés.
