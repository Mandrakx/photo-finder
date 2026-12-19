# REQ-UI-003 — Visionneuse et détails

**V1 · MUST** · Spécifié

Ouvrir une photo en plein écran avec zoom, déplacement, navigation au clavier et accès aux métadonnées. Proposer de révéler le fichier dans l’Explorateur.

Proposer « Analyser la photo » dans les détails de la sélection et dans la visionneuse. Cette action lance la détection locale des visages et la production de mots-clés à partir des objets et scènes de la photo active. Les noms confirmés et les mots-clés sont enregistrés dans le catalogue applicatif.

## Critères d’acceptation

- [ ] Les flèches suivent l’ordre de la galerie filtrée. Échap rétablit le focus sur la fiche courante.
- [ ] Les zones de visages, d’objets et d’annotations sont masquables et suivent le zoom. Les transformations d’affichage restent virtuelles.
- [ ] Hors ligne, la meilleure miniature disponible est identifiée comme aperçu. L’accès à l’original est indiqué indisponible.
- [x] Le panneau distingue les valeurs extraites, suggérées, corrigées et absentes. Une date de fichier affichée en secours est identifiée comme telle.
- [ ] L’action analyse la photo active uniquement. L’avancement, le résultat vide et l’analyse indisponible sont distinguables. Changer de photo conserve chaque résultat sur la fiche analysée.
- [ ] Pour chaque visage détecté, le panneau permet de confirmer une personne connue sur la zone correspondante. Le panneau de mots-clés présente les libellés suggérés par le moteur et permet l’ajout manuel.
- [ ] Un clic droit sur la photo dans la visionneuse ouvre un menu contextuel permettant d’ajouter ou de retirer la photo des favoris, de l’ajouter à un album et d’identifier une personne ou un objet.
- [ ] Le menu contextuel se ferme lorsqu’on clique en dehors. Son étoile de favori a deux états visuels, sélectionné et non sélectionné ; un clic bascule immédiatement le statut favori de la photo.
- [ ] L’action d’ajout à un album permet de choisir un album existant. Si aucun album n’existe, une modale demande son nom et le crée ; la photo active y est immédiatement ajoutée, puis la modale se ferme et la visionneuse reprend son affichage.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · UI-005, UI-006, INT-002, INT-005, INT-006, INT-011
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0013](../../adr/0013-thumbnail-cache.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
