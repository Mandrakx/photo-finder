# REQ-API-006 — Contrat de lecture et d’écriture

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — SEC-001, SEC-002, SEC-003, SEC-004, SEC-005, SEC-006, SEC-008
- ADR — ADR-0012, ADR-0014, ADR-0017, ADR-0020

[REQ-SEC-001](../11-non-functional/original-files-immutability.md) s’applique sans exception. Le module Rust sépare `SourceRef` et `WritableRoot`, types non interchangeables à construction privée. `open_original(SourceRef)` fournit un flux de lecture et des métadonnées sans capacité d’écriture, suppression ou changement d’attributs. Les outils externes manipulent uniquement des dérivés isolés.

`create_output(WritableRoot, nom)` exige un nom simple et une racine validée. Interdire tout recouvrement entre une source et un espace inscriptible, dans les deux sens, y compris à l’ajout d’une source. Vérifier les identités réelles par handles et les alias locaux ou SMB. Refuser les chemins ambigus, traversées, flux alternatifs et redirections non maîtrisées. Maintenir l’identité de la destination jusqu’à l’opération pour prévenir une substitution après validation.

Créer les exports exclusivement sous un nom libre. Réserver les opérations de remplacement et de nettoyage aux seuls fichiers applicatifs identifiés, sans suivre de lien ni modifier de cible à liens multiples. Refuser tout cas invérifiable avec `UNSAFE_DESTINATION`.

## Critères d’acceptation

- [ ] Si le NAS est absent, seules les écritures locales dont l’isolation reste démontrée sont permises. Une nouvelle destination d’export d’identité incertaine renvoie `UNSAFE_DESTINATION`.
- [ ] Une jonction, un lecteur mappé, un alias UNC ou un lien physique pointant vers un original ne permet aucune mutation.
- [ ] Une substitution de dossier entre contrôle et écriture est empêchée ou bloque l’opération avant mutation.
- [ ] Les mêmes protections couvrent journaux, archives, caches, exports, temporaires, restauration, migration et désinstallation.
- [ ] Les fichiers de test sont synthétiques ou des copies dédiées. Aucun original réel ne sert à une tentative d’écriture.
