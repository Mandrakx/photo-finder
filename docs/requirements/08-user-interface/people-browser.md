# REQ-UI-005 — Galerie des personnes

**V1 · MUST** · Spécifié

Présenter les groupes nommés, les inconnus et les suggestions à vérifier avec couvertures, noms et effectifs.

Pour chaque personne connue, afficher les photos associées automatiquement dans une vue « À vérifier ». Montrer la zone de visage à l’origine du rapprochement et permettre la sélection d’une ou plusieurs photos.

## Critères d’acceptation

- [ ] Depuis « Personnes », l’utilisateur peut créer une personne en saisissant son nom, même sans visage déjà associé. La nouvelle personne apparaît dans la liste.
- [ ] Depuis la liste des visages inconnus, l’utilisateur peut sélectionner un ou plusieurs visages et les associer à une personne existante, ou créer une personne par cette action et lui donner un nom.
- [ ] Avant confirmation, l’interface montre le nombre de visages sélectionnés et la personne cible. La confirmation ne touche qu’aux visages sélectionnés, même si d’autres visages figurent sur les mêmes photos.
- [ ] Après confirmation, les visages sélectionnés apparaissent dans la personne choisie comme identifications confirmées. La personne et ses associations restent présentes après redémarrage.
- [ ] Annuler la création ou l’association ne change ni les personnes ni les associations existantes. Un score de similarité seul ne confirme jamais une identité.
- [ ] Distinguer le nombre de visages du nombre de photos distinctes. Ouvrir un groupe affiche les visages dans leur contexte.
- [ ] Avant fusion ou séparation, l’utilisateur voit les groupes et le nombre de visages concernés et peut annuler.
- [ ] Sélectionner deux fiches de personnes donne accès à « Fusionner ». L’aperçu indique les deux noms et le nombre de photos distinctes après fusion. L’utilisateur choisit l’identité à conserver avant de confirmer.
- [ ] Sélectionner plusieurs personnes propose de retrouver leurs photos communes.
- [ ] Dans « À vérifier », confirmer, rejeter ou réattribuer les associations des photos sélectionnées agit uniquement sur les visages concernés. Les autres personnes sur les mêmes photos conservent leurs identifications.
- [ ] Après confirmation, l’association apparaît parmi les identifications validées. Après rejet ou réattribution, la vue reflète la correction. Les fichiers sources restent en lecture seule.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · INT-005, FAC-007, FAC-008, FAC-009 · [Plan d’association rapide](../../action-plan/plan-association-rapide-visages.md)
- Complété par [REQ-UI-009 — Association rapide et en masse des visages](face-bulk-association.md)
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0008](../../adr/0008-face-recognition.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
