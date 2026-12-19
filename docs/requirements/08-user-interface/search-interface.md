# REQ-UI-004 — Barre unique et filtres modifiables

**V1 · MUST** · Spécifié

Afficher les critères reconnus sous forme de filtres que l’on peut modifier ou retirer au clavier ou à la souris sans ressaisir la phrase.

Permettre de choisir des tags et des personnes confirmées tout en gardant la phrase libre dans la barre. Indiquer quand la description d’une scène contribue au rapprochement.

## Critères d’acceptation

- [ ] L’utilisateur peut corriger une personne ou un lieu ambigu sans perdre les autres critères.
- [ ] Une réponse tardive à la requête précédente ne remplace jamais les résultats d’une nouvelle saisie.
- [ ] Un message distingue une recherche en cours, une analyse partielle et une absence de résultat. Réinitialiser retire tous les filtres.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · UI-007, UI-008, INT-004
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0018](../../adr/0018-natural-language-search.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
