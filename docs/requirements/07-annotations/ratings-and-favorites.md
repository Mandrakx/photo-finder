# REQ-ANN-003 — Notes et favoris

**V1 · MUST** · Spécifié

Attribuer une note entière de 0 à 5 étoiles et marquer une photo comme favorite indépendamment de sa note.

## Critères d’acceptation

- [ ] La note zéro se distingue de l’absence de note. Une valeur hors plage est refusée.
- [ ] Ajouter puis retirer le statut favori conserve la note initiale.
- [ ] Depuis une photo sélectionnée dans la galerie ou affichée dans la visionneuse, l’utilisateur peut activer ou retirer le statut favori par une commande clairement identifiable (icône ou libellé) ; l’état courant est visible et la modification est persistée dans le catalogue.
- [ ] Un filtre combinant favoris et note minimale ne retourne que les photos répondant aux deux conditions.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ANN-003
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
