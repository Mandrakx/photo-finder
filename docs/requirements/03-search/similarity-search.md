# REQ-SRC-005 — Photos visuellement proches

**V1 · MUST** · Spécifié

Depuis une fiche, rechercher les voisins de son vecteur image dans le catalogue et conserver les restrictions choisies.

## Critères d’acceptation

- [ ] L’image de référence est exclue et les correspondances les plus proches apparaissent en premier.
- [ ] La recherche fonctionne avec des vecteurs déjà calculés quand le NAS est déconnecté.
- [ ] L’absence de vecteur affiche le statut de l’analyse et ne provoque pas de nouveau parcours complet.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · SRC-012
- ADR · [ADR-0006](../../adr/0006-vector-search.md), [ADR-0007](../../adr/0007-semantic-search.md), [ADR-0016](../../adr/0016-model-versioning.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
