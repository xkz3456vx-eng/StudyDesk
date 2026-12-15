# Vérifications de la session Linux
- npm run build a réussi, avec avertissements Vite de taille de certains modules.
- cargo build --locked --manifest-path src-tauri/Cargo.toml a compilé le binaire graphique de développement Linux avec WebKitGTK.
- npm test a réussi avec 12 tests Node et 13 tests Rust. Le test supplémentaire de LibreOffice est ignoré par défaut. La commande ci-dessous l’a exécuté séparément avec succès, y compris les conversions DOCX, ODT et PDF.
- Les essais isolés sous Chromium ont couvert notamment le texte riche et les équations, le PDF, des tracés et des cartes. Les adaptateurs de ces essais ne valident pas la fenêtre Tauri complète.
- Les essais MCP ont utilisé le vrai moteur Rust avec une base temporaire. Les tests ne couvrent pas de session de génération distante ni l’ensemble des 44 critères.
- Voir PROGRESS.md pour les limites. Refaire ces contrôles après extraction de l’archive.

```sh
npm test
cargo test --locked --manifest-path src-tauri/Cargo.toml --no-default-features office:: -- --include-ignored
```
