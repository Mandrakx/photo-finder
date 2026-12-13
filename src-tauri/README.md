# Photo Finder sous Windows

Le démarrage local demande Rust 1.90 ou ultérieur avec la cible MSVC, les outils de compilation C++ de Visual Studio, le SDK Windows et le runtime Microsoft Edge WebView2.

Depuis la racine du dépôt, compiler et lancer la fenêtre avec les versions verrouillées.

```powershell
cargo run --locked --manifest-path src-tauri/Cargo.toml
```

La fenêtre doit afficher « Le moteur local répond. » après l’appel `health_check`. La page et le script sont embarqués dans le binaire. L’appel confirme que la fenêtre communique avec Rust par IPC et ne reçoit aucune donnée de photothèque.
