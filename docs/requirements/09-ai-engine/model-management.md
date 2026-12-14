# REQ-AI-003 — Installation des modèles locaux

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — AI-005, AI-006, DIST-006, DIST-007
- ADR — ADR-0001, ADR-0003, ADR-0016, ADR-0019

Maintenir un manifeste local indiquant pour chaque modèle sa provenance, sa licence, sa version, sa taille, son empreinte SHA-256 attendue et les paramètres de prétraitement. Télécharger les artefacts uniquement à la demande de l’utilisateur, dans un espace applicatif contrôlé.

Le [stockage Rust des modèles](../../../crates/models/src/lib.rs) charge les métadonnées d’un manifeste fourni par le registre local. Le consommateur peut afficher la taille et la licence avant d’appeler l’acquisition. La lecture en cache reste disponible hors ligne. Si le modèle manque, le transport HTTPS utilise l’URL exacte et refuse les redirections. Il désactive les proxys automatiques et limite la connexion à 10 secondes et la requête à 15 minutes. Le raccordement au premier lancement relève de [DIST-006](../../action-plan/implementation-plan.md#dist-006).

Le registre embarqué fournit YuNet 2023mar (232 589 octets, MIT) et SFace 2021dec (38 696 353 octets, Apache-2.0). Le moteur peut consulter ces deux manifestes hors ligne avec `registered_models()`, puis transmettre la version choisie au stockage pour vérifier son empreinte avant chargement. [Registre versionné](../../../crates/models/registry.json) · [Licence de YuNet](https://github.com/opencv/opencv_zoo/blob/48b10fa505aeb51fbd127fc60a5c660040e823b7/models/face_detection_yunet/LICENSE) · [Licence de SFace](https://github.com/opencv/opencv_zoo/blob/48b10fa505aeb51fbd127fc60a5c660040e823b7/models/face_recognition_sface/LICENSE)

Chaque tentative crée un nouvel artefact dans une racine d’application validée. Le manifeste local de la tentative est publié après validation de la taille et du SHA-256. La réouverture contrôle le manifeste et les octets au moyen d’un handle en lecture seule. Des restes incomplets peuvent subsister sans devenir chargeables. Chaque analyse continue de sélectionner sa version explicite. L’activation d’une nouvelle génération d’analyses suit la [migration des analyses](model-upgrades.md).

## Critères d’acceptation

- [ ] Afficher la taille à télécharger et les conditions de licence avant installation.
- [ ] Un téléchargement incomplet ou dont l’empreinte diverge reste inactif. La version installée continue de fonctionner.
- [ ] Après installation, les analyses redémarrent hors connexion sans requête vers un registre distant.
- [ ] Un modèle manquant désactive uniquement les fonctions dépendantes et peut être installé séparément.
