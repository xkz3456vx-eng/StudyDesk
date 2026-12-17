# StudyDesk AI
Version de développement. Lire PROMPT_CLAUDE.md et PROGRESS.md. Le cahier des charges original se trouve dans SPECIFICATIONS.md. La décision ultérieure de l’utilisateur impose Rust avec Tauri 2, sans Electron.

Pour commencer, consulter le [guide utilisateur](docs/guide.md). Pour reprendre le développement, lire [AGENTS.md](AGENTS.md), [l’architecture](ARCHITECTURE.md), [les décisions](DECISIONS.md), [les licences](docs/licences.md) et [les vérifications](TESTING.md).

## Installer StudyDesk depuis une image disque

La version destinée au public doit prendre la forme d’un seul fichier **StudyDesk-AI-<version>-arm64.dmg** pour Mac Apple Silicon sous macOS 14 ou ultérieur. Une fois l’image publiée dans les [versions GitHub](https://github.com/xkz3456vx-eng/StudyDesk/releases), ouvrez-la, glissez **StudyDesk AI** dans **Applications**, éjectez l’image et ouvrez l’application depuis Applications. Le moteur Writer fait partie du paquet.

Le précédent lanceur de compilation en ZIP a été signalé comme bloqué par macOS. Ne désactivez pas les protections du Mac. Une image dont le nom finit par `-test.dmg` est réservée à la validation et peut être refusée par Gatekeeper.

## Sur un Mac Apple Silicon
Utiliser macOS 14 ou ultérieur, les outils de développement Xcode, Rust stable avec Cargo et Node.js 24 avec npm. Depuis la racine du dossier extrait, exécuter les commandes suivantes.

```sh
npm ci
npm run build
npm test
npm start
```

Pour préparer une image disque, lancer `npm run dmg` sur un Mac de compilation. Consulter [la procédure de signature et de vérification](docs/distribution-mac.md) pour le fichier public. L’ancien paquet de développement `npm run installer` reste disponible pour les essais locaux. Les données de l’élève sont créées au premier lancement dans `~/Library/Application Support/fr.studydesk.app`.

Fermer le mode développement avant de lancer `npm run mac`. Cette commande cible aarch64-apple-darwin et le format app. Le résultat se trouve sous `src-tauri/target/aarch64-apple-darwin/release/bundle/macos`, ou sous `$CARGO_TARGET_DIR/aarch64-apple-darwin/release/bundle/macos` si cette variable est définie. Le dossier `target` pèse plusieurs Go : si le projet est dans OneDrive ou iCloud, définir `CARGO_TARGET_DIR` en dehors du dossier synchronisé (voir TESTING.md). La nouvelle procédure avec Writer reste à vérifier sur Apple Silicon. Au premier lancement de développement ou à la compilation du paquet, le script télécharge et vérifie une image officielle de LibreOffice. Le paquet inclut sa propre copie locale. La signature ad hoc du `.app` ne vaut pas notarisation. Consulter docs/office.md pour les limites. Aucun compte IA requis pour la bibliothèque. Pour connecter Claude Code, Codex, une clé API ou un modèle local, voir [docs/connexions.md](docs/connexions.md). Pour École Directe et Pronote (page « Vie scolaire »), voir [docs/ecole.md](docs/ecole.md).

## Documents papier

La reconnaissance de texte utilise [PaddleOCR-VL en local](docs/ocr.md). La préparation facultative du moteur et de ses poids demande Python et un premier téléchargement avec `npm run ocr:prepare`.

## Dans le cloud Linux de développement
Les scripts cloud visent Debian 13 amd64 et le chemin /workspace/StudyDesk. Lire docs/linux.md. Exécuter `bash scripts/cloud-setup.sh`, puis charger `source scripts/cloud-env.sh` et `source scripts/gtk-env.sh` dans le terminal. Exécuter `npm test`. La commande `scripts/run-gtk.sh src-tauri/target/debug/studydesk` nécessite les espaces de noms Linux. Sans affichage elle utilise Xvfb.
