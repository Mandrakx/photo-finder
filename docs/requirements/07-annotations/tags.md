# REQ-ANN-002 — Mots-clés personnels

**V1 · MUST** · Spécifié

Ajouter et retirer des mots-clés dans le catalogue. Distinguer une saisie humaine, une valeur importée et une suggestion du modèle.

## Critères d’acceptation

- [ ] Les espaces superflus et les différences de casse ne créent pas de doublons sur une fiche.
- [ ] Un mot-clé saisi reste présent après réanalyse des objets et réimport des métadonnées.
- [ ] Depuis la fiche d’une photo, l’utilisateur ajoute un mot-clé même si la photo possède déjà des libellés proposés. Un libellé identique apparaît une seule fois.
- [ ] L’utilisateur peut exclure de ses recherches un libellé importé sans effacer les métadonnées de la photo.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ANN-002, ANN-007, INT-006, SEC-007
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
