# StudyDesk AI
Version de développement. Lire PROMPT_CLAUDE.md et PROGRESS.md. Le cahier des charges original se trouve dans SPECIFICATIONS.md. La décision ultérieure de l’utilisateur impose Rust avec Tauri 2, sans Electron.

Pour commencer, consulter le [guide utilisateur](docs/guide.md). Pour reprendre le développement, lire [AGENTS.md](AGENTS.md), [l’architecture](ARCHITECTURE.md), [les décisions](DECISIONS.md), [les licences](docs/licences.md) et [les vérifications](TESTING.md).

## Installer la préversion sur Mac

Télécharger **StudyDesk-Mac-Installer.zip** depuis les [versions GitHub](https://github.com/xkz3456vx-eng/StudyDesk/releases). Décompresser le dossier complet, puis ouvrir **Installer StudyDesk.command**. Laisser le fichier `StudyDesk.tar.gz` à côté du lanceur. Terminal affiche les étapes. Une fois la compilation terminée, le programme d’installation Apple ouvre le fichier `.pkg`, également conservé dans Téléchargements.

Ce lanceur de test compile sur le Mac. Il faut macOS 14 ou ultérieur, une puce Apple Silicon, Internet et environ 15 Go libres. Accepter les outils Apple si macOS les demande. Node et Rust sont préparés dans un dossier de travail et le cache de StudyDesk. Writer est préparé pour le paquet. Les modèles OCR sont facultatifs. Cette procédure ne bénéficie pas de signature Developer ID ni de notarisation et reste à vérifier sur Mac. Ne désactivez pas les protections de macOS.

Pour reproduire le ZIP depuis une révision validée, lancer `bash scripts/pack-installer.sh` avec Git, zip et unzip. Le script utilise uniquement les fichiers du commit courant.

## Sur un Mac Apple Silicon
Utiliser macOS 14 ou ultérieur, les outils de développement Xcode, Rust stable avec Cargo et Node.js 24 avec npm. Depuis la racine du dossier extrait, exécuter les commandes suivantes.

```sh
npm ci
npm run build
npm test
npm start
```

Pour obtenir un installateur, lancer `npm run installer`. La commande produit `release/StudyDesk-AI-<version>.pkg`. Un double clic sur ce fichier installe l’application dans `/Applications`. Les données de l’élève sont créées au premier lancement dans `~/Library/Application Support/fr.studydesk.app`, puis conservées lors des mises à jour.

Le paquet n’est pas signé. macOS demande alors de confirmer l’ouverture : clic droit sur le fichier, puis « Ouvrir », ou bien Réglages Système, puis Confidentialité et sécurité, puis « Ouvrir quand même ».

Fermer le mode développement avant de lancer `npm run mac`. Cette commande cible aarch64-apple-darwin et le format app. Le résultat se trouve sous `src-tauri/target/aarch64-apple-darwin/release/bundle/macos`, ou sous `$CARGO_TARGET_DIR/aarch64-apple-darwin/release/bundle/macos` si cette variable est définie. Le dossier `target` pèse plusieurs Go : si le projet est dans OneDrive ou iCloud, définir `CARGO_TARGET_DIR` en dehors du dossier synchronisé (voir TESTING.md). La nouvelle procédure avec Writer reste à vérifier sur Apple Silicon. Au premier lancement de développement ou à la compilation du paquet, le script télécharge et vérifie une image officielle de LibreOffice. Le paquet inclut sa propre copie locale. La signature ad hoc du `.app` ne vaut pas notarisation. Consulter docs/office.md pour les limites. Aucun compte IA requis pour la bibliothèque. Pour connecter Claude Code, Codex, une clé API ou un modèle local, voir [docs/connexions.md](docs/connexions.md). Pour École Directe et Pronote (page « Vie scolaire »), voir [docs/ecole.md](docs/ecole.md).

## Documents papier

La reconnaissance de texte utilise [PaddleOCR-VL en local](docs/ocr.md). La préparation facultative du moteur et de ses poids demande Python et un premier téléchargement avec `npm run ocr:prepare`.

## Dans le cloud Linux de développement
Les scripts cloud visent Debian 13 amd64 et le chemin /workspace/StudyDesk. Lire docs/linux.md. Exécuter `bash scripts/cloud-setup.sh`, puis charger `source scripts/cloud-env.sh` et `source scripts/gtk-env.sh` dans le terminal. Exécuter `npm test`. La commande `scripts/run-gtk.sh src-tauri/target/debug/studydesk` nécessite les espaces de noms Linux. Sans affichage elle utilise Xvfb.
