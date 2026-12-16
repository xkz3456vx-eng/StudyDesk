# Licences des composants

Inventaire initial des dépendances directes, à partir de `package-lock.json` et des manifestes des crates résolues par `src-tauri/Cargo.lock`. Il ne constitue pas un dossier complet de redistribution.

| Composants | Licences déclarées |
|---|---|
| React, React DOM, extensions Tiptap et ProseMirror utilisées, MathLive, KaTeX, html-to-text, SDK MCP, Zod | MIT |
| API JavaScript Tauri | Apache-2.0 ou MIT |
| PDF.js, mathjs | Apache-2.0 |
| DOMPurify | MPL-2.0 ou Apache-2.0 |
| lucide-react | ISC, vérifier également les notices des pictogrammes dérivés |
| rfd, rusqlite, html2text, quick-xml | MIT |
| Tauri, uuid, chrono, serde, serde_json, sha2, tempfile, semver, wait-timeout, url, ammonia, ureq, keyring, aes, md-5, flate2, hex, base64, rsa, rand, image | MIT ou Apache-2.0 |
| libloading | ISC |
| libc | MIT ou Apache-2.0 |
| rqrr | (MIT ou Apache-2.0) et ISC |

Les références aux protocoles scolaires sont précisées dans [Vie scolaire](ecole.md), dont pronotepy et EcoleDirecteMCP sous licence MIT. L’[OCR local](ocr.md) utilise un environnement Python facultatif installé séparément. Les projets PaddleOCR, PaddleX et PaddlePaddle sont publiés sous Apache-2.0. Contrôler les licences des modèles et des dépendances avant toute redistribution des poids. Le script macOS inclut LibreOffice 26.8.3 avec ses notices (MPL-2.0 et composants tiers). Voir [le moteur Office](office.md) et les [sources de cette version](https://download.documentfoundation.org/libreoffice/src/26.8.3/). Les CLI Claude Code et Codex et les modèles locaux sont fournis séparément selon leurs propres conditions.

Avant distribution, contrôler les versions verrouillées et les dépendances transitives de l’artefact Apple Silicon, conserver les textes et notices requis, vérifier les polices et les pictogrammes et examiner les obligations relatives aux composants intégrés. Aucune licence générale de StudyDesk n’est attribuée par ce document.
