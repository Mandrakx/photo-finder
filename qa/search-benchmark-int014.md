# INT-014 · Mesure précoce de recherche locale

Trois catalogues neufs ont chacun reçu une copie du JPEG synthétique de qualification ExifTool, nommée `season.jpg`, et les deux PNG de `qa/corpus/reference-v1/sources/local`. Le 17 décembre 2026, sur le poste Windows et avec une compilation Rust de développement, la requête FTS5 `ete` a retrouvé exclusivement `season.jpg` grâce à son mot-clé IPTC « Été ». Les dix répétitions dans chaque processus ont retourné les mêmes fiches, dans le même ordre, avec les mêmes identifiants. Le contrôle des noms, tailles, attributs, dates de modification et empreintes des copies a réussi.

| Catalogue | Ouverture (ms) | Première recherche (ms) | Dix recherches à chaud, min–max (ms) |
|---|---:|---:|---:|
| 1 | 37,75 | 0,760 | 0,261–0,406 |
| 2 | 42,05 | 1,511 | 0,332–0,610 |
| 3 | 33,47 | 0,783 | 0,259–0,295 |

Chaque import se termine avant la création du processus de mesure. Le temps d’ouverture couvre la restauration du catalogue via `Library::open` et la création du lecteur. Chaque temps de recherche va de l’appel à `search_gallery` au retour des fiches de la première page. Le démarrage de l’exécutable, la validation préalable des racines, le transport Tauri et le rendu de la galerie sont hors chronométrage. Le cache de fichiers Windows reste en place après l’import et entre les passages. La mesure porte sur trois photos, avec indexation inactive. La cible de recherche sur 60 000 photos demande une recette sur le volume prévu. [Exigence de performance](../docs/requirements/11-non-functional/performance.md)

Reprendre la préparation du binaire et du runtime LPAC du [protocole d’import](README.md), puis lancer la commande suivante avec un espace applicatif distinct. Répéter `--expect-name` pour chaque fiche attendue, jusqu’à 64. Son omission attend zéro résultat. Le JSON fournit les dix durées brutes de chaque passage en secondes.

```powershell
python -B -m qa.import_benchmark EXE COPIES ESPACE_APPLICATIF 3 --search ete --expect-name season.jpg
```
