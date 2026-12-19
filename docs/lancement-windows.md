# Lancer Photo Finder sous Windows

Depuis le dossier qui contient le binaire de développement ou le binaire installé, ouvrez PowerShell 7.

| Mode | Commande | Profil |
|---|---|---|
| Habituel | `.\photo-finder.exe` | `io.github.mandrakx.photofinder` |
| Recette | `.\photo-finder.exe --profil-recette essai-indexation` | `io.github.mandrakx.recette.essai-indexation` |

Le nom d’une recette commence par une lettre minuscule ou un chiffre et contient jusqu’à 48 lettres minuscules ASCII, chiffres ou tirets. Un nom neuf ouvre une photothèque vide. Gardez le même nom lors des relances pour retrouver les dossiers, les photos et les annotations de cette recette. Utilisez des copies ou des photos synthétiques.

Le titre de la fenêtre indique l’identifiant actif. À chaque démarrage, `logs/photo-finder.log` dans le profil indique aussi sa racine sur la ligne `APP_PROFILE`. Pour obtenir cette information sans lancer la galerie ni ouvrir le catalogue, utilisez l’une de ces commandes.

```powershell
.\photo-finder.exe --afficher-profil | ConvertFrom-Json
.\photo-finder.exe --afficher-profil --profil-recette essai-indexation | ConvertFrom-Json
```

Sous Windows, le profil est dans le dossier utilisateur LocalAppData, généralement `%LOCALAPPDATA%\<identifiant>`. Il contient `settings.json` et le catalogue local, dont le marqueur `catalog-files-v1` désigne les fichiers SQLite. Ce marqueur dépend des identités du dossier et de ses fichiers. Une copie brute du dossier ne constitue pas un profil réouvrable.

Fermez la recette puis relancez le binaire sans argument pour retrouver le profil habituel. Utilisez le binaire standard, compilé avec l’identifiant du dépôt. Un ancien binaire compilé avec un identifiant de recette conserve son propre profil. Si les dossiers ou annotations attendus manquent après une mise à jour, vérifiez l’identifiant et la racine, puis conservez le catalogue, les sauvegardes et le journal avant toute réindexation.

## Rejouer la qualification U00.1

La recette compare le binaire de référence et le candidat sur un catalogue logique copié dans des fichiers propres au profil nommé. Préparez un identifiant unique composé comme indiqué ci-dessus. Compilez la référence avec `TAURI_CONFIG.identifier` à `io.github.mandrakx.recette.<nom>` et conservez son exécutable. Compilez le candidat avec la configuration standard.

Dans le checkout du candidat, définissez `PHOTO_FINDER_PROFILE_FIXTURE` sur un répertoire temporaire encore absent et `PHOTO_FINDER_PROFILE_COPY` sur le profil LocalAppData de la recette, encore absent. Lancez le test ignoré `seed_profile_update_catalog` avec `cargo test --locked -p photo-finder --lib seed_profile_update_catalog -- --ignored` via `controler-lot.ps1`. Le test conserve le catalogue de référence et un instantané SQLite dans le répertoire temporaire.

Exécutez ensuite `src-tauri/tests/qualify-profile-update.ps1` via le même contrôleur, phase `Recette`, commande `pwsh`, arguments `-NoProfile -File` suivis du chemin du script et de `-Reference`, `-Candidate`, `-Fixture` et `-Case`. L’option `-Distribution` ajoute la vérification du profil habituel du binaire installé.

## Préparer l’indexation dans une sortie Cargo neuve

Sous Windows x64, définissez `PHOTO_FINDER_METADATA_RUNTIME` sur un dossier `worker-runtime` qualifié selon IDX-005. Il doit contenir `strawberry/perl/bin`, `strawberry/perl/lib`, `exiftool/exiftool` et `exiftool/lib`. Pour réunir le moteur facial et celui de métadonnées, configurez aussi `PHOTO_FINDER_FACE_ASSETS` avec les archives et modèles locaux avant le premier build de cette sortie.

```powershell
$env:PHOTO_FINDER_METADATA_RUNTIME = 'C:/chemin/worker-runtime'
$env:PHOTO_FINDER_FACE_ASSETS = 'C:/chemin/face-assets'
npm run build
$env:CARGO_TARGET_DIR = 'target/recette-index'
cargo build --offline --locked --bin photo-finder
pwsh -NoProfile -File src-tauri/tests/qualify-gallery-webview.ps1 -IndexingExecutable target/recette-index/debug/photo-finder.exe
```

Cargo copie les composants de métadonnées dans `worker-runtime`, à côté du binaire. La recette vérifie les fichiers attendus, enregistre un dossier de deux copies de JPEG synthétiques dans un profil sans catalogue, puis sélectionne le sous-dossier contenant les copies dans l’arbre. Elle contrôle les vignettes dans la galerie, puis rouvre le profil et vérifie que les deux photos sont déjà à jour au second passage. Utilisez une sortie Cargo neuve pour changer de version du runtime.
