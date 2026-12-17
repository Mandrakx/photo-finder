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
