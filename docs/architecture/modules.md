# Modules et interfaces de la V1

[Documentation](../README.md) · [ARCH-004](../action-plan/implementation-plan.md#arch-004) · [Coordination](../action-plan/agent-coordination.md)

Rust orchestre les opérations locales depuis Tauri, le worker Python exécute l’inférence et SQLite conserve le catalogue. Le découpage applique les [ADR-0002](../adr/0002-rust-tauri-react.md), [ADR-0003](../adr/0003-python-cuda-worker.md), [ADR-0005](../adr/0005-sqlite-catalog.md) et [ADR-0020](../adr/0020-original-files-immutability.md). Les chemins indiquent les périmètres prévus par le plan.

## Dépendances autorisées

Une flèche pointe du consommateur vers le fournisseur. Les flèches en pointillé traversent une frontière de processus ou de langage. Les dépendances logiques s’appliquent aux interfaces décrites ci-dessous.

```mermaid
flowchart TD
  ui[Interface React] -. IPC Tauri .-> app[Moteur Tauri]
  ui -. schémas .-> contracts[Contrats partagés]
  app --> contracts
  app --> storage[Accès aux fichiers]
  app --> catalog[Catalogue]
  app --> indexer[Indexation]
  app --> search[Recherche]
  app --> faces[Visages]
  app --> objects[Objets et scènes]
  app --> geo[Géographie]
  app --> annotations[Annotations]
  app --> admin[Administration]
  app -. JSON sur flux standard .-> worker[Worker Python]
  catalog --> contracts
  catalog --> storage
  indexer --> catalog
  indexer --> storage
  search --> catalog
  faces --> catalog
  objects --> catalog
  geo --> storage
  annotations --> catalog
  annotations --> storage
  admin --> catalog
  admin --> storage
  worker -. schémas .-> contracts
  worker --> semantic[Encodage sémantique]
  worker --> face_models[Modèles de visages]
  worker --> object_models[Modèles d’objets et de scènes]
```

## Responsabilités et propriétaires

Le propriétaire maintient l’interface fournie et coordonne toute évolution avec les consommateurs. A0 tient les contrats partagés et organise leur validation.

| Nœud | Périmètre | Propriétaire | Interface fournie |
|---|---|---|---|
| `ui` | `src/` | A8 | Vues React, navigation et état de présentation |
| `app` | `src-tauri/` | A0 | Commandes asynchrones et événements pour React, orchestration des travaux et du worker |
| `contracts` | `contracts/` | A0 | Identifiants, schémas et exemples d’échange versionnés |
| `storage` | `crates/source-access/` | A12 | Références de source, ouvertures en lecture seule et destinations validées |
| `catalog` | `crates/catalog/` | A1 | Dépôts, transactions, migrations SQLite et instantanés cohérents |
| `indexer` | `crates/indexer/` | A2 | Inscription et parcours des sources, extraction, miniatures, suivi des révisions et travaux d’indexation |
| `search` | `crates/search/` | A4 | Interprétation et combinaison de filtres, classement et pagination |
| `faces` | `crates/faces/` | A5 | Recherche et regroupement des visages, édition des groupes et préservation des corrections |
| `objects` | `crates/objects/` | A6 | Gestion des classifications et détections, et de leurs corrections |
| `geo` | `crates/geo/` | A7 | Résolution hors ligne de coordonnées existantes, filtres spatiaux et données locales de carte |
| `annotations` | `crates/annotations/` | A9 | Édition révisée des corrections, mots-clés et albums, et génération des exports hors source |
| `admin` | `crates/admin/` | A11 | Sauvegarde, restauration, réglages d’administration et diagnostics |
| `worker` | `worker/core/` | A3 | Exécution locale, capacités, gestion des lots et des ressources d’inférence |
| `semantic` | `worker/semantic/` | A4 | Encodage local du texte et des images |
| `face_models` | `worker/faces/` | A5 | Détection, alignement et encodage des visages |
| `object_models` | `worker/objects/` | A6 | Détection des objets et classification des scènes |

A10 possède les outils de validation dans `qa/`. A11 possède la distribution dans `packaging/`. Ils utilisent les interfaces publiées et le binaire produit par l’application.

## Frontières d’exécution

- **React vers Tauri.** React manipule des identifiants opaques et demande des résultats paginés ou des aperçus par identifiant. Rust valide les commandes, les paramètres et les autorisations. [Commandes Tauri](../requirements/12-interfaces/frontend-backend-contract.md) · [Recherche](../requirements/12-interfaces/search-contract.md) · [Événements](../requirements/12-interfaces/indexing-events.md)
- **Rust vers Python.** Tauri planifie les travaux et valide les résultats avant leur persistance. Le worker reçoit du texte ou des références à des dérivés isolés. Les modules métier Rust qui consomment une analyse reçoivent le résultat validé par l’orchestrateur. [Protocole Rust/Python](../requirements/12-interfaces/rust-python-contract.md) · [Erreurs](../requirements/12-interfaces/error-handling.md)
- **Fichiers et stockage.** `source-access` centralise les lectures d’originaux et la validation des racines inscriptibles. Le catalogue, les caches, les diagnostics, les sauvegardes et les exports utilisent des destinations validées hors des sources. Le catalogue possède le schéma SQLite et les migrations. Les modules métier passent par ses dépôts. Les doublons et les corrections sont traités dans le catalogue. [Contrat de fichiers](../requirements/12-interfaces/filesystem-access-contract.md) · [Immutabilité](../requirements/11-non-functional/original-files-immutability.md)

Pour une photo sans GPS ni lieu saisi, le lieu reste inconnu en V1. [Périmètre V1](../requirements/00-product/scope-v1.md)
