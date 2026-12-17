# Vérifications

## Connexions IA, 16/12/2026

- `npm test` réussit : 18 tests Node et 25 tests Rust, dont 6 dans `connect_tests.rs`. Ces 6 tests couvrent :
  - la validation des adresses ;
  - les formats Anthropic et OpenAI contre un faux serveur local (en-têtes vérifiés) ;
  - les erreurs, sans fuite de la clé ;
  - le refus des redirections ;
  - l’absence de secret dans `connections.json` ;
  - les CLI factices, qui ne répondent que si les options restreintes sont présentes.
- **Essais réels** (moteur, `--engine`) : `ai.cliTest` sur Claude Code et sur Codex répond « OK ».
- **Interface**, dans le navigateur intégré relié au vrai moteur : test de Claude Code ; clé fictive contre un faux service sur `127.0.0.1:4518`, avec enregistrement, chargement des modèles, test et suppression ; contrôle du Trousseau avec `security find-generic-password -s fr.studydesk.app.ai`.
- **HTTPS réel par le moteur** : la liste publique des modèles d’OpenRouter renvoie 472 modèles.
- **Adresses préréglées** : chacune répond 401 ou 400 à une clé fictive (200 pour OpenRouter, dont la liste est publique). Aucune ne répond 404.
- **CLI déconnectées** : simulées avec `CLAUDE_CONFIG_DIR` et `CODEX_HOME` vides. Le test échoue en moins d’une seconde avec l’invitation à « Se connecter ».
- **Restent à essayer** :
  - une vraie clé, dans le `.app` ;
  - un modèle local ;
  - le bouton « Se connecter », qui ouvre le Terminal et ne peut pas être testé sans vous.

## Profil étudiant, 16/12/2026

- Pour lancer le `.app` sur une bibliothèque de test, passer par LaunchServices, sans quoi macOS ne fournit pas de capture de la fenêtre :

  ```sh
  open -n --env STUDYDESK_LIBRARY=/chemin/absolu "…/StudyDesk AI.app"
  ```

- Si `vite build` ou `npm test` bloque, chercher les fichiers déchargés par OneDrive avec `ls -lOR node_modules | grep -c dataless`, puis lancer `npm ci`.
- `npm test` réussit : 18 tests Node et 19 tests Rust.

## Profil étudiant (V7.2), 15/12/2026

- `npm test` réussit :
  - 18 tests Node, dont `test/profile.test.cjs`, qui lance deux sessions MCP réelles (« claude » et « codex ») sur le vrai moteur ;
  - 19 tests Rust, dont 6 dans `profile_tests.rs` : migration v1 vers v2, règles des agents, oubli vérifié dans les octets du fichier, historique et restauration, sections partagées, export et import.
  - Le test MCP compile le moteur avec `cargo build --no-default-features`.
- **Interface** : build de production essayé dans le navigateur intégré, relié au vrai moteur par un banc d’essai local placé hors du dépôt, sur une bibliothèque de test, avec des données fictives. Parcours effectué :
  - présentation et questionnaire ;
  - observation ajoutée par MCP ;
  - origine, correction, historique et restauration ;
  - oubli, contrôlé en base et dans le Markdown ;
  - désactivation de l’apprentissage, contrôlée en base.
- **Hors parcours** : la capture de la fenêtre native a été refusée par macOS (aucune image fournie). Le parcours dans le `.app` et les dialogues d’export et d’import restent à essayer.
- **Bibliothèque de test du `.app`** : `STUDYDESK_LIBRARY=/chemin/absolu "…/StudyDesk AI.app/Contents/MacOS/studydesk"`. Le lecteur PDF ne lit les fichiers que sous le dossier de données de l’application.

## Mac Apple Silicon, 15/12/2026

Environnement : macOS 27.2.1 arm64, Command Line Tools, rustc et cargo 1.100.1, Node 26.10.0, npm 11.19.1. LibreOffice est absent.

- `npm ci` et `npm run build` réussissent. Vite signale des modules de plus de 500 ko.
- `npm test` réussit :
  - 16 tests Node à cette étape : 12 d’origine et 4 dans `test/desktop.test.cjs` ;
  - 13 tests Rust ;
  - 1 test ignoré, la conversion LibreOffice (non exécutable ici).
- Les nouveaux tests échouent bien si l’on retire un correctif. L’essai a été fait en supprimant le `z-index` du calque de texte PDF.
- `cargo check` réussit avec les fonctions bureau, qui n’étaient pas couvertes par `npm test`.
- `npm run mac` produit `StudyDesk AI.app`, que l’on a ouvert et piloté réellement. Voir [docs/acceptance.md](docs/acceptance.md) pour les résultats scénario par scénario et PROGRESS.md pour les défauts corrigés.
- Bibliothèque de test : `~/Library/Application Support/fr.studydesk.app`, absente avant l’essai. Elle contient des données fictives. Le PDF de test a été généré localement.

### Recommandations pour reproduire

- Placer le dossier de compilation hors de OneDrive et iCloud. Le dossier `target` pèse plusieurs Go et la synchronisation ralentit tout. La compilation de cette session utilisait `CARGO_TARGET_DIR=~/Library/Caches/studydesk-target`, ce qui déplace aussi le `.app` produit.
- Garder la bibliothèque de test hors d’un dossier synchronisé, car SQLite y utilise un journal WAL.

```sh
npm test
CARGO_TARGET_DIR=~/Library/Caches/studydesk-target npm run mac
open ~/Library/Caches/studydesk-target/aarch64-apple-darwin/release/bundle/macos/StudyDesk\ AI.app
```

### Contrôle manuel de régression

Ces points nécessitent la fenêtre native.

1. Taper dans une leçon puis faire ⌘Q immédiatement. Après réouverture, le texte doit être présent.
2. Glisser pour sélectionner une ligne d’un PDF, puis cliquer sur « Créer un exercice ». L’énoncé doit correspondre exactement à la sélection.
3. Vérifier que le menu et les dialogues de fichiers sont en français.

## Session Codex précédente (Linux x86-64)

- `npm run build` et `cargo build` réussissaient, avec un binaire de développement WebKitGTK.
- `npm test` réussissait avec 12 tests Node et 13 tests Rust. Le test LibreOffice avait été exécuté à part :

```sh
cargo test --locked --manifest-path src-tauri/Cargo.toml --no-default-features office:: -- --include-ignored
```

- Les essais Chromium de composants utilisaient des adaptateurs isolés.

## Pronote et messages d’erreur

`npm run build` et `npm test` réussis, y compris le test de non-divulgation. `pronote_demo` lancé, échec dès l’ouverture de la page, proxy HTTP 403. Connexion réelle non vérifiée.

À vérifier sur Mac — Relancer `cargo test --manifest-path src-tauri/Cargo.toml --no-default-features -- --ignored pronote_demo` avec accès réseau. Vérifier ensuite QR et Trousseau dans le .app sur bibliothèque temporaire.

## École Directe en lecture seule

`npm run build` et `npm test` réussis (20 Node, 38 Rust). Serveur local uniquement, TOTP, famille avec et sans enfant, expiration 520/521/525, refus sans relance. Aucune connexion réelle.

À vérifier sur Mac — Seul l’élève peut essayer son compte, vérifier le Trousseau et contrôler le premier enfant affiché pour un compte famille.

## Formules des exports Word, ODT et PDF

`npm run build` et `npm test` réussis (21 Node, 38 Rust). Test des 100 entrées de palette. Test ignoré `libreoffice_round_trip` réussi séparément avec LibreOffice 25.2.3.2 et pdftotext sur les trois formats.

À vérifier sur Mac — Avec le moteur ARM64 intégré, exporter une leçon avec fractions et matrices depuis le .app et contrôler la mise en page dans Writer et Aperçu.

## Aide guidée sur un exercice

`npm run build` et `npm test` réussis (21 Node, 39 Rust). Faux fournisseur HTTP, refus sans accord, agent tiers, document modifié, réponse invalide, exclusion du brouillon et des CLI pour les documents privés.

À vérifier sur Mac — Essayer le .app avec une bibliothèque temporaire, un modèle réellement hors ligne, puis si souhaité un exercice fictif non privé avec CLI ou API. Vérifier le Trousseau, la progression et l’absence de solution. Aucun modèle réel testé.

## Profil étudiant et assistance personnalisée

`npm run build`, `npm test` (21 Node, 40 Rust) et `node --test test/tutor.browser.cjs` réussis. Chromium et vrai moteur Rust sur bibliothèque temporaire avec fournisseur HTTP de test. Scénarios 85, 86, 87 et 97 exercés, refus et apprentissage désactivé inclus.

À vérifier sur Mac — Vérifier sur une bibliothèque de test le .app, la présentation des propositions, le Trousseau et la pertinence des conseils et indices avec un modèle réel. Le test Chromium accepte `CHROMIUM` pour le chemin de l’exécutable.

## Accessibilité des cahiers et recherche au clavier

`npm run build`, `npm test` (21 Node, 40 Rust) et `node --test test/*.browser.cjs` réussis. À 860 × 590, création, choix persistants, Ctrl+K, recherche sans accent, Ctrl+N, sauvegarde immédiate à la navigation et thème sombre après rechargement. Requêtes web externes bloquées dans Chromium.

À vérifier sur Mac — Vérifier VoiceOver, ⌘K, ⌘N, fermeture via le Dock, fonctionnement Wi-Fi coupé et performances sur le M4.

## Import par lot et bilan des échecs

`npm run build`, `npm test` (21 Node, 42 Rust), `cargo check --manifest-path src-tauri/Cargo.toml --locked` avec WebKitGTK et trois passages de `node --test test/*.browser.cjs` réussis. Lot de 300 TXT, un SVG et un PDF absent, plus une restauration entre fichiers. Dialogue natif non testé.

À vérifier sur Mac — Sélectionner plusieurs fichiers sur une bibliothèque temporaire, vérifier le bilan et le premier document ouvert, mesurer durée et mémoire avec de gros PDF et des documents Office.

## Guide de prise en main et documentation de reprise

Liens locaux vérifiés. `npm run build`, `npm test` (21 Node, 42 Rust), les deux parcours Chromium et `libreoffice_round_trip` réussis. La démonstration Pronote reste bloquée par le proxy.

À vérifier sur Mac — Reprendre le guide dans une bibliothèque temporaire, vérifier installation, Trousseau, rendu et parcours réels. Décisions ouvertes dans `DECISIONS.md`.

## Moteur Writer intégré

`npm run build`, `npm test` (21 Node, 44 Rust), deux parcours Chromium, `cargo check` Tauri et `bash -n` réussis. LibreOfficeKit 25.2.3.2 a réussi `libreoffice_round_trip` et `--check-writer`, y compris un contrôle dans un dossier déplacé sans variable de développement.

À vérifier sur Mac — Le proxy Linux refuse le DMG (403). Vérifier `npm run installer`, les signatures, l’installation et la mise à jour sans affecter une autre copie de LibreOffice. Tester hors ligne sur une bibliothèque temporaire. Pas de notarisation. Vérifier les licences avant redistribution.

## Modifier une copie dans StudyDesk

`npm run build`, `npm test` (21 Node, 45 Rust), `cargo check` Tauri et trois parcours Chromium réussis, dont la correction d’un RTF avec exposant et le retour à l’original. `--check-writer` et les deux tests LibreOfficeKit passent. Les copies des trois formats sont modifiées puis réexportées en ODT et relues. Originaux identiques octet par octet.

À vérifier sur Mac — Importer dans une bibliothèque temporaire, modifier une copie, rouvrir l’original et contrôler les tableaux et les formules après export dans un nouveau fichier.

## Mise en page et aperçu paginé Writer

`npm run build`, `npm test` (21 Node, 46 Rust), quatre parcours Chromium et trois tests LibreOfficeKit réussis. Vérification visuelle de l’aperçu à 860 × 590. Poppler retrouve le format A4 paysage, deux colonnes et les champs actualisés sur chaque page après conversion des trois formats.

À vérifier sur Mac — Dans une bibliothèque temporaire, tester zoom, fermeture par Échap, pagination et impression via Aperçu. Comparer les polices et les sauts de page sur Mac. Le contrôle automatique du paquet reste à exécuter.

## Styles du texte dans les exports Writer

`npm run build`, `npm test` (21 Node, 47 Rust), `cargo check` Tauri, quatre parcours Chromium et quatre tests LibreOfficeKit réussis. Poppler retrouve le texte centré, sa taille de 24 points et sa couleur en PDF et après réouverture des DOCX et ODT. Le navigateur vérifie la transmission du surlignage et de l’interligne.

À vérifier sur Mac — Comparer les polices disponibles, les tableaux, le surlignage et l’interligne dans le .app puis dans les documents exportés. Une police absente peut être remplacée.

## Séparer Writer de WebKit

Compilation Tauri complète, `--check-writer` avec puis sans chemin de développement dans un dossier déplacé, `npm run build`, `npm test` (21 Node, 47 Rust), quatre tests LibreOfficeKit et quatre parcours Chromium réussis.

À vérifier sur Mac — Contrôler les deux exécutables et le paquet imbriqué avec `npm run installer`, puis essayer les conversions hors ligne sans LibreOffice dans /Applications.

## PaddleOCR-VL local pour les documents papier

`npm run build`, `npm test` (21 Node, 49 Rust), compilation Tauri et six parcours Chromium réussis. Parcours photo avec fournisseur de test et erreur réelle sur PDF sans modèles. PaddlePaddle 3.3.1, PaddleOCR et PaddleX 3.8.0 installés dans un environnement isolé, `pip check` et chargement de l’API réussis. Le proxy refuse les poids (HTTP 403). La préparation et l’essai réel sur page synthétique ont échoué faute de modèles. Aucune reconnaissance réelle validée.

À vérifier sur Mac — Suivre `docs/ocr.md` pour préparer les poids, lancer le test synthétique puis vérifier hors ligne sur des pages fictives. Contrôler les accents, chiffres et formules, le lien vers la bonne page, le temps et la mémoire sur M4.

## Installateur Apple Silicon en un fichier

Linux — `npm run build` et `npm test` réussis (21 Node, 49 Rust). Scripts contrôlés avec `bash -n` et `zsh -n`. Le parcours GitHub doit vérifier sur Mac la création du paquet, son installation dans Applications et les conversions Writer dans le logiciel installé. Restent à contrôler le premier lancement dans Finder, Gatekeeper, le Trousseau et la mise à jour sur M4.

## Un seul téléchargement pour installer la préversion sur Mac

GitHub Actions a refusé la compilation macOS avant le démarrage du travail, en raison d’un blocage de facturation du compte (exécution 50040711918). Le ZIP permet la préparation sur un Mac Apple Silicon. Le lanceur vérifie les empreintes des sources et des outils, lance la création du paquet avec Writer et ouvre le programme d’installation Apple. Le paquet reste dans Téléchargements.

**Linux** — `npm run build` et `npm test` réussis, 21 tests Node et 49 Rust. Contrôle de syntaxe des scripts et des empreintes des distributions ARM64 de Node et rustup.

**Sur Mac** — Tester le lanceur téléchargé, la préparation des outils, le paquet, Writer et la mise à jour. La compilation et le premier lancement natifs restent à vérifier. Le paquet de test est sans signature Developer ID ni notarisation. Les modèles OCR restent facultatifs.

## Image disque pour Mac Apple Silicon

Le lanceur .command est bloqué chez l’utilisateur. La préparation du DMG dépose dans le volume l’application complète avec Writer et le raccourci Applications. Elle vérifie une copie après éjection. Le mode de distribution utilise des références au Trousseau pour la signature Developer ID et la notarisation. Le mode GitHub produit une image de test si le Mac de compilation est disponible.

**Linux** — `npm run build` et `npm test` réussis (25 Node et 49 Rust). Quatre tests de préparation avec des outils de test couvrent le contenu du volume, l’absence du moteur, la configuration incomplète et les étapes de notarisation. Le script refuse la fabrication native sous Linux.

**Sur Mac** — Vérifier la compilation réelle, le chargement de Writer après copie, la signature et la notarisation Apple, Gatekeeper après téléchargement, le Trousseau et la mise à jour. Aucun DMG validé lors des essais Linux.

## Publication du DMG de test

Sous Linux, `npm run build` et `npm test` réussissent (25 tests Node, 49 Rust, 5 ignorés). YAML lu et commandes vérifiées avec `bash -n`. Lors d’un essai hors ligne avec une commande GitHub de test, la publication refuse un fichier absent, vide, altéré ou sans empreinte. Avec une empreinte conforme, vérification du tag, du commit, du lien direct et du mode préversion.

À vérifier sur GitHub et Mac dès que la compilation est possible — pièce jointe réelle, empreinte après téléchargement, ouverture avec Gatekeeper actif, copie dans Applications, éjection, Writer et Trousseau.

## Préversion PKG

Sous Linux, `npm run build` et `npm test` réussissent (25 Node et 49 Rust, 5 ignorés). Lecture YAML et syntaxe Bash vérifiées. Cinq essais hors ligne de la publication vérifient le refus d’un fichier absent, vide, altéré ou sans empreinte, puis le nom du paquet et le lien de téléchargement pour une empreinte conforme.

Sur Mac, vérifier le reçu `fr.studydesk.app.pkg`, l’application installée et Writer. Après téléchargement, comparer l’empreinte publiée, vérifier Gatekeeper et la première ouverture, puis tester le Trousseau et la conservation des données après réinstallation sur un compte de test.

## Choix du modèle et deuxième avis

Linux — `npm run build` et `npm test` réussis (25 tests Node, 51 Rust, 5 ignorés). Les doublures de Codex et Claude Code vérifient les options de modèle et d’effort, les deux sens de routage, les métadonnées absentes ou ambiguës, le refus des options invalides, des envois privés distants et des accords périmés.

Après `cargo build --manifest-path src-tauri/Cargo.toml --no-default-features`, exécuter `node --test test/tutor.browser.cjs`. Deux parcours Chromium avec bibliothèques temporaires vérifient le réglage par tâche, le consentement, l’annulation de la relecture, son résultat et la confirmation du profil.

Sur Mac — Tester les identifiants et niveaux autorisés par chaque abonnement, le modèle communiqué, une relecture dans chaque sens avec du texte fictif, le refus d’un modèle indisponible et le Trousseau. Aucun essai réel de ces nouveaux réglages effectué ici.

## Vérification du README

`npm run build` et `npm test` réussis sous Linux (25 tests Node et 51 Rust, 5 ignorés). Contrôles documentaires réussis pour 30 liens locaux, 11 ancres, la syntaxe des six blocs de commandes et les noms des scripts npm. Le lien du PKG et l’empreinte SHA-256 du fichier téléchargé correspondent aux métadonnées GitHub de la préversion 3. Les commandes macOS n’ont pas été exécutées pendant cette révision documentaire.

## Mise à jour vers 0.1.1

Sous Linux, build et tests réussis (25 Node et 51 Rust, 5 ignorés), deux parcours Chromium dont le focus sur les deux champs depuis les raccourcis et l’enregistrement par tâche. Le test `node test/installed-models.cjs src-tauri/target/debug/studydesk` vérifie les réglages de chaque outil après redémarrage du moteur, sans contacter de fournisseur. Syntaxe Bash et préparation des notes de version vérifiées hors ligne.

Sur le Mac GitHub, la publication exige l’installation de la préversion 3 puis de la 4, la vérification des versions, de Writer et le même test du moteur installé. Sur un Mac personnel, vérifier Gatekeeper, le Trousseau et les modèles autorisés par les deux abonnements.

## École Directe après validation

Linux — `npm run build` et `npm test` réussis (25 Node et 53 Rust, 5 ignorés). Le serveur local couvre une validation incomplète et une connexion finale interrompue sans nouvel essai. Les deux parcours de `node --test test/school.browser.cjs` échouent sur l’interface de la préversion 3 et passent après correction avec une bibliothèque temporaire et un service scolaire de test. Ils vérifient la double soumission, l’erreur conservée, le retour au formulaire et la synchronisation d’un compte enregistré.

Sur Mac, seul l’élève peut confirmer le parcours réel et le Trousseau. Aucun appel à École Directe pendant ces essais.
