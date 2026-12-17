# StudyDesk AI
Version de développement. Lire PROMPT_CLAUDE.md et PROGRESS.md. Le cahier des charges original se trouve dans SPECIFICATIONS.md. La décision ultérieure de l’utilisateur impose Rust avec Tauri 2, sans Electron.

Pour commencer, consulter le [guide utilisateur](docs/guide.md). Pour reprendre le développement, lire [AGENTS.md](AGENTS.md), [l’architecture](ARCHITECTURE.md), [les décisions](DECISIONS.md), [les licences](docs/licences.md) et [les vérifications](TESTING.md).

## Installer StudyDesk avec le paquet Apple

Sur Mac Apple Silicon sous macOS 14 ou ultérieur, utiliser le fichier **StudyDesk-AI-0.1.0.pkg** lorsqu’il est joint à la [préversion GitHub](https://github.com/xkz3456vx-eng/StudyDesk/releases). Double-cliquer sur le paquet, suivre les instructions du programme d’installation Apple puis ouvrir **StudyDesk AI** depuis **Applications**. Writer est intégré.

La préversion est destinée aux essais. Elle ne dispose ni de signature Developer ID ni de notarisation Apple. Si macOS la bloque, conserver les protections actives.

## Sur un Mac Apple Silicon
Utiliser macOS 14 ou ultérieur, les outils de développement Xcode, Rust stable avec Cargo et Node.js 24 avec npm. Depuis la racine du dossier extrait, exécuter les commandes suivantes.

```sh
npm ci
npm run build
npm test
npm start
```

Pour produire le [paquet de test](docs/distribution-mac.md) sur un Mac de compilation, lancer `npm run installer`. Les données de l’élève sont créées au premier lancement dans `~/Library/Application Support/fr.studydesk.app`.

Fermer le mode développement avant de lancer `npm run mac`. Cette commande cible aarch64-apple-darwin et le format app. Le résultat se trouve sous `src-tauri/target/aarch64-apple-darwin/release/bundle/macos`, ou sous `$CARGO_TARGET_DIR/aarch64-apple-darwin/release/bundle/macos` si cette variable est définie. Le dossier `target` pèse plusieurs Go : si le projet est dans OneDrive ou iCloud, définir `CARGO_TARGET_DIR` en dehors du dossier synchronisé (voir TESTING.md). La nouvelle procédure avec Writer reste à vérifier sur Apple Silicon. Au premier lancement de développement ou à la compilation du paquet, le script télécharge et vérifie une image officielle de LibreOffice. Le paquet inclut sa propre copie locale. La signature ad hoc du `.app` ne vaut pas notarisation. Consulter docs/office.md pour les limites. Aucun compte IA requis pour la bibliothèque. Pour connecter Claude Code, Codex, une clé API ou un modèle local, voir [docs/connexions.md](docs/connexions.md). Pour École Directe et Pronote (page « Vie scolaire »), voir [docs/ecole.md](docs/ecole.md).

## Documents papier

La reconnaissance de texte utilise [PaddleOCR-VL en local](docs/ocr.md). La préparation facultative du moteur et de ses poids demande Python et un premier téléchargement avec `npm run ocr:prepare`.

## Dans le cloud Linux de développement
Les scripts cloud visent Debian 13 amd64 et le chemin /workspace/StudyDesk. Lire docs/linux.md. Exécuter `bash scripts/cloud-setup.sh`, puis charger `source scripts/cloud-env.sh` et `source scripts/gtk-env.sh` dans le terminal. Exécuter `npm test`. La commande `scripts/run-gtk.sh src-tauri/target/debug/studydesk` nécessite les espaces de noms Linux. Sans affichage elle utilise Xvfb.
