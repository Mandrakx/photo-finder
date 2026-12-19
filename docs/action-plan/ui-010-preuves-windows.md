# UI-010 — Preuves Windows

Reprise A0 sur `task/ui-010`, base `5af7b18`, worktree `.worktrees/ui-010`. Budget de 10 000 tokens et échéance au 14 décembre 2026 à 23 h 53 UTC. Le registre local porte la réservation propre à UI-010.

- `cargo test --offline --manifest-path src-tauri/Cargo.toml` — 9 tests exécutés avec succès. Le test du protocole worker nécessite `PHOTO_FINDER_TEST_PYTHON` et reste ignoré.
- `cargo test --offline --manifest-path crates/source-access/Cargo.toml` — 25 tests réussis, y compris les tests de documentation.
- Clippy avec `--all-targets -- -D warnings` sur les deux manifestes et `npm run build` — réussis.
- Le test de persistance crée un profil applicatif Windows distinct sous `src-tauri/target`. Après recréation de l'état Rust, il retrouve le dossier avec le même identifiant, les formats, le quota et le périphérique. Il vérifie la déduplication et la persistance du retrait, puis refuse le recouvrement, un catalogue présent, une version inconnue et un lien physique. Les octets, la date de modification, les permissions et la liste des fichiers du dossier synthétique contrôlé restent identiques. La session Windows habituelle et les photos réelles sont hors de la recette.

La clôture UI-010 attend la recette du sélecteur natif WebView2 avec relance de l'interface, le signalement des décodeurs indisponibles, l'application effective du quota et du périphérique, et le raccordement au registre du catalogue. Ce raccordement doit aussi définir la rétention des révisions contenant des chemins retirés. L'application du périmètre à l'indexation relève d'INT-001.

[ADR-0023](../adr/0023-settings-publication.md)
