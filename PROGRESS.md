# Point de reprise 0.1.0

Le dépôt xkz3456vx-eng/StudyDesk était vide à l’arrivée. Le travail est publié sur GitHub depuis le 16/12/2026 ; les notes de reprise pour les agents sont dans AGENTS.md. La cible finale figure dans SPECIFICATIONS.md, et ce projet reste un chantier de développement. La matrice des 44 scénarios se trouve dans [docs/acceptance.md](docs/acceptance.md).

## Vie scolaire : École Directe et Pronote en direct, 16/12/2026

- **Demande** : se connecter par l’API plutôt que par MCP. Tout est réécrit en Rust (`src-tauri/src/ecoledirecte.rs`, `pronote.rs`, `school.rs`) ; protocole et sources dans [docs/ecole.md](docs/ecole.md). Page « Vie scolaire » (`src/School.tsx`).
- **École Directe** : identifiant et mot de passe, question de sécurité (choix de l’élève, une tentative) ou code TOTP. Les réponses `cn`/`cv` sont gardées pour éviter la question ensuite. Lecture de l’emploi du temps (14 jours), des devoirs avec leur texte et des notes.
- **Pronote** : QR code (capture collée ou image, code à 4 chiffres ; marche avec un ENT) ou identifiant et mot de passe, aussitôt échangés contre un jeton d’appli mobile : le mot de passe n’est pas gardé. Code PIN de sécurité pris en charge. Lecture de l’emploi du temps, des devoirs et des notes de toutes les périodes.
- **Sécurité** : secrets uniquement dans le Trousseau (`fr.studydesk.app.school`) ; `school.json` (métadonnées) et `school-cache.json` (données) sont hors de la bibliothèque sauvegardée ; opérations réservées à l’élève (refusées aux agents) ; aucun nouvel essai automatique après un refus.
- **Vérifié** : chiffrement AES comparé à `openssl`, deflate, RSA, analyse de la page Pronote, QR code et code faux ; parcours École Directe complet contre un faux serveur (question, réponse, connexion finale avec `cn`/`cv`, en-têtes GTK et jeton, données, aucun secret dans les fichiers) ; refus sans nouvel essai ; page affichée et messages d’erreur via le vrai moteur.
- **Non vérifié** : aucune connexion réelle (ni ton compte École Directe, ni un serveur Pronote). Le protocole Pronote n’a été comparé qu’à pronotepy. Test réel facultatif sur le serveur de démonstration public : `cargo test --manifest-path src-tauri/Cargo.toml --no-default-features -- --ignored pronote_demo`.

## Éditeur d’équations visuel, 16/12/2026

- **Décision de l’utilisateur** : « pas de LaTeX ». Le §13.1 prévoyait une saisie visuelle et une saisie LaTeX ; seule la saisie visuelle est gardée. Le LaTeX reste le format interne (`data-latex`, rendu KaTeX), donc les équations existantes, les sauvegardes et les outils MCP ne changent pas.
- **Saisie** : champ MathLive (`src/MathInput.tsx`), chargé à la demande. `/` crée une fraction, `^` un exposant, `_` un indice, `*` donne ×, « pi », « sqrt », « alpha »… se transforment. Ces trois structures sont déclenchées par le caractère produit, pas par la touche, pour fonctionner en AZERTY. Le mode LaTeX (Échap, `\`) et les copies « LaTeX / ASCIIMath / MathML » du menu sont retirés.
- **Palette** : `src/mathPalette.ts`, 100 entrées en 6 catégories (structures, opérations, relations, grec, ensembles et logique, flèches et géométrie), libellés français pour VoiceOver. Le test `test/equation.test.cjs` vérifie que chacune s’affiche avec KaTeX.
- **Hors ligne** : polices de MathLive groupées par Vite, sons désactivés, aucune requête réseau ; la politique de sécurité du `.app` n’a rien bloqué.
- **Vérifié dans le `.app`** : `/`, `*`, « pi », `^` (caractère direct), Entrée, palette, modification, fermeture sans insertion. **Non vérifié** : la touche morte `^` d’un vrai clavier AZERTY (l’outil de test envoie des caractères, pas des touches), VoiceOver.
- **Reste** : l’export Word, ODT et PDF écrit toujours les formules en code LaTeX (`docs/office.md`). À corriger avec LibreOffice installé pour pouvoir tester.

## Installateur et choix de l’agent, 16/12/2026

- **Installateur** : `npm run installer` produit `release/StudyDesk-AI-0.1.0.pkg` (7,9 Mo). Le paquet installe l’application dans `/Applications`, et il est non relogeable : il ne « met pas à jour » une copie trouvée ailleurs sur le disque. Il n’est ni signé ni notarisé, et il n’a pas été installé pendant la session, car l’installation demande le mot de passe administrateur.
- **Choix de l’agent** : agent principal, agent de vérification, ordre de secours et règle « privé = local uniquement », enregistrés dans `routing.json`. La fonction `connect::route` donne l’ordre d’essai et elle est testée. Ces réglages ne sont pas encore utilisés, faute de fonction d’IA.

## Connexion des IA, 16/12/2026

- **Page « Agents IA » refaite** :
  - Claude Code et Codex en trois étapes guidées : installer (page officielle), se connecter (le Terminal s’ouvre sur la commande officielle), tester (réponse réelle) ;
  - clés API pour n’importe quel fournisseur, au format Anthropic ou compatible OpenAI, avec 8 préréglages et une adresse libre ;
  - détection des modèles locaux Ollama et LM Studio.
- **Ce qui a été vérifié** : tests réels des deux CLI sur ce Mac (réponse « OK »). Parcours complet d’une clé dans l’interface, contre un faux service local et une clé fictive : enregistrement dans le Trousseau, modèles, test, suppression et effacement du Trousseau.
- **Ce qui ne l’a pas été** :
  - aucune vraie clé API ;
  - aucun modèle local (ni Ollama ni LM Studio n’est installé) ;
  - aucun parcours dans le `.app`, où la lecture du Trousseau par l’application non signée peut demander le mot de passe de session.
- Les adresses préréglées ont été vérifiées : elles existent et refusent une clé fictive.
- Une clé enregistrée ne suit pas un changement d’adresse : il faut la saisir de nouveau.
- Le nom du modèle peut être saisi à la main, pour les services qui ne publient pas de liste.
- `auth status` de Claude Code a donné un résultat faux transitoire. C’est pourquoi la carte se fie au dernier test réel.
- Aucune fonction n’utilise encore ces connexions : il n’y a ni aide aux exercices, ni chat, ni Studio génératif.

## Reprise du 16/12/2026

- Revue du profil appliquée :
  - tout ce qu’un agent écrit attend la confirmation de l’élève ;
  - l’oubli vide aussitôt le journal WAL et bloque toutes les formulations passées ;
  - un test qui passait pour une mauvaise raison est corrigé ;
  - la sauvegarde complète inclut le profil, et c’est testé ;
  - le rendu du Markdown utilise un fichier temporaire unique.
- Le binaire du `.app` en mode moteur (`--engine`), celui indiqué dans `docs/mcp.md`, est vérifié.
- **OneDrive** avait rendu 12 127 fichiers de `node_modules`, ainsi que `dist/index.html`, disponibles « en ligne uniquement ». Vite bloquait alors indéfiniment. Ces dossiers ont été régénérés (`npm ci` et `npm run build`). Pour que cela ne se reproduise pas, il faut garder le dossier du projet « toujours disponible sur cet appareil » ou le placer hors de OneDrive. C’est une décision de l’utilisateur.
- La vraie bibliothèque de l’utilisateur est encore en v1 et n’a pas de `STUDENT_PROFILE.md`. Elle sera migrée au prochain lancement normal.
- Fenêtre native : le profil s’affiche, la présentation est enregistrée et le questionnaire fonctionne. Les dialogues d’export et d’import restent à essayer.

## Profil étudiant, directive V7.2 (15/12/2026)

- La directive est ajoutée telle quelle en annexe de SPECIFICATIONS.md. Les directives V7 et V7.1 qu’elle cite n’ont pas été transmises : il faut les demander à l’utilisateur.
- **Moteur Rust** (`src-tauri/src/profile.rs`, schéma v2 avec migration automatique depuis v1).
  - Trois catégories : déclarée, vérifiée, observée. L’élève prime.
  - Observations proposées, verrous, historique avec acteur, restauration.
  - Oubli définitif avec effacement physique (`secure_delete`) et blocage de la réintroduction.
  - Sections transmises aux agents, apprentissage automatique désactivable.
  - Consolidation déterministe, export et import JSON, réinitialisation.
  - `STUDENT_PROFILE.md` est rendu depuis la base, qui reste la seule source de vérité. Voir [docs/profile.md](docs/profile.md).
- **Mode moteur** : `studydesk --engine --library … --author claude|codex`. **Bibliothèque de test** : variable `STUDYDESK_LIBRARY`.
- **Serveur MCP** : 18 outils `student_profile_*`, avec un accès au profil distinct de l’accès aux documents, en lecture ou en écriture. Le serveur passe par le moteur Rust.
- **Interface « Mon profil étudiant »**, accessible depuis la barre latérale, l’accueil (invitation tant que le profil est vide) et les paramètres :
  - présentation libre et questionnaire facultatif ;
  - catégories, « Ce que l’IA a appris sur moi », édition ;
  - historique, origine, verrou, archivage, oubli ;
  - recherche, document de mémoire, confidentialité, export et import.
- **Non fait, faute de connecteur IA** :
  - structuration automatique de la présentation ;
  - bouton « Modifier avec l’IA » (volontairement absent) ;
  - enrichissement à partir des exercices et des évaluations ;
  - vérification qu’un agent adapte son aide.
  
  Matrice : [docs/acceptance.md](docs/acceptance.md), scénarios 81 à 98.

## Session Claude Code du 15/12/2026 (Mac Apple Silicon)

- Première compilation macOS : `cargo check` de la partie bureau, `tauri dev`, puis `npm run mac`, qui produit `StudyDesk AI.app` (16,5 Mo, arm64, non signé).
- Le `.app` a été ouvert et piloté. Parcours effectué :
  - cahier, chapitre, leçon avec équation ;
  - import PDF par le dialogue natif, puis exercice lié à une sélection de page ;
  - recherche sans accents ;
  - corbeille et restauration ;
  - points et courbe dans le laboratoire ;
  - carte de révision ;
  - sauvegarde, puis restauration dans une nouvelle bibliothèque ;
  - redémarrages.
- Défauts corrigés, avec tests de régression dans `test/desktop.test.cjs` :
  1. **Perte de données avec ⌘Q.** L’élément « Quitter » prédéfini de Tauri et tao termine le processus sans événement, donc le brouillon tapé dans les 650 dernières millisecondes était perdu. « Quitter » est désormais un élément de menu propre qui ferme la fenêtre, ce qui déclenche la sauvegarde existante. Toute autre demande de sortie (`ExitRequested`) suit le même chemin. Voir `src-tauri/src/main.rs`.
  2. **Menu macOS en anglais.** Il est remplacé par un menu français (StudyDesk AI, Édition, Présentation, Fenêtre). Le menu Édition rend aussi copier, coller et annuler disponibles dans la WebView.
  3. **Dialogues de fichiers en anglais.** `src-tauri/Info.plist` déclare `CFBundleDevelopmentRegion` à `fr`.
  4. **Sélection PDF qui sautait en haut de page.** Elle capturait l’en-tête au lieu de l’énoncé. Il manquait l’élément `endOfContent`, la classe `selecting` et l’ordre d’empilement des calques de PDF.js. Voir `src/Resource.tsx` et `src/resource.css`. Après correctif, une sélection sur une ligne donne exactement l’énoncé. Glisser sur plusieurs lignes et sélectionner jusqu’au bord des lignes restent à revérifier. Si ces cas échouent, reprendre le repositionnement de `endOfContent` sur `selectionchange` que fait `TextLayerBuilder`.
  5. **Bibliothèque bloquée pendant les conversions.** L’import gardait le verrou pendant la conversion LibreOffice, jusqu’à 60 s par fichier, ce qui bloquait la sauvegarde automatique. La conversion se fait désormais hors verrou. L’enregistrement est refusé si une restauration a changé de bibliothèque entre-temps. Cette partie n’a pas été essayée avec LibreOffice, qui est absent.
- Vérifié sans changement : persistance après redémarrage, worker PDF.js et protocole `asset:` dans le `.app`, dialogues natifs appelés depuis un fil secondaire, confirmation avant mise à la corbeille, intégrité de la sauvegarde.

## Limites connues lors de la session Mac du 15/12/2026

- « Quitter » depuis le Dock (événement Apple `quit`) et la fermeture de session ne passent probablement pas par la sauvegarde finale. C’est une déduction : tao n’implémente pas `applicationShouldTerminate`. L’essai avec `osascript` n’a pas été concluant, car la saisie de test n’a peut-être pas atteint le champ. À refaire à la main. Le risque porte sur les 650 dernières millisecondes de saisie.
- La bibliothèque utilisée pour les essais est la vraie bibliothèque de l’application, `~/Library/Application Support/fr.studydesk.app`. Elle contient des données fictives : un cahier « Mathématiques » et des exercices « 24 bis » et « 24 ter ». Elle sera ouverte au premier vrai lancement. Toute suppression dépend d’une décision de l’élève et reste en attente.
- LibreOffice n’est pas installé sur ce Mac. Le test de conversion et les exports DOCX, ODT et PDF n’ont pas été exécutés.
- L’essai hors connexion avec le réseau coupé reste à faire. Aucune mesure de performance n’a été prise.
- Aucun connecteur Claude Code ou Codex n’est opérationnel : il n’existe que des diagnostics. Aucune génération par IA n’existe.

## Défauts relevés lors de la session Mac du 15/12/2026

- **Accessibilité.** Les pastilles de couleur du dialogue « Nouveau cahier » n’ont pas de nom accessible. Les pictogrammes sont annoncés avec leur nom anglais (« Notebook », « Atom »).
- **Recherche.** La correction orthographique de macOS s’affiche sur le champ de recherche. Il faudrait `spellcheck="false"` et `autocorrect="off"`.
- **Équation.** La case « Sur une ligne séparée » n’a pas produit d’affichage centré lors de l’essai. Il faut vérifier si mon clic a manqué la case.
- **Performances.** Vite signale des modules JS de plus de 500 ko (Editor, MathLab, pdf).

## Rappel de l’état antérieur (session Codex, Linux)

- **Moteur Rust.** SQLite, FTS5, versions, corbeille, pièces jointes, sauvegarde et restauration. Voir docs/storage.md.
- **Interface React/TypeScript.** Accueil, cahiers, chapitres, notes, leçons, exercices, échéances, thèmes, recherche, liens et paramètres.
- **Éditeur et PDF.** Tiptap pour le texte riche, les tableaux, les formules et l’historique. PDF.js pour la navigation, la recherche et les annotations.
- **Conversions et laboratoire.** Les conversions passent par LibreOffice installé séparément. Le laboratoire propose tracés, calculs et constructions. Le Studio propose cartes, QCM manuels et planification.
- **Agents.** Diagnostics de Claude Code et de Codex, et serveur MCP Node 24 en lecture seule (docs/mcp.md).

## Prochaines étapes identifiées avant la reprise Linux (ROADMAP.md)

1. Corriger les défauts relevés ci-dessus. Faire l’essai hors connexion, l’essai d’export et une restauration à partir d’une sauvegarde altérée dans le `.app`.
2. Rédiger les documents manquants du §37 : ARCHITECTURE.md, DECISIONS.md, licences, guide utilisateur.
3. Imports en lot, OCR, index des pages et des exercices des manuels.
4. Connecteurs CLI officiels avec permissions minimales, tâches persistantes et transmissions.

## Pronote et messages d’erreur

Comparaison du protocole avec pronotepy 2.15.7 (MIT). Refus des réponses incomplètes et remplacement des messages externes par des textes fixes.

**Linux** — `npm run build` et `npm test` réussis, y compris le test de non-divulgation. `pronote_demo` lancé, échec dès l’ouverture de la page, proxy HTTP 403. Connexion réelle non vérifiée.

**Sur Mac** — Relancer `cargo test --manifest-path src-tauri/Cargo.toml --no-default-features -- --ignored pronote_demo` avec accès réseau. Vérifier ensuite QR et Trousseau dans le .app sur bibliothèque temporaire.

## École Directe en lecture seule

Une session expirée interrompt aussi la lecture du détail des devoirs. Une réponse de sécurité refusée ou un jeton absent bloque la suite.

**Linux** — `npm run build` et `npm test` réussis (20 Node, 38 Rust). Serveur local uniquement, TOTP, famille avec et sans enfant, expiration 520/521/525, refus sans relance. Aucune connexion réelle.

**Sur Mac** — Seul l’élève peut essayer son compte, vérifier le Trousseau et contrôler le premier enfant affiché pour un compte famille.

## Formules des exports Word, ODT et PDF

Conversion du MathML en texte structuré avec indices et exposants. La formule interne reste intacte. Rendu statique simplifié pour les matrices et les accents.

**Linux** — `npm run build` et `npm test` réussis (21 Node, 38 Rust). Test des 100 entrées de palette. Test ignoré `libreoffice_round_trip` réussi séparément avec LibreOffice 25.2.3.2 et pdftotext sur les trois formats.

**Sur Mac** — Avec le moteur ARM64 intégré, exporter une leçon avec fractions et matrices depuis le .app et contrôler la mise en page dans Writer et Aperçu.

## Aide guidée sur un exercice

Démarche obligatoire, aperçu, accord pour un destinataire et trois indices progressifs. Routage privé imposé par Rust. Le mode privé est actif par défaut. Les CLI reçoivent la demande sur leur entrée standard.

**Linux** — `npm run build` et `npm test` réussis (21 Node, 39 Rust). Faux fournisseur HTTP, refus sans accord, agent tiers, document modifié, réponse invalide, exclusion du brouillon et des CLI pour les documents privés.

**Sur Mac** — Essayer le .app avec une bibliothèque temporaire, un modèle réellement hors ligne, puis si souhaité un exercice fictif non privé avec CLI ou API. Vérifier le Trousseau, la progression et l’absence de solution. Aucun modèle réel testé.

## Profil étudiant et assistance personnalisée

« Modifier avec l’IA » permet de préparer une déclaration ou une reformulation. Les exercices et évaluations peuvent proposer une observation avec extrait exact. L’élève confirme chaque modification. Conseils et indices peuvent utiliser le contexte partagé.

**Linux** — `npm run build`, `npm test` (21 Node, 40 Rust) et `node --test test/tutor.browser.cjs` réussis. Chromium et vrai moteur Rust sur bibliothèque temporaire avec fournisseur HTTP de test. Scénarios 85, 86, 87 et 97 exercés, refus et apprentissage désactivé inclus.

**Sur Mac** — Vérifier sur une bibliothèque de test le .app, la présentation des propositions, le Trousseau et la pertinence des conseils et indices avec un modèle réel. Le test Chromium accepte `CHROMIUM` pour le chemin de l’exécutable.

## Accessibilité des cahiers et recherche au clavier

Les couleurs et pictogrammes portent des noms français et annoncent la sélection. La recherche désactive correction et capitalisation. Un banc Chromium commun charge le build de production et le moteur temporaire.

**Linux** — `npm run build`, `npm test` (21 Node, 40 Rust) et `node --test test/*.browser.cjs` réussis. À 860 × 590, création, choix persistants, Ctrl+K, recherche sans accent, Ctrl+N, sauvegarde immédiate à la navigation et thème sombre après rechargement. Requêtes web externes bloquées dans Chromium.

**Sur Mac** — Vérifier VoiceOver, ⌘K, ⌘N, fermeture via le Dock, fonctionnement Wi-Fi coupé et performances sur le M4.

## Import par lot et bilan des échecs

Un fichier illisible ne bloque plus les suivants. Le bilan distingue les échecs et les avertissements. Le moteur renvoie le premier identifiant sans accumuler tous les aperçus et interrompt le lot si la bibliothèque change.

**Linux** — `npm run build`, `npm test` (21 Node, 42 Rust), `cargo check --manifest-path src-tauri/Cargo.toml --locked` avec WebKitGTK et trois passages de `node --test test/*.browser.cjs` réussis. Lot de 300 TXT, un SVG et un PDF absent, plus une restauration entre fichiers. Dialogue natif non testé.

**Sur Mac** — Sélectionner plusieurs fichiers sur une bibliothèque temporaire, vérifier le bilan et le premier document ouvert, mesurer durée et mémoire avec de gros PDF et des documents Office.

## Guide de prise en main et documentation de reprise

Architecture, décisions, guide utilisateur et licences directes documentés. Carte du code et état des vérifications mis à jour. Inventaire transitif et notices de distribution à compléter avant diffusion.

**Linux** — Liens locaux vérifiés. `npm run build`, `npm test` (21 Node, 42 Rust), les deux parcours Chromium et `libreoffice_round_trip` réussis. La démonstration Pronote reste bloquée par le proxy.

**Sur Mac** — Reprendre le guide dans une bibliothèque temporaire, vérifier installation, Trousseau, rendu et parcours réels. Décisions ouvertes dans `DECISIONS.md`.

## Moteur Writer intégré

StudyDesk charge LibreOfficeKit dans un processus Rust dédié. Le script Apple Silicon prépare une copie privée complète et contrôle les conversions après démontage de l’image, puis avant création du .pkg. Ce choix augmente la taille du paquet. Aucune installation séparée chez l’élève.

**Linux** — `npm run build`, `npm test` (21 Node, 44 Rust), deux parcours Chromium, `cargo check` Tauri et `bash -n` réussis. LibreOfficeKit 25.2.3.2 a réussi `libreoffice_round_trip` et `--check-writer`, y compris un contrôle dans un dossier déplacé sans variable de développement.

**Sur Mac** — Le proxy Linux refuse le DMG (403). Vérifier `npm run installer`, les signatures, l’installation et la mise à jour sans affecter une autre copie de LibreOffice. Tester hors ligne sur une bibliothèque temporaire. Pas de notarisation. Vérifier les licences avant redistribution.

## Modifier une copie dans StudyDesk

Les ressources DOCX, ODT et RTF s’ouvrent en cours privé après vérification de leur empreinte et conversion par Writer. Le texte, les exposants et les tableaux simples sont modifiables. L’original reste accessible. Les images, révisions et styles avancés ne sont pas conservés fidèlement dans la copie.

**Linux** — `npm run build`, `npm test` (21 Node, 45 Rust), `cargo check` Tauri et trois parcours Chromium réussis, dont la correction d’un RTF avec exposant et le retour à l’original. `--check-writer` et les deux tests LibreOfficeKit passent. Les copies des trois formats sont modifiées puis réexportées en ODT et relues. Originaux identiques octet par octet.

**Sur Mac** — Importer dans une bibliothèque temporaire, modifier une copie, rouvrir l’original et contrôler les tableaux et les formules après export dans un nouveau fichier.

## Mise en page et aperçu paginé Writer

Réglages A4 enregistrés avec le document, orientation, marges, une à trois colonnes, en-tête, pied de page et numérotation. Writer génère le PDF local de l’aperçu avec la même mise en page que l’export. L’éditeur garde un flux continu. Les fichiers Word peuvent être repaginés par le logiciel de lecture.

**Linux** — `npm run build`, `npm test` (21 Node, 46 Rust), quatre parcours Chromium et trois tests LibreOfficeKit réussis. Vérification visuelle de l’aperçu à 860 × 590. Poppler retrouve le format A4 paysage, deux colonnes et les champs actualisés sur chaque page après conversion des trois formats.

**Sur Mac** — Dans une bibliothèque temporaire, tester zoom, fermeture par Échap, pagination et impression via Aperçu. Comparer les polices et les sauts de page sur Mac. Le contrôle automatique du paquet reste à exécuter.

## Styles du texte dans les exports Writer

Le moteur reprend les polices proposées, les tailles, les couleurs, l’alignement, le surlignage, l’interligne et les bordures de tableaux dans l’aperçu et les trois formats d’export. Rust reconstruit les déclarations autorisées. Les styles des fichiers importés restent filtrés dans les copies.

**Linux** — `npm run build`, `npm test` (21 Node, 47 Rust), `cargo check` Tauri, quatre parcours Chromium et quatre tests LibreOfficeKit réussis. Poppler retrouve le texte centré, sa taille de 24 points et sa couleur en PDF et après réouverture des DOCX et ODT. Le navigateur vérifie la transmission du surlignage et de l’interligne.

**Sur Mac** — Comparer les polices disponibles, les tableaux, le surlignage et l’interligne dans le .app puis dans les documents exportés. Une police absente peut être remplacée.

## Séparer Writer de WebKit

La réouverture des documents échouait avec les bibliothèques graphiques chargées dans le processus de conversion. Un petit exécutable Rust distinct charge LibreOfficeKit. Le script macOS l’ajoute et le signe dans le paquet.

**Linux** — Compilation Tauri complète, `--check-writer` avec puis sans chemin de développement dans un dossier déplacé, `npm run build`, `npm test` (21 Node, 47 Rust), quatre tests LibreOfficeKit et quatre parcours Chromium réussis.

**Sur Mac** — Contrôler les deux exécutables et le paquet imbriqué avec `npm run installer`, puis essayer les conversions hors ligne sans LibreOffice dans /Applications.

## PaddleOCR-VL local pour les documents papier

Pour les JPEG, PNG et pages PDF autorisées, l’élève vérifie et oriente l’image, consent à une seule analyse locale, puis relit la transcription avant de créer une note privée liée à la source. Rust lance le module officiel PaddleOCRVL avec les modèles locaux. La préparation facultative utilise Python 3.10 à 3.12 et `npm run ocr:prepare`. Le .pkg ne contient pas les poids. Aucun envoi vers un service distant en cas d’échec.

**Linux** — `npm run build`, `npm test` (21 Node, 49 Rust), compilation Tauri et six parcours Chromium réussis. Parcours photo avec fournisseur de test et erreur réelle sur PDF sans modèles. PaddlePaddle 3.3.1, PaddleOCR et PaddleX 3.8.0 installés dans un environnement isolé, `pip check` et chargement de l’API réussis. Le proxy refuse les poids (HTTP 403). La préparation et l’essai réel sur page synthétique ont échoué faute de modèles. Aucune reconnaissance réelle validée.

**Sur Mac** — Suivre `docs/ocr.md` pour préparer les poids, lancer le test synthétique puis vérifier hors ligne sur des pages fictives. Contrôler les accents, chiffres et formules, le lien vers la bonne page, le temps et la mémoire sur M4.

## Installation en un fichier

Compilation ponctuelle sur un Mac GitHub hébergé, déclenchée uniquement sur la branche dédiée. Le paquet doit être installé sur le Mac de test et réussir le contrôle Writer avant transfert. Les résultats Linux sont disponibles. La fabrication macOS reste à confirmer et la distribution ne dispose pas de signature Developer ID.

## Un seul téléchargement pour installer la préversion sur Mac

GitHub Actions a refusé la compilation macOS avant le démarrage du travail, en raison d’un blocage de facturation du compte (exécution 50040711918). Le ZIP permet la préparation sur un Mac Apple Silicon. Le lanceur vérifie les empreintes des sources et des outils, lance la création du paquet avec Writer et ouvre le programme d’installation Apple. Le paquet reste dans Téléchargements.

**Linux** — `npm run build` et `npm test` réussis, 21 tests Node et 49 Rust. Contrôle de syntaxe des scripts et des empreintes des distributions ARM64 de Node et rustup.

**Sur Mac** — Tester le lanceur téléchargé, la préparation des outils, le paquet, Writer et la mise à jour. La compilation et le premier lancement natifs restent à vérifier. Le paquet de test est sans signature Developer ID ni notarisation. Les modèles OCR restent facultatifs.

## Image disque pour Mac Apple Silicon

Le lanceur .command est bloqué chez l’utilisateur. La préparation du DMG dépose dans le volume l’application complète avec Writer et le raccourci Applications. Elle vérifie une copie après éjection. Le mode de distribution utilise des références au Trousseau pour la signature Developer ID et la notarisation. Le mode GitHub produit une image de test si le Mac de compilation est disponible.

**Linux** — `npm run build` et `npm test` réussis (25 Node et 49 Rust). Quatre tests de préparation avec des outils de test couvrent le contenu du volume, l’absence du moteur, la configuration incomplète et les étapes de notarisation. Le script refuse la fabrication native sous Linux.

**Sur Mac** — Vérifier la compilation réelle, le chargement de Writer après copie, la signature et la notarisation Apple, Gatekeeper après téléchargement, le Trousseau et la mise à jour. Aucun DMG validé lors des essais Linux.

## DMG dans GitHub Releases

La branche `sujet/publication-dmg` prépare la préversion `v0.1.0-mac-preview.2` avec le DMG directement téléchargeable après compilation et vérification de son empreinte. Les tests Linux passent. La [deuxième tentative sur Mac](https://github.com/xkz3456vx-eng/StudyDesk/actions/runs/50045787155/attempts/2) a été bloquée par la facturation GitHub avant le démarrage. Aucun DMG disponible à ce stade. Publication et installation à confirmer selon [la procédure de distribution](docs/distribution-mac.md).

## Installation en un fichier PKG

La branche `sujet/publication-pkg` cible le paquet Apple avec Writer intégré et une préversion GitHub après installation de contrôle. Build et tests Linux réussis. L’état réel de la fabrication et de la publication est à consulter dans [Actions](https://github.com/xkz3456vx-eng/StudyDesk/actions?query=branch%3Asujet%2Fpublication-pkg). La signature Developer ID et la notarisation restent à faire.

## Choix des modèles et relecture

Les réglages par tâche de Claude Code et Codex sont conservés dans le routage. La réponse distingue le modèle demandé du nom signalé par le fournisseur. La vérification est facultative et exige un nouvel aperçu et un nouvel accord. Linux et Chromium validés avec des fournisseurs de test. Les abonnements réels et l’application Mac restent à essayer. La préversion PKG 3 précède ces changements.

## Guide du dépôt

Le [README](README.md) distingue la préversion 3 des sources de la PR nº 20. Il relie l’installation, un premier exercice, les révisions, les documents, les connexions facultatives et les sauvegardes aux guides spécialisés. Le fichier public et son empreinte ont été contrôlés. Le parcours graphique après téléchargement reste à essayer sur Mac.

## Préversion 4 pour Mac (0.1.1)

Cette version intègre le choix du modèle et de l’effort par tâche ainsi que la relecture. Deux boutons en haut d’Agents IA donnent accès aux champs de Codex et Claude Code, même avant installation des outils. Le workflow teste le passage du paquet 0.1.0 au 0.1.1 et le moteur installé avant publication. Contrôles Linux réussis. Vérifier la connexion réelle et le premier lancement sur Mac.

## École Directe après validation

Une question déjà consommée restait affichée à la suite d’une erreur et permettait une nouvelle validation. Le formulaire se ferme désormais, le statut local est relu et l’erreur initiale est conservée. Les étapes de connexion finale et de chargement des données sont distinguées. Reproduction et contrôle sous Chromium avec un service de test. L’origine du premier échec sur le compte de l’élève reste inconnue.

Le 17 décembre 2026, GitHub a refusé le démarrage du Mac lors des deux premières tentatives de la [compilation commune](https://github.com/xkz3456vx-eng/StudyDesk/actions/runs/50101992530). La page Releases indique les paquets effectivement téléchargeables.
