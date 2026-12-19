# Décisions d’architecture de Photo Finder

[Documentation](../README.md) · [Plan de travail](../action-plan/implementation-plan.md) · [Modèle](0000-template.md)

**[ADR-0020](0020-original-files-immutability.md) s’applique à toutes les décisions.** Les originaux et leurs dossiers restent strictement en lecture seule. [ADR-0027](0027-proportionate-security.md) limite la sécurité à cet invariant.

Les décisions `Accepted` fixent les règles de conception. Les décisions `Proposed` désignent des solutions candidates à valider sur la machine cible. Le statut indique le choix technique, indépendamment de l’avancement du code.

| Référence | Décision | Statut |
|---|---|---|
| [ADR-0001](0001-local-first.md) | Garder les données sur le poste | Accepted |
| [ADR-0002](0002-rust-tauri-react.md) | Séparer le moteur Windows et l’interface | Accepted |
| [ADR-0003](0003-python-cuda-worker.md) | Isoler l’inférence dans un processus Python | Superseded · [0029](0029-persistent-visual-inference.md) |
| [ADR-0004](0004-interprocess-communication.md) | Versionner les échanges entre Rust et Python | Accepted |
| [ADR-0005](0005-sqlite-catalog.md) | Conserver le catalogue de référence dans SQLite | Accepted |
| [ADR-0006](0006-vector-search.md) | Accélérer la recherche par similarité | Superseded · [0030](0030-hybrid-photo-search.md) |
| [ADR-0007](0007-semantic-search.md) | Aligner les images et les requêtes françaises | Proposed |
| [ADR-0008](0008-face-recognition.md) | Proposer des groupes de visages à nommer | Accepted |
| [ADR-0009](0009-object-detection.md) | Localiser les objets et classer les scènes | Proposed |
| [ADR-0010](0010-local-geocoding.md) | Résoudre les coordonnées GPS hors connexion | Accepted |
| [ADR-0011](0011-incremental-indexing.md) | Indexer les changements par révision de fichier | Accepted |
| [ADR-0012](0012-network-storage.md) | Traiter chaque NAS comme une source intermittente | Accepted |
| [ADR-0013](0013-thumbnail-cache.md) | Conserver les miniatures sur SSD local | Accepted |
| [ADR-0014](0014-non-destructive-annotations.md) | Donner priorité aux corrections humaines | Accepted |
| [ADR-0015](0015-background-jobs.md) | Rendre les travaux de fond persistants et reprenables | Accepted |
| [ADR-0016](0016-model-versioning.md) | Identifier les modèles et isoler les générations | Accepted |
| [ADR-0017](0017-backup-and-recovery.md) | Sauvegarder et restaurer le catalogue indépendamment des photos | Accepted |
| [ADR-0018](0018-natural-language-search.md) | Extraire des filtres français modifiables | Accepted |
| [ADR-0019](0019-windows-distribution.md) | Distribuer une application Windows autonome | Accepted |
| [ADR-0020](0020-original-files-immutability.md) | Garantir la lecture seule absolue des originaux | Accepted |
| [ADR-0021](0021-near-duplicates.md) | Proposer les quasi-doublons visuels sans jamais les supprimer | Proposed |
| [ADR-0022](0022-derived-databases.md) | Séparer le catalogue de référence des bases dérivées reconstructibles | Proposed |
| [ADR-0024](0024-windows-worker-confinement.md) | Confiner le worker Windows avec LPAC | Accepted |
| [ADR-0025](0025-local-captions.md) | Décrire les photos localement et indexer les descriptions | Superseded · [0031](0031-visual-tags-captions.md) |
| [ADR-0026](0026-local-gallery-storage.md) | Ouvrir le catalogue local sur des handles vérifiés | Accepted |
| [ADR-0027](0027-proportionate-security.md) | Proportionner la sécurité à un usage personnel local | Accepted |
| [ADR-0028](0028-face-retrieval.md) | Retrouver les autres photos après identification d’un visage | Proposed |
| [ADR-0029](0029-persistent-visual-inference.md) | Garder les modèles visuels chargés sur le poste Windows | Accepted |
| [ADR-0030](0030-hybrid-photo-search.md) | Combiner recherche exacte sur CPU, plein texte et filtres | Accepted |
| [ADR-0031](0031-visual-tags-captions.md) | Identifier les sujets et les scènes, puis décrire la photo en français | Accepted |
| [ADR-0032](0032-face-identities.md) | Conserver les identifications par visage dans le catalogue | Accepted |
| [ADR-0033](0033-face-matching.md) | Déclencher la recherche locale dès la confirmation d’un visage | Accepted |
| [ADR-0034](0034-background-scheduling.md) | Planifier les calculs lourds selon la disponibilité du poste | Accepted |
| [ADR-0035](0035-scene-descriptions-in-search.md) | Indexer la description produite par une IA de scène locale | Accepted |
| [ADR-0036](0036-local-launcher-control.md) | Piloter localement le lanceur de développement | Accepted |
| [ADR-0037](0037-parallel-launcher-waves.md) | Préparer des lots indépendants de plusieurs jalons | Accepted |
| [ADR-0038](0038-resume-parallel-proposals.md) | Reprendre les propositions lorsque main avance | Accepted |

## Faire évoluer une décision

Pour une proposition, consigner les résultats de la validation dans la tâche liée. Ajouter la référence de ces résultats lors du passage à `Accepted` ou `Rejected`. Si une décision acceptée évolue, créer un nouvel ADR numéroté, marquer l’ancien `Superseded`, relier les deux documents et mettre à jour cet index ainsi que la [matrice de traçabilité](../requirements/traceability-matrix.md). Préserver le contexte historique.
