# ADR-0021 — Proposer les quasi-doublons visuels sans jamais les supprimer

**Statut** — Proposed

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

[REQ-IDX-006](../requirements/01-indexing/duplicate-detection.md) ne couvre que les copies binaires identiques. Une photo redimensionnée, recompressée, exportée en RAW et JPEG, ou prise en rafale reste invisible. [REQ-SRC-005](../requirements/03-search/similarity-search.md) cherche des voisins à la demande depuis une fiche, sans groupe.

## Décision

Calculer une empreinte perceptuelle compacte par contenu décodé et orienté, par exemple un hachage de différence ou de DCT sur 64 bits. Sélectionner les candidats par distance de Hamming faible, puis confirmer avec la distance cosinus des vecteurs d’image déjà calculés pour la recherche ([ADR-0006](0006-vector-search.md)). Seuils mesurés sur un corpus autorisé. Former des groupes proposés, distincts des doublons exacts, avec un score et la raison du rapprochement (taille différente, format différent, rafale).

Désigner une photo « conseillée » par groupe selon résolution, taille de fichier et netteté, sans jamais agir sur les autres. L’utilisateur peut comparer deux photos côte à côte, marquer « pas des doublons » ou « même prise de vue », choisir une photo de référence. Ces décisions sont des corrections humaines du catalogue ([ADR-0014](0014-non-destructive-annotations.md)) : un recalcul ne reforme pas un groupe refusé. Les empreintes vivent dans une base dérivée reconstructible ([ADR-0022](0022-derived-databases.md)).

Aucune commande de suppression, de déplacement ni de corbeille n’existe pour les quasi-doublons. Le « retrait du catalogue » reste distinct et réversible ([ADR-0020](0020-original-files-immutability.md)).

## Options écartées

Fusionner doublons exacts et quasi-doublons masquerait une différence de contenu réelle. S’appuyer uniquement sur les vecteurs sémantiques regrouperait des scènes proches mais distinctes. Supprimer automatiquement la photo moins bonne viole l’immutabilité des originaux.

## Conséquences

Coût : une empreinte par contenu et une comparaison sur candidats seulement, pas toutes paires. Risque : faux groupes sur séries très similaires, atténué par les décisions « pas des doublons » conservées. Les originaux restent en lecture seule.

## Validation et réexamen

Mesurer rappel et fausses fusions sur copies redimensionnées, recompressées, rognées et rafales. Réexaminer les seuils après changement du modèle d’image.

[Tâches du plan](../action-plan/implementation-plan.md) — IDX-015, IDX-016, INT-013.
