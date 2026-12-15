# REQ-ANN-001 — Édition des fiches et des régions

**V1 · MUST** · Spécifié

Saisir un titre, une description, une date corrigée et des notes sur des zones rectangulaires de la photo orientée. Conserver les valeurs initiales.

Le catalogue conserve les rectangles en coordonnées normalisées de l’image orientée et les rattache au contenu de l’emplacement. Un changement de contenu masque les anciennes zones. Une réindexation du même contenu conserve leur position, y compris au zoom dans la visionneuse. La date manuelle de prise de vue est un jour calendaire ISO. Son retrait rétablit la date extraite du catalogue.

## Critères d’acceptation

- [ ] Les accents et retours à la ligne restent lisibles après redémarrage. La saisie fonctionne avec l’original hors ligne et une fiche existante.
- [ ] Corriger la date modifie les filtres et la chronologie. Effacer la correction restaure la valeur extraite si elle existe.
- [ ] Une région conserve sa position relative pendant le zoom et la réindexation d’un contenu inchangé.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · ANN-001, ANN-006, SEC-007, INT-008
- ADR · [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
