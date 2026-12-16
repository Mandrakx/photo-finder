# Entités et contrats partagés

Le [schéma V1](v1/entities.schema.json) définit la forme JSON des entités de catalogue et de leurs relations. L’[exemple synthétique](v1/examples/entities.json) décrit deux fichiers distincts de même contenu, associés à deux photos logiques portant chacune sa correction. Une analyse du contenu est réutilisable pour les deux fichiers.

| Identifiant opaque | Entité | Relation |
|---|---|---|
| `source_id` | Source inscrite | Une source contient des emplacements de fichiers. |
| `photo_id` | Photo logique | Identité stable pour les annotations et la sélection. Une photo peut être associée à plusieurs fichiers. |
| `file_id` | Emplacement de fichier | Rattaché à une photo et à une source. La révision du fichier détermine le contenu courant. |
| `content_id` | Contenu | Partagé par des fichiers dont l’identité binaire a été établie. |
| `analysis_id` | Analyse | Résultat réutilisable pour un contenu, une nature d’analyse et une version de modèle. |
| `correction_id` | Correction utilisateur | Rattachée à une photo et au champ corrigé. Les valeurs d’origine et d’analyse sont conservées séparément. |

Chaque type d’entité possède son propre espace d’identifiants. Le catalogue garantit l’unicité et l’existence des références. Les consommateurs traitent leur représentation comme une chaîne opaque. Les chemins et les empreintes des originaux restent internes au moteur Rust.

Avant d’associer un résultat à un fichier, Rust vérifie que la révision analysée correspond toujours au contenu attendu. La révision d’annotation suit les modifications d’une photo et sert au contrôle des éditions concurrentes. Elle évolue indépendamment des révisions de fichier et de modèle.

Les objets du schéma correspondent aux relations partagées. L’enveloppe de l’exemple sert à valider un ensemble cohérent d’entités. Les commandes Tauri et le protocole du worker définissent leurs propres enveloppes. [Identité des données](../docs/requirements/02-catalog/data-model.md) · [Commandes de l’interface](../docs/requirements/12-interfaces/frontend-backend-contract.md) · [Protocole du worker](../docs/requirements/12-interfaces/rust-python-contract.md)

## Erreurs

Le [schéma d’erreur V1](v1/error.schema.json) décrit le champ `error` des enveloppes. Le [registre des codes](v1/error-codes.json) fixe le message français et la possibilité de reprise pour chaque code public. Rust reconstruit l’erreur à partir de ce registre et remplace les codes inconnus par `INTERNAL_ERROR`. [Contrat d’erreur](../docs/requirements/12-interfaces/error-handling.md)

## Worker Python

Le [schéma des messages V1](v1/worker.schema.json) décrit le dialogue `hello` et `infer` en JSON sur les flux standard. Le worker lit le même registre d’erreurs que Rust. Les jetons `input_ref` désignent des dérivés de travail. [Protocole du worker](../docs/requirements/12-interfaces/rust-python-contract.md)

## Corpus synthétique pour le développement

Le [corpus JSON](v1/examples/agent-corpus.json) fournit un catalogue, des requêtes et réponses enregistrées, des événements de progression et deux miniatures dessinées. Il se charge comme un fichier de données depuis les tests, les prototypes d’interface et les stubs des commandes. Il ne contient aucun chemin de source, aucune photographie et aucune dépendance GPU ou réseau.

| Cas | Données à rejouer | Résultat attendu |
|---|---|---|
| Marie est ambiguë | Les deux échanges `frontend.search` | La première réponse suggère les deux Marie et conserve Paul comme seul filtre de personne. La seconde fixe Marie A. et Paul et retire la date. |
| Photo sans GPS | `frontend.get_photo` pour `p-sans-gps` | La fiche et sa miniature restent visibles. Le GPS et le lieu valent `null`. |
| NAS absent | `p-nas`, les événements `indexing_progress` et le diagnostic `SOURCE_OFFLINE` | La fiche conserve le lieu corrigé et sa miniature en cache. L’original apparaît indisponible. Le travail NAS attend la source et le travail local se termine. |
| Worker sans GPU | L’échange `worker` | `hello` annonce le protocole V1 avec des listes vides de modèles et de périphériques. |

`catalog` suit le [schéma des entités](v1/entities.schema.json). `frontend.search` et `frontend.get_photo` contiennent les enveloppes de commandes, et chaque entrée de `indexing_progress` est directement utilisable comme charge utile d’événement. Les entrées `sources`, `people`, `thumbnails` et `diagnostics` alimentent les stubs. Les chemins `asset` sont relatifs au dossier [`examples`](v1/examples/) et désignent uniquement les SVG synthétiques. Le contenu de `metadata` sert aux scénarios de ce corpus. [Commandes de l’interface](../docs/requirements/12-interfaces/frontend-backend-contract.md) · [Événements de progression](../docs/requirements/12-interfaces/indexing-events.md)

```powershell
node --experimental-strip-types --test contracts/v1/agent-corpus.test.mjs
python -B -m unittest discover -s contracts/v1 -p test_agent_corpus_worker.py
```

Le [corpus de référence QA-001](../docs/action-plan/implementation-plan.md#qa-001) couvre les essais sur des fichiers image et les mesures de qualité.
