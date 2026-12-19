# REQ-UI-009 — Association rapide et en masse des visages

**V1 · SHOULD** · Spécifié

Offrir dans l’écran « Personnes » un mode de tri moderne et fluide permettant de sélectionner rapidement plusieurs visages à la souris et de les associer à une personne existante ou nouvelle en un minimum de clics, sans décalage de mise en page et sans quitter la grille.

Cette exigence complète [REQ-UI-005 — Galerie des personnes](people-browser.md) et [REQ-FAC-005 — Correction des visages](../04-face-recognition/manual-corrections.md). La validation humaine reste obligatoire pour toute identité ([ADR-0008](../../adr/0008-face-recognition.md), [ADR-0032](../../adr/0032-face-identities.md)). Les fichiers originaux restent strictement en lecture seule ([REQ-SEC-001](../11-non-functional/original-files-immutability.md)).

## Critères d’acceptation

### Sélection fluide à la souris et au clavier
- [ ] Chaque visage détecté est affiché sous forme de carte portrait lisible (au moins 88×88 px) entièrement cliquable, sans obliger à viser une case à cocher isolée.
- [ ] Maintenir le bouton gauche enfoncé et passer la souris sur plusieurs cartes les sélectionne en continu (« pinceau de sélection »). Si la première carte touchée est déjà sélectionnée, le geste désélectionne en continu les cartes survolées.
- [ ] Cliquer-glisser dans l’espace libre de la grille trace un rectangle de sélection (lasso) qui sélectionne l’ensemble des visages intersectés.
- [ ] `Shift + clic` sélectionne une plage continue de visages. `Échap` vide la sélection active.
- [ ] La sélection est transversale : l’utilisateur peut sélectionner simultanément des visages issus de plusieurs groupes d’inconnus ainsi que des visages isolés.
- [ ] Chaque groupe de visages inconnus propose des actions rapides en un clic : « Tout sélectionner » et « Inverser la sélection ».
- [ ] Le survol prolongé d’une carte (ou la touche `Espace` sur le visage survolé/focalisé) affiche un aperçu contextuel de la photo entière avec le cadre du visage mis en évidence, sans quitter la grille ni perdre la sélection en cours.

### Association rapide en un à deux gestes
- [ ] Dès qu’au moins un visage est sélectionné, une barre d’action flottante fixe apparaît en bas de l’écran sans déplacer le contenu de la grille.
- [ ] Avant toute confirmation, la barre affiche distinctement le nombre de visages sélectionnés et le nombre de photos distinctes concernées, ainsi que la personne cible.
- [ ] La barre propose les personnes récemment ou fréquemment associées sous forme de pastilles cliquables avec portrait, permettant une association en un clic.
- [ ] La barre intègre un champ unique « Rechercher ou créer une personne… » (focus clavier possible via `Entrée`) : la saisie filtre instantanément les personnes existantes (en distinguant les homonymes par leur portrait) ; si le nom saisi n’existe pas, valider propose directement « Créer "<Nom>" et associer (N visages) ».
- [ ] La barre permet également de masquer/ignorer en masse les visages sélectionnés (faux positifs ou passants) sans toucher aux autres visages des mêmes photos.

### Rail latéral fixe, glisser-déposer et pinceau d’identité
- [ ] Un rail latéral fixe présente les personnes connues avec un champ de filtre instantané et un bouton « + Nouvelle personne ».
- [ ] L’utilisateur peut glisser-déposer sa sélection courante (ou un groupe entier) directement sur une personne du rail latéral pour l’associer, ou sur la zone « + Nouvelle personne » pour créer et associer.
- [ ] L’utilisateur peut activer un mode « Pinceau d’identité » en épinglant une personne du rail : les visages cliqués ou balayés sont pré-marqués pour cette personne, puis enregistrés en une seule validation explicite affichant le récapitulatif (visages, photos distinctes et identité cible).

### Traitement en masse de la vue « À vérifier »
- [ ] La vue « À vérifier » présente les propositions automatiques en grille visuelle de portraits regroupés par personne suggérée, sans obliger à ouvrir la visionneuse photo par photo.
- [ ] Pour chaque personne suggérée, l’utilisateur peut confirmer tout le lot en un clic, ou sélectionner par clic/balayage des visages précis pour les confirmer, les rejeter ou les réattribuer en masse.
- [ ] L’ouverture dans la visionneuse reste disponible à la demande pour inspecter un cas ambigu.

### Retour immédiat, annulation et intégrité
- [ ] Après une association ou un masquage en masse, la grille se met à jour immédiatement sans perte de position de défilement et affiche une notification temporaire avec une action « Annuler » (`Ctrl+Z`) permettant de revenir à l’état précédent.
- [ ] Annuler une action ou un geste en cours laisse les personnes et associations inchangées. Aucun score de similarité ne confirme jamais une identité sans action humaine.
- [ ] Toutes les opérations sont accessibles au clavier et écrivent uniquement dans le catalogue applicatif ; les dossiers sources et photographies originales ne subissent aucune modification.

## Traçabilité

- [Plan détaillé](../../action-plan/plan-association-rapide-visages.md) · FB-01 à FB-08
- [REQ-UI-005 — Galerie des personnes](people-browser.md) · [REQ-FAC-004 — Identités et homonymes](../04-face-recognition/person-management.md) · [REQ-FAC-005 — Correction des visages](../04-face-recognition/manual-corrections.md)
- ADR · [ADR-0002](../../adr/0002-rust-tauri-react.md), [ADR-0008](../../adr/0008-face-recognition.md), [ADR-0014](../../adr/0014-non-destructive-annotations.md), [ADR-0020](../../adr/0020-original-files-immutability.md), [ADR-0032](../../adr/0032-face-identities.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
