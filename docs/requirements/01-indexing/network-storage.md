# REQ-IDX-007 — Continuité sur NAS

**V1 · MUST** · Spécifié

Limiter le nombre de lectures simultanées par partage, conserver les données applicatives localement et reprendre après reconnexion.

La résolution Windows d’un lecteur mappé produit une adresse UNC candidate. L’inspection en lecture seule vérifie le protocole SMB, les parents et l’identité de la racine par handles. L’identité de partage sert à comparer deux inspections. L’inscription dans le catalogue et la preuve de séparation entre sources réseau et destinations doivent précéder l’import. [Résolution Windows des lecteurs mappés](https://learn.microsoft.com/en-us/windows/win32/api/winnetwk/nf-winnetwk-wnetgetuniversalnamew)

## Critères d’acceptation

- [ ] Si un lecteur mappé change de cible après reconnexion et désigne une source, une ancienne autorisation d’export n’est pas réutilisée. Le système refuse l’écriture.
- [ ] Un partage SMB en lecture seule permet l’indexation. Le plafond de lectures configuré est respecté.
- [ ] Une coupure suspend les travaux concernés sans purger les fiches. Les autres sources et la recherche restent utilisables.
- [ ] Une réconciliation après reconnexion retrouve les ajouts intervenus en l’absence du partage sans dupliquer les entrées existantes.

## Traçabilité

- [Tâches](../../action-plan/implementation-plan.md) · IDX-002, IDX-012, QA-009, SEC-013
- ADR · [ADR-0005](../../adr/0005-sqlite-catalog.md), [ADR-0012](../../adr/0012-network-storage.md), [ADR-0015](../../adr/0015-background-jobs.md), [ADR-0020](../../adr/0020-original-files-immutability.md)
- [REQ-SEC-001 — Intégrité des originaux](../11-non-functional/original-files-immutability.md)
