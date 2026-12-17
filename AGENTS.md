# Photo Finder • Règles de contribution

## Règle absolue de protection des originaux

Aucun agent, composant, traitement, migration, outil de maintenance ou test ne doit modifier, supprimer, remplacer, déplacer ou renommer une photographie originale. Les dossiers sources sont strictement en lecture seule. Interdiction de créer des fichiers annexes, de changer les EXIF, dates ou permissions et de mettre un doublon à la corbeille. Aucune option ne lève cette règle.

Écrire uniquement dans le profil applicatif ou un dossier d’export choisi par l’utilisateur. Pour les essais, employer des données synthétiques ou copies isolées.

**Sécurité proportionnée.** Cette règle est la seule exigence de sécurité du projet. Ne pas ajouter de contrôles d’identité, de confinement, de cas adverses ni de campagnes d’attaque au-delà. Voir [ADR-0027](docs/adr/0027-proportionate-security.md). Lire [REQ-SEC-001](docs/requirements/11-non-functional/original-files-immutability.md), [ADR-0020](docs/adr/0020-original-files-immutability.md) et le [contrat fichiers](docs/requirements/12-interfaces/filesystem-access-contract.md).

## Avant de développer

1. Consulter le [plan](docs/action-plan/implementation-plan.md), les [dépendances](docs/action-plan/dependencies.md), les exigences et les ADR liés. Les suggestions de lieu sans GPS attendent la V2.
2. Faire réserver par A0 une tâche libre et ses chemins. Confirmer les prérequis, le budget et l’heure de fin. Utiliser une branche et un worktree par agent de développement.
3. Respecter les [règles de coordination](docs/action-plan/agent-coordination.md). Ne pas modifier un contrat partagé sans coordination avec A0. Une décision structurante nouvelle fait l’objet d’un ADR, sans effacer l’historique.

## Livraison

- Identifier la tâche dans les commits et le compte rendu. Lister les fichiers touchés, les vérifications, les limites et l’effet sur l’intégrité des originaux.
- En cas de blocage, restituer le travail acquis et la cause. Ne pas élargir le périmètre ni déléguer à nouveau.
- A0 met à jour le statut, les preuves, les cases et les compteurs après revue. Seul un résultat validé peut être coché.
