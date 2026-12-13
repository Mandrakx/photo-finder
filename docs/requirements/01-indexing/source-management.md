# REQ-IDX-001 — Dossiers locaux et partages Windows

**V1 · MUST** · Spécifié

Enregistrer les racines locales et UNC parcourues en lecture seule. Détecter les recouvrements entre sources et espaces applicatifs.

## Critères d’acceptation

- [ ] Ajouter deux fois la même racine par lettre réseau et chemin UNC n’entraîne pas deux indexations.
- [ ] Refuser une racine incluant un emplacement d’écriture applicatif ou dont la séparation ne peut être établie.
- [ ] Le retrait d’une source annonce la portée de l’opération dans le catalogue et laisse tous les fichiers en place.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-001, IDX-002, SEC-004, SEC-005, SEC-010
- ADR · [ADR-0011](../../adr/0011-incremental-indexing.md), [ADR-0012](../../adr/0012-network-storage.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
