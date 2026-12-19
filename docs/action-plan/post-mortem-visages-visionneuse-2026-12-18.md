# Post-mortem du 18 décembre 2026 · Analyse des visages dans la visionneuse

**Statut** — Diagnostic sur le processus lancé par l’utilisateur. Incident ouvert. Travaux concernés [FAC-001 et FAC-012](plan-visages.md).

## Parcours et impact

L’utilisateur ouvre une vignette, affiche le volet Visages et clique sur « Analyser les visages ». La visionneuse indique « Analyse des visages indisponible ». Il attend un cadre sur le visage visible, puis la possibilité de sélectionner une personne ou d’en créer une. Le premier clic échoue. La seconde action manque également dans la version examinée. L’incident empêche d’évaluer la qualité de détection sur cette photo.

## Preuves sur la session concernée

| Vérification | Constat |
|---|---|
| Exécutable du processus Windows | Le PID 13064 exécute `F:\MesDevs\photo-finder\target\debug\photo-finder.exe`. |
| Journal applicatif de ce PID | À l’instant Unix `1797599048`, l’opération `faces.analyze` échoue avec `UNSAFE_DESTINATION`, corrélation `3a662106-05fc-4213-8831-e65992704b7a`. Le même PID consigne ensuite ce code pour `objects.analyze`. |
| Dépendance au point de lancement | Le dossier `target/debug/worker-runtime` est absent. Le lanceur résout ce chemin depuis l’exécutable courant et y cherche `python.exe`. |
| Environnement de la recette précédente | Le dossier séparé `target/priorites/fac-001-b/worker-runtime` contient Python et `yunet/model.onnx`. La recette FAC-001-B y avait vérifié les cadres dans la visionneuse. |

Ce relevé complète le [premier diagnostic](post-mortem-analyse-indisponible-2026-12-18.md), qui n’avait pas pu identifier l’exécutable actif.

## Causes

**Détection.** Le lancement courant fournit l’application sans le runtime requis pour une nouvelle inférence. L’écart a échappé à la recette car celle-ci utilisait un runtime préparé séparément. Le lanceur Windows convertit l’échec de lancement en `UNSAFE_DESTINATION`. La visionneuse dispose d’un état distinct « Aucun visage détecté » pour une analyse réussie qui renvoie zéro cadre. Le code du journal peut aussi provenir du rendu de l’aperçu. Il ne localise donc pas à lui seul la première instruction en échec lors du clic. L’absence du runtime suffit, dans tous les cas, à bloquer une nouvelle détection. [Résolution du runtime](../../src-tauri/src/worker.rs) · [Lancement Windows](../../src-tauri/src/worker/windows.rs) · [Préparation de l’aperçu](../../src-tauri/src/library/image_analysis.rs)

**Association à une personne.** Le contrat actuel du volet expose la lecture et l’analyse. L’utilisateur peut sélectionner un cadre retourné par YuNet. L’action qui donne à ce visage une identité persistante reste prévue dans FAC-012. Même après remise en service du détecteur, ce deuxième besoin demande une évolution du catalogue et de la visionneuse. [Contrat du volet](../../src/face-detection.ts) · [Identités faciales](../adr/0032-face-identities.md)

## Plan de correction proposé

| Ordre | Action | Critère de clôture |
|---|---|---|
| 1 · Rétablir la détection | Intégrer la préparation du runtime facial au lancement de développement utilisé ici. Installer auprès du binaire le Python embarqué, le worker, ses dépendances et les poids YuNet qualifiés. Vérifier la même disposition pour la livraison Windows. | Partir d’un répertoire de sortie neuf et lancer l’application par son point d’entrée habituel. Dans un profil d’essai, analyser une copie annotée contenant un visage, sélectionner le cadre et le retrouver après redémarrage. Vérifier aussi un témoin sans visage. |
| 2 · Rendre l’erreur exploitable | Distinguer dans le diagnostic la préparation de l’aperçu, le démarrage du worker et le chargement du modèle. En cas de composant absent, le nommer dans la visionneuse et conserver l’identifiant de corrélation. | Sur des installations de test, omettre successivement le runtime et les poids. Vérifier le message correspondant dans chaque cas ainsi que l’état « Aucun visage détecté » sur le témoin analysé avec succès. |
| 3 · Livrer le nommage FAC-012 | Attribuer une identité stable à chaque zone et ajouter « Associer à une personne » au cadre sélectionné, avec choix d’une fiche existante ou création. Enregistrer la confirmation dans le catalogue dès la détection. | Sur une copie à deux visages, nommer chaque cadre indépendamment, redémarrer, retrouver la photo par chaque nom et vérifier qu’une correction ne change que le visage sélectionné. |

Le rapprochement de cette personne avec d’autres photos constitue le jalon ultérieur FAC-006. L’association manuelle sur la photo ouverte peut être livrée dès FAC-012.

## Périmètre de l’enquête

Vérifications effectuées en lecture seule sur le processus, le journal, les chemins de runtime et le code. Aucune photo originale ouverte ou modifiée. Aucun correctif applicatif déployé ni essai de détection rejoué sur la photo signalée.
