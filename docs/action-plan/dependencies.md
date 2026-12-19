# Dépendances et travail en parallèle

Le [plan](implementation-plan.md) précise les prérequis directs de chaque tâche. La profondeur ci-dessous indique le premier niveau possible si tous les prédécesseurs réussissent. Une tâche peut commencer dès que ses propres prérequis sont validés et que ses fichiers sont libres. Inutile d’attendre la fin de tout un niveau.

```mermaid
flowchart TD
  A[Contrats A0] --> B[Catalogue A1]
  S[Lecture seule A12] --> B
  S --> C[Import A2]
  B --> C
  A --> D[Interface A8 sur exemples]
  A --> E[IA A3]
  S --> E
  E --> F[Recherche A4]
  E --> G[Visages A5]
  B --> G
  F --> AB
  B --> F
  B --> H[Annotations A9 et géographie A7]
  C --> H
  C --> T[INT-014 Recherche locale]
  B --> T
  D --> T
  E --> P[OBJ-008 Description IA locale]
  O --> P
  P --> R[INT-015 Recherche enrichie]
  T --> R
  E --> V[OBJ-001 Détection]
  V --> W[OBJ-002 Objets]
  W --> X[OBJ-003 Régions et scores]
  V --> Y[OBJ-004 Catégories françaises]
  E --> Z[SRC-001 Modèle visuel]
  Z --> AA[SRC-002 Encodage]
  Z --> TX[SRC-003 Texte CPU]
  AA --> IX[SRC-004 Matrice exacte]
  IX --> VS[SRC-005 Recherche par description]
  TX --> VS
  VS --> HY[SRC-010 puis SRC-011]
  P --> HY
  HY --> U
  AA --> AB[OBJ-005 Scènes]
  X --> AC[OBJ-006 Mots-clés]
  Y --> AC
  AB --> AC
  AC --> O[OBJ-007 Corrections]
  O --> R
  R --> U[INT-004 Recherche unifiée]
  C --> I[Intégration A0]
  D --> I
  F --> I
  G --> I
  H --> I
  I --> J[Qualité A10 et intégrité A12]
  I --> K[Préparation Windows A11]
  K --> L[Revue de livraison]
  J --> L
  L --> M[DIST-010]
```

Le graphe résume les échanges entre lots. La liste ci-dessous fait foi pour l’ordre des tâches avec le détail du plan. A10 prépare le corpus avant l’évaluation des modèles. A11 peut avancer sur la sauvegarde et la restauration avant la fin de l’intégration.

**Priorité Visages.** Démarrer AI-011 en parallèle de FAC-001. Après FAC-002, exécuter FAC-003 et FAC-012 en parallèle. FAC-004 réunit les deux branches avec CAT-007 et AI-011. FAC-005 peut ensuite comparer les empreintes directement, indépendamment de SRC-004. Dans FAC-006, livrer le rapprochement après identification avant le regroupement des inconnus. Voir la [file active](todo-priorites.md#visages-et-personnes).

**Deuxième priorité.** Après U06, suivre le [plan de recherche visuelle](recherche-visuelle.md). Raccorder SRC-005 à la galerie locale avant la publication des tags. OBJ-008 qualifie et raccorde la description de scène par IA. SRC-010 utilise ses descriptions actives pour la recherche par paraphrase.

| Niveau | Version | Tâches candidates |
|---:|---|---|
| 1 | V1 | [ARCH-001](implementation-plan.md#arch-001), [ARCH-003](implementation-plan.md#arch-003), [SEC-001](implementation-plan.md#sec-001) |
| 2 | V1 | [ARCH-002](implementation-plan.md#arch-002), [ARCH-004](implementation-plan.md#arch-004), [AI-001](implementation-plan.md#ai-001) |
| 3 | V1 | [ARCH-005](implementation-plan.md#arch-005), [ARCH-010](implementation-plan.md#arch-010), [ARCH-012](implementation-plan.md#arch-012), [SEC-002](implementation-plan.md#sec-002), [AI-002](implementation-plan.md#ai-002), [UI-001](implementation-plan.md#ui-001) |
| 4 | V1 | [ARCH-006](implementation-plan.md#arch-006), [ARCH-007](implementation-plan.md#arch-007), [ARCH-008](implementation-plan.md#arch-008), [ARCH-009](implementation-plan.md#arch-009), [SEC-003](implementation-plan.md#sec-003), [SEC-004](implementation-plan.md#sec-004), [CAT-001](implementation-plan.md#cat-001), [UI-002](implementation-plan.md#ui-002) |
| 5 | V1 | [ARCH-011](implementation-plan.md#arch-011), [SEC-005](implementation-plan.md#sec-005), [AI-003](implementation-plan.md#ai-003) |
| 6 | V1 | [SEC-006](implementation-plan.md#sec-006), [CAT-002](implementation-plan.md#cat-002), [AI-005](implementation-plan.md#ai-005), [AI-007](implementation-plan.md#ai-007), [UI-003](implementation-plan.md#ui-003), [SRC-007](implementation-plan.md#src-007), [GEO-002](implementation-plan.md#geo-002), [QA-001](implementation-plan.md#qa-001), [DIST-003](implementation-plan.md#dist-003) |
| 7 | V1 | [CAT-003](implementation-plan.md#cat-003), [AI-004](implementation-plan.md#ai-004), [AI-006](implementation-plan.md#ai-006), [UI-004](implementation-plan.md#ui-004), [UI-007](implementation-plan.md#ui-007), [UI-009](implementation-plan.md#ui-009), [UI-010](implementation-plan.md#ui-010), [GEO-003](implementation-plan.md#geo-003), [CAT-009](implementation-plan.md#cat-009) |
| 8 | V1 | [CAT-004](implementation-plan.md#cat-004), [AI-008](implementation-plan.md#ai-008), [UI-005](implementation-plan.md#ui-005), [UI-008](implementation-plan.md#ui-008), [DIST-004](implementation-plan.md#dist-004), [CAT-010](implementation-plan.md#cat-010) |
| 9 | V1 | [CAT-005](implementation-plan.md#cat-005), [CAT-006](implementation-plan.md#cat-006), [CAT-007](implementation-plan.md#cat-007), [CAT-008](implementation-plan.md#cat-008), [IDX-001](implementation-plan.md#idx-001), [AI-009](implementation-plan.md#ai-009), [UI-006](implementation-plan.md#ui-006), [SRC-001](implementation-plan.md#src-001), [SRC-008](implementation-plan.md#src-008), [SRC-009](implementation-plan.md#src-009), [FAC-001](implementation-plan.md#fac-001), [OBJ-001](implementation-plan.md#obj-001), [GEO-004](implementation-plan.md#geo-004), [ANN-001](implementation-plan.md#ann-001), [ANN-003](implementation-plan.md#ann-003), [ANN-004](implementation-plan.md#ann-004), [DIST-006](implementation-plan.md#dist-006) |
| 10 | V1 | [SEC-010](implementation-plan.md#sec-010), [IDX-002](implementation-plan.md#idx-002), [IDX-003](implementation-plan.md#idx-003), [AI-010](implementation-plan.md#ai-010), [SRC-002](implementation-plan.md#src-002), [SRC-003](implementation-plan.md#src-003), [SRC-006](implementation-plan.md#src-006), [FAC-002](implementation-plan.md#fac-002), [OBJ-002](implementation-plan.md#obj-002), [OBJ-004](implementation-plan.md#obj-004), [ANN-002](implementation-plan.md#ann-002), [ANN-006](implementation-plan.md#ann-006), [DIST-001](implementation-plan.md#dist-001) |
| 11 | V1 | [AI-011](implementation-plan.md#ai-011), [SEC-007](implementation-plan.md#sec-007), [IDX-004](implementation-plan.md#idx-004), [SRC-004](implementation-plan.md#src-004), [FAC-003](implementation-plan.md#fac-003), [OBJ-003](implementation-plan.md#obj-003), [OBJ-005](implementation-plan.md#obj-005), [ANN-005](implementation-plan.md#ann-005), [DIST-002](implementation-plan.md#dist-002), [FAC-011](implementation-plan.md#fac-011), [FAC-012](implementation-plan.md#fac-012) |
| 12 | V1 | [IDX-005](implementation-plan.md#idx-005), [IDX-006](implementation-plan.md#idx-006), [IDX-010](implementation-plan.md#idx-010), [SRC-005](implementation-plan.md#src-005), [SRC-012](implementation-plan.md#src-012), [FAC-004](implementation-plan.md#fac-004), [OBJ-006](implementation-plan.md#obj-006), [ANN-007](implementation-plan.md#ann-007) |
| 13 | V1 | [SEC-009](implementation-plan.md#sec-009), [IDX-007](implementation-plan.md#idx-007), [IDX-008](implementation-plan.md#idx-008), [IDX-011](implementation-plan.md#idx-011), [FAC-005](implementation-plan.md#fac-005), [OBJ-007](implementation-plan.md#obj-007), [GEO-001](implementation-plan.md#geo-001), [ANN-008](implementation-plan.md#ann-008), [IDX-015](implementation-plan.md#idx-015) |
| 14 | V1 | [OBJ-008](implementation-plan.md#obj-008), [INT-014](implementation-plan.md#int-014), [SEC-008](implementation-plan.md#sec-008), [IDX-009](implementation-plan.md#idx-009), [IDX-012](implementation-plan.md#idx-012), [IDX-013](implementation-plan.md#idx-013), [FAC-006](implementation-plan.md#fac-006), [GEO-005](implementation-plan.md#geo-005), [GEO-007](implementation-plan.md#geo-007), [IDX-016](implementation-plan.md#idx-016) |
| 15 | V1 | [INT-015](implementation-plan.md#int-015), [SRC-010](implementation-plan.md#src-010), [IDX-014](implementation-plan.md#idx-014), [FAC-007](implementation-plan.md#fac-007), [GEO-006](implementation-plan.md#geo-006), [GEO-008](implementation-plan.md#geo-008), [QA-002](implementation-plan.md#qa-002), [FAC-013](implementation-plan.md#fac-013) |
| 16 | V1 | [SRC-011](implementation-plan.md#src-011), [FAC-008](implementation-plan.md#fac-008), [GEO-009](implementation-plan.md#geo-009), [INT-001](implementation-plan.md#int-001) |
| 17 | V1 | [FAC-009](implementation-plan.md#fac-009), [GEO-010](implementation-plan.md#geo-010), [INT-002](implementation-plan.md#int-002), [INT-003](implementation-plan.md#int-003), [QA-009](implementation-plan.md#qa-009), [DIST-007](implementation-plan.md#dist-007) |
| 18 | V1 | [SEC-013](implementation-plan.md#sec-013), [FAC-010](implementation-plan.md#fac-010), [INT-004](implementation-plan.md#int-004), [INT-008](implementation-plan.md#int-008), [INT-010](implementation-plan.md#int-010), [QA-010](implementation-plan.md#qa-010) |
| 19 | V1 | [SEC-011](implementation-plan.md#sec-011), [INT-005](implementation-plan.md#int-005), [INT-006](implementation-plan.md#int-006), [INT-007](implementation-plan.md#int-007), [INT-009](implementation-plan.md#int-009), [QA-006](implementation-plan.md#qa-006), [INT-013](implementation-plan.md#int-013) |
| 20 | V1 | [INT-011](implementation-plan.md#int-011), [QA-007](implementation-plan.md#qa-007), [QA-008](implementation-plan.md#qa-008) |
| 21 | V1 | [INT-012](implementation-plan.md#int-012) |
| 22 | V1 | [QA-003](implementation-plan.md#qa-003), [QA-013](implementation-plan.md#qa-013), [DIST-005](implementation-plan.md#dist-005), [DIST-009](implementation-plan.md#dist-009) |
| 23 | V1 | [QA-004](implementation-plan.md#qa-004), [QA-014](implementation-plan.md#qa-014), [DIST-008](implementation-plan.md#dist-008) |
| 24 | V1 | [QA-005](implementation-plan.md#qa-005), [QA-011](implementation-plan.md#qa-011) |
| 25 | V1 | [QA-015](implementation-plan.md#qa-015) |
| 26 | V1 | [DIST-010](implementation-plan.md#dist-010) |
| 27 | V2 | [V2-GEO-001](implementation-plan.md#v2-geo-001), [V2-GEO-002](implementation-plan.md#v2-geo-002), [V2-GEO-003](implementation-plan.md#v2-geo-003), [V2-GEO-004](implementation-plan.md#v2-geo-004) |
| 28 | V2 | [V2-GEO-005](implementation-plan.md#v2-geo-005) |
| 29 | V2 | [V2-GEO-006](implementation-plan.md#v2-geo-006) |

DIST-010 clôt la V1. La V2 nécessite une décision explicite de démarrage, même après livraison.
