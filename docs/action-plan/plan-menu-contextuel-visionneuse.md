# Menu contextuel de la visionneuse

Le lanceur suit [U11.2 et U11.12 à U11.14](plan-action-unique.md#solde-de-livraison). Les critères et recettes ci-dessous servent à valider ces lots.

Ce plan couvre les critères ajoutés à [REQ-UI-003](../requirements/08-user-interface/photo-viewer.md) et à [REQ-ANN-003](../requirements/07-annotations/ratings-and-favorites.md). Il s’appuie sur la visionneuse existante et le catalogue des [albums virtuels](../requirements/07-annotations/albums.md).

## Point de départ

[`PhotoViewer.tsx`](../../src/components/PhotoViewer.tsx) dispose déjà d’un éditeur d’attribution des visages et affiche des régions d’objets lorsqu’elles sont disponibles. [Le dépôt de préférences](../../crates/catalog/src/preferences.rs) stocke le favori indépendamment de la note et permet de filtrer les favoris. [Le dépôt d’albums](../../crates/catalog/src/albums.rs) sait créer et lister les albums et associer une photo. Ces capacités du catalogue restent à relier au parcours utilisateur. Les entrées « Favoris » et « Albums » figurent déjà dans [la navigation](../../src/components/LibraryNavigation.tsx).

## Lots à réaliser

| Lot | Prérequis | Chemins à réserver | Charge indicative |
|---|---|---|---|
| VC-01 · Menu | [UI-005](implementation-plan.md#ui-005) | Visionneuse et styles associés | 0,5 j |
| VC-02 · Favoris | VC-01 et [ANN-003](implementation-plan.md#ann-003) | Préférences Tauri, liaison React, galerie et navigation | 1 j |
| VC-03 · Albums | VC-01 et [ANN-004](implementation-plan.md#ann-004) | Albums du catalogue, commandes Tauri et modale | 1 à 1,5 j |
| VC-04 · Personnes | VC-01 et parcours de [INT-005](implementation-plan.md#int-005) | Visionneuse et éditeur de personne | 0,5 à 1 j |
| VC-05 · Objets | VC-01 et parcours de [INT-006](implementation-plan.md#int-006) | Visionneuse, régions d’objets et annotations | 1 à 1,5 j |
| VC-06 · Recette | VC-02 à VC-05 | Recette Windows et suivi | 0,5 à 1 j |

Avant le développement, A0 confirme les prérequis, le budget et l’heure de fin, puis réserve les chemins dans le [registre](agent-coordination.md) et attribue une branche et un worktree au lot. Répartir les lots uniquement après avoir isolé les chemins partagés, notamment la visionneuse et l’enregistrement des commandes Tauri. A0 rattache les preuves aux critères après revue.

### VC-01 · Ouvrir et fermer le menu

- [ ] Ouvrir le menu applicatif au clic droit sur l’image active. Placer le menu dans la zone visible et proposer l’étoile, « Ajouter à un album », « Identifier une personne » et « Identifier un objet ».
- [ ] Fermer le menu au clic extérieur et à Échap. À la fermeture, garder la photo affichée, son zoom et son déplacement. Un changement de photo ferme le menu de la photo précédente.

Rejeu U11.2 sur `5bb5078`. Build et suite Node de 33 succès avec le test Chromium ignoré par défaut (`Integration-2e9b8bc0-0ddd-465f-8fb0-4d054ea63835.log`, `Integration-5c2aed31-6c10-482e-91cd-2345ee319c80.log`). Avec le navigateur activé, Chrome et Edge expirent à l’entrée en plein écran avant l’assertion sur les raccourcis (`Recette-87613f2c-42bc-4ecf-9807-68eaae9d11e5.log`, `Recette-5364f048-183d-435e-8320-e9bac4c4b36e.log`). La recette native charge la galerie de copies et atteint la visionneuse, puis la sonde DOM sur le port local 49382 refuse la connexion, y compris au rejeu avec l’argument WebView2 explicite (`Recette-fa152750-f5be-4d8c-9321-90506f5133db.log`, `Recette-521f3c51-3edb-4f1e-a8f7-8671a9c14be0.log`). Reprendre l’initialisation de la sonde et le relevé de la géométrie native après Échap. Aucun original utilisé.

Rejeu U11.2 sur `9563b32` (`81b1d77` préparé). Build et 34 tests Node réussis avec Chromium 1179. Maintenir Échap après fermeture du menu conserve la visionneuse, la photo, le zoom et le déplacement en fenêtre et en plein écran (`Integration-25f7acfe-f9ce-4121-aab8-39a09339286e.log`, `Integration-f691c2c2-39d2-40d5-8f20-b0d88090f48c.log`). La recette WebView2 ouvre la visionneuse sur copies, puis le port local 49382 refuse la connexion de la sonde DOM (`Recette-03679b67-11aa-4f9c-9940-45b9d0a5621f.log`). Reprendre la sonde native avant de comparer le rectangle de l’image, la taille et le plein écran pendant le maintien d’Échap. Aucun original utilisé.

Rejeu U11.2 sur `71da890` (`fe60a61` préparé). Build et 39 tests Node réussis, avec VC-01 dans Chromium 1179 (`Integration-976dfa64-e5e1-4be4-8ad6-2a9ffbc4f0a7.log`, `Integration-70a98144-07cc-47c5-bd3a-49280fbabbbf.log`). Le diff garde la visionneuse ouverte lorsqu’une demande d’annulation suit la fermeture du menu pendant le même appui sur Échap. La sonde DOM sur le port 49382 refuse la connexion (`Recette-39643c80-ae5c-4eb9-a4ff-e7c99cf178ad.log`). Le rejeu par UI Automation confirme l’ouverture et la fermeture du menu aux quatre coins et au centre en fenêtre avec cadrage stable, puis reproduit le changement de rectangle au premier Échap en plein écran (`Recette-c0ccb38e-5f06-44b2-9b76-1af87c515d2d.log`). Le test atteint la visionneuse et ouvre le menu. Reprendre avec une capture du plein écran, des dimensions de fenêtre et du rectangle de l’image avant et après le même Échap. Les raccourcis Menu et Maj+F10 restent à qualifier sous WebView2. Essais sur copies isolées.

### VC-02 · Ajouter ou retirer un favori

- [ ] Relier la lecture et la modification des préférences au catalogue par les commandes Tauri nécessaires. Modifier le seul champ favori en respectant la révision du catalogue.
- [ ] Afficher une étoile pleine ou vide dans le menu, avec un libellé et un état accessibles. Un clic applique directement le changement. En cas d’échec, afficher l’état confirmé et permettre de réessayer.
- [ ] Donner aussi accès à la commande depuis la sélection de la galerie. Relier la section « Favoris » au filtre du catalogue et actualiser la liste après un ajout ou un retrait.

### VC-03 · Ajouter à un album

- [ ] Proposer les albums existants et ajouter la photo active à l’album choisi. Réutiliser l’ajout idempotent du catalogue.
- [ ] Si la liste est vide, ouvrir directement la modale de création. Demander le nom et garder la modale ouverte si le nom est vide, si l’enregistrement échoue ou si l’association n’a pas abouti.
- [ ] Créer l’album et l’association dans une opération atomique. Après succès, fermer la modale et reprendre l’affichage de la même photo. Annuler ferme la modale et reprend la visionneuse.

### VC-04 · Identifier une personne

- [ ] Ouvrir le parcours Visages de la photo active depuis le menu. Si plusieurs visages sont visibles, laisser choisir le visage à attribuer. Réutiliser la sélection ou le dessin d’une zone déjà disponibles selon le cas.
- [ ] Réutiliser l’éditeur pour choisir une personne existante ou créer une personne et lui attribuer le visage. Actualiser le libellé de la zone après confirmation. L’annulation ramène à la photo.

### VC-05 · Identifier un objet

- [ ] Ouvrir le parcours Objets sur la photo active. Permettre de choisir la région visée ou de la délimiter manuellement lorsqu’elle n’a pas été détectée. S’appuyer sur les [annotations de régions](../requirements/07-annotations/manual-annotations.md).
- [ ] Proposer le libellé de la région lorsqu’il existe et permettre de le confirmer ou de le corriger. Enregistrer l’identification pour cette région dans le catalogue et l’afficher dans la visionneuse. Une identification manuelle reste accessible lorsque l’analyse est indisponible.

### VC-06 · Valider dans l’application Windows

- [ ] Vérifier le clic droit au centre et au bord de l’image, la fermeture hors du menu et la conservation de la photo et du zoom.
- [ ] Ajouter puis retirer un favori, contrôler la section « Favoris », relancer l’application et vérifier la persistance et la conservation de la note initiale.
- [ ] Avec un profil sans album, créer un album depuis la photo et contrôler son appartenance dès la fermeture de la modale. Rejouer avec un album existant, un ajout répété, une annulation et un échec d’enregistrement.
- [ ] Sur une photo de recette avec plusieurs régions, confirmer une personne et un objet, puis rouvrir la photo pour vérifier la persistance et l’association aux bonnes régions. Rejouer le parcours manuel sans détection disponible.
- [ ] Utiliser un profil de recette et des images synthétiques ou des copies isolées. Comparer les noms, tailles, dates et empreintes des fichiers avant et après. Les écritures du parcours vont dans le catalogue applicatif, conformément à [REQ-SEC-001](../requirements/11-non-functional/original-files-immutability.md) et à [ADR-0020](../adr/0020-original-files-immutability.md).
