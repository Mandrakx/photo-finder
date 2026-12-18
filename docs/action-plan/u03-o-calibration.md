# U03-O · Rappel de YuNet CPU aux deux largeurs communes

Sur les onze copies de calibration OBJ-005-B, abaisser le seuil de score de 0,90 à 0,75 retrouve cinq visages supplémentaires à chaque largeur. Le rappel passe de 14,3 % à 50,0 % à 384 px et de 21,4 % à 57,1 % à 512 px. Le tableau compte les visages appariés un à un aux annotations, avec une IoU minimale de 0,5.

| Scène | Visages annotés | 384 px à 0,90 | 384 px à 0,75 | 512 px à 0,90 | 512 px à 0,75 |
|---|---:|---:|---:|---:|---:|
| Mariage | 4 | 2 | 3 | 3 | 3 |
| Plage | 2 | 0 | 1 | 0 | 1 |
| Tennis | 1 | 0 | 0 | 0 | 0 |
| Réception | 4 | 0 | 3 | 0 | 4 |
| Rassemblement nocturne | 3 | 0 | 0 | 0 | 0 |
| **Total** | **14** | **2** | **7** | **3** | **8** |

Chacune des quatre configurations produit zéro cadre parasite sur les cinq scènes annotées et zéro sur les six témoins sans visage (fleurs, orgue, falafels, voiture miniature, sol rocheux et pare-brise). Aucun cadre ne tombe dans les zones ambiguës de la scène nocturne. Les quatre colonnes portent sur les mêmes images. Le gain se concentre sur la réception, dont l’indépendance vis-à-vis du mariage reste à établir. À la largeur native de 1 024 px, exclue de cette comparaison, U03-K avait relevé un cadre parasite sur la plage au seuil de 0,75.

## Rejeu depuis la racine du dépôt

```powershell
$python = 'target/debug/worker-runtime/python.exe'
$pool = 'target/priorites/obj-005-b-e9a18c9/pool'
$model = 'target/debug/worker-runtime/yunet/model.onnx'
foreach ($scene in 'wedding', 'beach', 'tennis', 'reception', 'night') {
    & $python -X utf8 -B worker/faces/qualify_profile.py $pool $model "--$scene-scene" --compare-scores
    if ($LASTEXITCODE) { throw "Échec de mesure pour $scene" }
}
& $python -X utf8 -B worker/faces/qualify_negatives.py $pool $model
if ($LASTEXITCODE) { throw 'Échec de mesure sur les témoins' }
```

Retenir les 44 lignes dont la largeur vaut 384 ou 512. Pour chaque largeur et seuil, additionner les entrées de `matched_iou` sur les cinq scènes, puis diviser par 14. Additionner `false_positives` sur les onze copies. Les recettes contrôlent les empreintes des copies annotées et comparent les manifestes des 144 fichiers avant et après chaque passe.

Pour le test indépendant, fixer avant inférence les événements, les annotations et les règles de traitement des zones ambiguës d’un lot distinct. Comparer les deux seuils gelés aux mêmes largeurs, avec des scènes sombres et des témoins sans visage. Le seuil applicatif reste à 0,90.
