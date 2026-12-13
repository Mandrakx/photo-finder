# REQ-API-006 — Contrat de lecture et d’écriture

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — SEC-001, SEC-002, SEC-003, SEC-004, SEC-005, SEC-006, SEC-008
- ADR — ADR-0012, ADR-0014, ADR-0017, ADR-0020

[REQ-SEC-001](../11-non-functional/original-files-immutability.md) s’applique sans exception aux sources locales et SMB, quel que soit le niveau de privilèges du processus.

## Accès aux sources

Le module Rust sépare `SourceRef` et `WritableRoot`, types à construction privée et à usages distincts. `open_original(SourceRef)` retourne un flux en lecture seule et des métadonnées. L’ouverture demande uniquement les droits nécessaires à la lecture. Elle préserve le fichier existant et ses attributs. Les opérations sur les sources se limitent à l’inventaire, la lecture, le calcul d’empreintes, l’analyse à partir du flux et la consultation dans l’Explorateur.

Interdire la création de fichiers ou dossiers, y compris temporaires et fichiers annexes, ainsi que l’écriture du contenu, la réécriture des métadonnées ou de l’orientation, le changement de dates, d’attributs ou de permissions, le remplacement, le déplacement, le renommage, la suppression et la mise à la corbeille. Les corrections, doublons et retraits sont traités au niveau du catalogue. Aucune option ou opération de maintenance ne peut lever ces interdictions.

## Sous-processus et outils externes

Rust prépare les dérivés ou copies de travail dans une racine d’application validée. Les arguments, requêtes, répertoires de travail et handles transmis aux sous-processus excluent tout accès aux originaux. Les données de travail et toutes les écritures des sous-processus restent confinées à ces espaces isolés. Si le confinement est indémontrable, refuser de lancer le traitement. Les migrations, restaurations, scripts de maintenance et tests sont soumis au même contrat.

## Destinations d’écriture

`create_output(WritableRoot, nom)` exige un nom simple et une racine validée. Interdire tout recouvrement entre une source et un espace inscriptible, dans les deux sens, y compris à l’ajout d’une source. Vérifier les identités réelles par handles et les alias locaux ou SMB. Refuser les chemins ambigus, traversées, flux alternatifs et redirections non maîtrisées. Maintenir l’identité de la destination jusqu’à l’opération pour prévenir une substitution après validation.

Créer les exports exclusivement sous un nom libre. Réserver les opérations de remplacement et de nettoyage aux seuls fichiers applicatifs identifiés, sans suivre de lien ni modifier de cible à liens multiples.

En cas d’identité ou d’isolation incertaine, interrompre l’opération avant toute création, y compris celle d’un parent ou d’un temporaire. Répondre avec `UNSAFE_DESTINATION`, un message français expurgé et `retryable: false`. [Contrat d’erreur](error-handling.md)

## Critères d’acceptation

- [ ] Si le NAS est absent, seules les écritures locales dont l’isolation reste démontrée sont permises. Une nouvelle destination d’export d’identité incertaine renvoie `UNSAFE_DESTINATION`.
- [ ] Une jonction, un lecteur mappé, un alias UNC ou un lien physique pointant vers un original ne permet aucune mutation.
- [ ] Une substitution de dossier entre contrôle et écriture est empêchée ou bloque l’opération avant mutation.
- [ ] Les mêmes protections couvrent journaux, archives, caches, exports, temporaires, restauration, migration et désinstallation.
- [ ] Les fichiers de test sont synthétiques ou des copies dédiées. Aucun original réel ne sert à une tentative d’écriture.
