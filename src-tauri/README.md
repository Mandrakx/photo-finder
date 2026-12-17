# Photo Finder sous Windows

Le démarrage local demande Node.js 20.19+ ou 22.12+, Rust 1.90 ou ultérieur avec la cible MSVC, les outils de compilation C++ de Visual Studio, le SDK Windows et le runtime Microsoft Edge WebView2.

Depuis la racine du dépôt, compiler et lancer la fenêtre avec les versions verrouillées.

```powershell
npm ci
npm run build
cargo run --locked --manifest-path src-tauri/Cargo.toml
```

Dans la fenêtre, ouvrir « Paramètres » pour lire « Le moteur local répond. » après l’appel `health_check`. Le HTML, le JavaScript React et le CSS généré par Tailwind sont embarqués dans le binaire. L’appel confirme que la fenêtre communique avec Rust par IPC et ne reçoit aucune donnée de photothèque.

## Affichage HEIC local

Sur ce poste Windows x64, Photo Finder utilise libheif 1.19.8 avec HEVC, fournie par GIMP 3 dans « C:\Program Files\GIMP 3\bin\libheif.dll ». Le chargement accepte la série 1.x à partir de 1.19 et exclut le répertoire courant et PATH. Un chemin de plugins personnalisé désactive ce chargement. Le contrôle apparaît dans Paramètres. Aucun codec n’est installé ou distribué par Photo Finder. En cas d’absence du décodeur, les autres formats continuent de fonctionner.

Pour rejouer le test HEIC avec la mire synthétique depuis la racine, lancer « cargo test --locked --manifest-path crates/indexer/Cargo.toml --test decode heic -- --include-ignored ».

## Miniatures persistantes

Dans Paramètres, « Miniatures sur ce PC » indique le nombre d’entrées, le poids des JPEG et le quota de 1 à 16 384 Mio. Le réglage initial est 1 024 Mio. Les fichiers SQLite et leur journal ajoutent une surcharge au poids des images. Le sous-dossier applicatif « thumbnails-v1 » est séparé du catalogue et des sources. Les originaux ne sont jamais modifiés.

Les miniatures orientées de 320 px maximum sont calculées à la demande et en arrière-plan après un import réussi. Les aperçus de 1 600 px sont calculés à l’ouverture. Une miniature valide reste disponible si la source devient inaccessible pendant la session. À la réouverture, les contrôles d’identité du catalogue restent obligatoires. Un volume entièrement absent au démarrage peut donc empêcher l’ouverture du profil. La clé inclut l’empreinte BLAKE3, la taille du fichier, la taille du rendu et sa version. Réindexer pour enregistrer une modification du contenu original.
