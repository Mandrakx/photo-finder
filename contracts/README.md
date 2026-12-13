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
