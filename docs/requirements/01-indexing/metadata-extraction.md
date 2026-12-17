# REQ-IDX-005 — Lecture des métadonnées

**V1 · MUST** · Spécifié

Lire localement EXIF, IPTC et XMP avec ExifTool en mode lecture. Séparer valeurs extraites, valeurs affichées et corrections.

## Critères d’acceptation

- [ ] La fiche expose date de prise de vue, décalage horaire disponible, appareil, objectif, ouverture, vitesse, sensibilité, orientation, GPS et mots-clés présents.
- [ ] En l’absence de date de prise de vue, une date de fichier utilisée en secours est identifiée comme telle. Aucun fuseau absent n’est inventé.
- [ ] Une métadonnée illisible reste inconnue sans empêcher l’affichage du reste de la fiche. Aucune réécriture ni création de fichier annexe dans la source.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-005, INT-014, SEC-006, SEC-011
- ADR · [ADR-0010](../../adr/0010-local-geocoding.md), [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
