# Matrice des 44 scénarios d’acceptation (§38)

État initial au 15/12/2026, sur MacBook Apple Silicon (macOS 27.2.1, arm64), avec le `.app` de version 0.1.0 non signé.

Légende :
- **Vérifié** : exécuté dans le `.app`, résultat contrôlé, y compris en base.
- **Partiel** : une partie fonctionne et a été exécutée, le reste manque.
- **Non vérifié** : du code existe, mais aucun essai ne l’a exercé sur Mac.
- **Non implémenté** : rien de livré.

Un test unitaire seul ne vaut pas « Vérifié ». Les compléments Linux en fin de fichier distinguent les essais du moteur, de Chromium et de LibreOffice des essais natifs sur Mac.

| # | Scénario | État | Preuve ou constat | Prochaine action |
|---|---|---|---|---|
| 1 | Cahiers créés depuis une présentation | Non implémenté | Création manuelle uniquement, testée dans le `.app` | Connecteur CLI, puis outil MCP `library_create_subject` en écriture, avec accord |
| 2 | Import de centaines de documents | Partiel | 300 textes et un SVG sauvegardés, un fichier manquant signalé. Restauration pendant le lot testée sous Linux | Dialogue natif, dossiers, documents lourds et mesure sur M4 |
| 3 | Classement par matière | Non implémenté | Aucun classement automatique | Boîte de réception avec catégorie « À vérifier » |
| 4 | Chapitres et leçons identifiés | Non implémenté | — | Analyse des documents |
| 5 | Import d’un manuel complet | Partiel | PDF d’une page importé, original conservé tel quel (SHA-256), lu avec PDF.js dans le `.app` | Essai sur un manuel de plusieurs centaines de pages, avec mesure de la mémoire |
| 6 | Exercice retrouvé par numéro et page | Non vérifié | Une recherche plein texte existe dans le lecteur PDF, mais elle n’a pas été essayée. Il n’y a pas d’index des exercices ni des pages imprimées | Indexer les pages et les numéros d’exercices |
| 7 | Espace de travail lié à l’énoncé | Partiel | Exercice créé depuis une sélection PDF avec le lien « manuel · p. 1 ». Après correctif, l’énoncé capturé correspond à une sélection faite sur une ligne. Glisser sur plusieurs lignes et sélectionner jusqu’au bord des lignes ne sont pas revérifiés | Panneaux redimensionnables du §15 |
| 8 | Rédiger une leçon complète | Partiel | Leçon avec texte accentué et équation KaTeX, enregistrée (version 5) | Fonctions manquantes du §10.2 |
| 9 | Modifier un document importé | Partiel | Copie de DOCX, ODT et RTF sous Linux | Tester la fidélité de la copie dans le .app |
| 10 | Graphique manuel | Partiel | Points A(1 ; 2) et B(3 ; 4) placés au clic, mode Construction | Segments, vecteurs, annotations à vérifier |
| 11 | Graphique automatique | Vérifié | f(x) = x² − 3 tracée ; f(0) = −3, intégrale sur [0 ; 2] = −3,333, zéro 1,732 | Intersections, asymptotes, 3D |
| 12 | Modifier une figure géométrique | Non vérifié | Construction éditable selon docs/maths.md | Essai dans le `.app` |
| 13 | Équations complexes | Partiel | Éditeur visuel MathLive sans LaTeX visible, essayé dans le `.app` (16/12/2026) : `/` fraction, `*` ×, « pi » π, `^` exposant, palette de 100 symboles en 6 catégories, modification d’une formule existante, Entrée pour insérer. Choix de l’utilisateur : pas de saisie LaTeX, contrairement au §13.1 | Touche morte `^` sur un vrai clavier AZERTY non simulable par l’outil ; rendu statique Word/ODT/PDF testé sous Linux, à contrôler sur Mac |
| 14 | Schéma manuel | Non implémenté | Aucun éditeur vectoriel identifié | Éditeur de schémas du §14 |
| 15 | Schéma modifiable généré par l’IA | Non implémenté | — | Après les connecteurs |
| 16 | Notes hors connexion | Partiel | Aucune ressource distante (CSP `default-src 'none'`), mais pas d’essai réseau coupé | Essai avec le Wi-Fi coupé |
| 17 | Notes brutes transformées en leçon | Non implémenté | — | Connecteur IA avec accord explicite |
| 18 | Fusion de séances | Non implémenté | — | — |
| 19 | Connaissances d’une autre matière | Non implémenté | Pas de graphe de connaissances | Mémoire et graphe (§18) |
| 20 | Réponse avec citations | Non implémenté | — | — |
| 21 | Accompagner sans donner la solution | Non vérifié | Démarche, aperçu et trois indices avec fournisseur de test | Vérifier la graduation et l’absence de solution sur modèle réel |
| 22 | Vérifier mathématiquement une réponse | Partiel | Moteur local testé (tests `math`), non relié à une réponse d’agent | Outil MCP `math_verify` |
| 23 | Fiche de révision générée | Non implémenté | — | — |
| 24 | Quiz interactif généré | Non implémenté | Cartes et QCM manuels existants ; carte créée et planifiée dans le `.app` | Génération via un agent |
| 25 | Sujet complet généré | Non implémenté | — | — |
| 26 | Examen blanc | Non implémenté | — | — |
| 27 | Navigateur avec l’IA | Non implémenté | — | Navigateur isolé (§21) |
| 28 | Support sourcé | Non implémenté | — | — |
| 29 | Connecter réellement Claude Code | Partiel | Le 16/12/2026, test réel par `claude -p` restreint, avec la connexion officielle existante : réponse « OK » en 2,7 s depuis le moteur et en 2,9 s depuis l’interface (banc d’essai dans le navigateur). Pas encore essayé depuis le `.app` | Utiliser la connexion dans une vraie tâche avec accord ; essai dans le `.app` |
| 30 | Connecter réellement Codex | Partiel | Test réel par `codex exec` en lecture seule et éphémère : réponse « OK » en 6,6 s et 7,5 s depuis le moteur. Pas encore essayé depuis le `.app` | Même action |
| 31 | Changer d’agent pendant un exercice | Non implémenté | — | Transmissions persistantes (§26.2) |
| 32 | Revenir au premier agent sans perte | Non implémenté | — | — |
| 33 | Reprendre une tâche interrompue | Non implémenté | — | Tâches persistantes |
| 34 | Deux agents en parallèle | Non implémenté | — | — |
| 35 | Empêcher les conflits de modification | Partiel | Contrôle de version optimiste dans le moteur (test Rust `concurrent_edit_requires_current_version`) | Verrous de tâches entre agents |
| 36 | Alimenter le graphe de connaissances | Non implémenté | — | — |
| 37 | Profil pédagogique mis à jour | Partiel | Observations issues de travaux distincts après confirmation dans Chromium | Tester la consolidation dans le .app |
| 38 | Modifier ou supprimer les observations | Partiel | Édition et oubli du profil exercés, voir 89 et 90 | Vérifier le parcours natif |
| 39 | Exporter les documents | Partiel | Conversion Writer et lecture des PDF sous Linux, voir les essais complémentaires | Essai sur Mac avec le moteur ARM64 embarqué |
| 40 | Sauvegarder et restaurer la bibliothèque | Vérifié | Sauvegarde : 7 éléments, PDF original, manifeste SHA-256. Restauration dans une nouvelle bibliothèque (UUID), `integrity_check` ok, ancienne bibliothèque conservée. Après redémarrage, l’application rouvre la bibliothèque restaurée avec 9 éléments et le PDF | Restauration d’une sauvegarde altérée dans le `.app` |
| 41 | Redémarrer sans perte | Partiel | Saisie suivie de ⌘Q immédiat : la phrase est en base (défaut corrigé, voir TESTING.md). Données présentes après plusieurs redémarrages. « Quitter » du Dock : essai non concluant | Refaire l’essai du Dock et de la fermeture de session |
| 42 | Fonctionnement hors connexion | Non vérifié | Voir 16 | Essai réseau coupé |
| 43 | Performances Apple Silicon | Non mesuré | `.app` de 16,5 Mo, compilation release en 54 s ; aucune mesure d’exécution | Mesures de démarrage, de mémoire et d’un gros PDF |
| 44 | Isolation et permissions des agents | Partiel | MCP limité par UUID, consentement par envoi et contrôle du routage privé | Vérifier les permissions effectives des CLI sur Mac |

## Scénarios 45 à 80 (directives V7 et V7.1)

La directive V7.2 cite les versions V7 et V7.1, et sa numérotation reprend à 81. Les scénarios 45 à 80 viennent donc de ces deux directives, qui n’ont pas été transmises. Ils restent à reporter dans cette matrice dès réception.

## Profil étudiant (directive V7.2, scénarios 81 à 98)

Interface essayée le 15/12/2026 avec le build de production (`dist/`), dans le navigateur intégré, relié au vrai moteur Rust par un banc d’essai local, sur une bibliothèque de test. La capture de la fenêtre native a été refusée par macOS pendant la session. Le parcours dans le `.app` reste donc à refaire. Tests automatiques : `src-tauri/src/profile_tests.rs` (6 tests) et `test/profile.test.cjs` (2 tests, vrais serveurs MCP et vrai moteur). Détails dans [profile.md](profile.md).

Le 16/12/2026, le `.app` lancé par `open --env STUDYDESK_LIBRARY=…` sur une bibliothèque de test a affiché le profil ; la présentation libre, le questionnaire, l’enregistrement et le rendu de `STUDENT_PROFILE.md` y ont été vérifiés. Les autres actions n’y ont pas été refaites (pointeur repris par l’utilisateur) : selon la légende, elles restent « Partiel » tant que le parcours natif n’est pas complet.

| # | Scénario | État | Preuve ou constat | Prochaine action |
|---|---|---|---|---|
| 81 | Profil depuis une présentation libre | Partiel | Texte libre et questionnaire facultatif enregistrés comme informations déclarées et affichés dans l’interface. Aucune structuration par l’IA | Structuration par un agent connecté, avec accord |
| 82 | Modifier manuellement le profil | Partiel | Ajout, modification, archivage, verrou et réglages dans l’interface, contrôlés en base | Refaire dans le `.app` |
| 83 | Modifier le profil par conversation avec Claude | Partiel | Les outils MCP fonctionnent avec un client MCP réel identifié « claude » (test d’intégration). Aucune conversation avec Claude Code n’a été menée | Brancher Claude Code sur le serveur MCP et faire l’essai réel |
| 84 | Modifier le profil par conversation avec Codex | Partiel | Même situation, avec un client identifié « codex » | Même action avec Codex |
| 85 | Enrichir le profil à partir d’exercices | Partiel | Exercice et extrait exact, confirmation contrôlée en base (Chromium et moteur Rust) | Vérifier sur modèle réel dans le .app |
| 86 | Enrichir le profil à partir d’évaluations | Partiel | Évaluation écrite et preuve associée à sa version (Chromium et moteur Rust) | Vérifier sur modèle réel dans le .app |
| 87 | Objectifs personnels dans les recommandations | Partiel | Le fournisseur de test reçoit uniquement les objectifs actifs partagés (Chromium et moteur Rust) | Vérifier sur modèle réel dans le .app |
| 88 | Observations partagées entre les deux agents | Partiel | Une observation écrite par la session « claude » est lue immédiatement par la session « codex », et inversement (test MCP). Aucun vrai modèle n’a été utilisé | Essai avec les deux CLI |
| 89 | Corriger une observation erronée | Partiel | Une correction dans l’interface rend l’observation déclarée et active. Outil `student_profile_correct_observation` testé | — |
| 90 | Supprimer définitivement une observation | Partiel | Oubli dans l’interface : 0 ligne d’historique, texte absent du Markdown et des octets de la base, réintroduction par un agent refusée | Les anciennes sauvegardes gardent le texte (documenté) |
| 91 | Verrouiller une information | Partiel | Correction et oubli par un agent refusés sur une information verrouillée (tests Rust et MCP). Verrou posé et retiré dans l’interface | — |
| 92 | Consulter l’origine d’une observation | Partiel | Fenêtre « Origine » : catégorie, confiance, source, preuves, auteurs | — |
| 93 | Restaurer une ancienne version | Partiel | Restauration de la version 1 depuis l’historique dans l’interface | — |
| 94 | Exporter le profil | Partiel | Export JSON du moteur testé, avec informations, historique, réglages et empreintes. Le dialogue natif « Exporter » n’a pas été essayé dans le `.app` | Essai dans le `.app` |
| 95 | Importer le profil sur une nouvelle instance | Partiel | Import dans une base neuve : verrou, historique, réglages et oublis conservés, second import sans effet (test Rust). Le dialogue natif n’a pas été essayé | Essai dans le `.app` |
| 96 | Persistance après redémarrage | Partiel | Après redémarrage du moteur, le profil et le fichier Markdown sont retrouvés à l’identique. La migration v1 vers v2 est testée | Refaire dans le `.app` |
| 97 | Un agent adapte son assistance au profil | Partiel | La réponse du fournisseur de test varie selon l’objectif transmis volontairement (Chromium et moteur Rust) | Vérifier sur modèle réel dans le .app |
| 98 | Désactiver l’apprentissage automatique | Partiel | Interrupteur dans l’onglet Confidentialité, réglage enregistré. Ajout d’observation par un agent refusé ensuite (test MCP) | — |

### Pronote et messages d’erreur

`npm run build` et `npm test` réussis, y compris le test de non-divulgation. `pronote_demo` lancé, échec dès l’ouverture de la page, proxy HTTP 403. Connexion réelle non vérifiée. Le parcours natif reste à vérifier sur Mac. Relancer `cargo test --manifest-path src-tauri/Cargo.toml --no-default-features -- --ignored pronote_demo` avec accès réseau. Vérifier ensuite QR et Trousseau dans le .app sur bibliothèque temporaire.

### École Directe en lecture seule

`npm run build` et `npm test` réussis (20 Node, 38 Rust). Serveur local uniquement, TOTP, famille avec et sans enfant, expiration 520/521/525, refus sans relance. Aucune connexion réelle. Le parcours natif reste à vérifier sur Mac. Seul l’élève peut essayer son compte, vérifier le Trousseau et contrôler le premier enfant affiché pour un compte famille.

### Formules des exports Word, ODT et PDF

`npm run build` et `npm test` réussis (21 Node, 38 Rust). Test des 100 entrées de palette. Test ignoré `libreoffice_round_trip` réussi séparément avec LibreOffice 25.2.3.2 et pdftotext sur les trois formats. Le parcours natif reste à vérifier sur Mac. Avec le moteur ARM64 intégré, exporter une leçon avec fractions et matrices depuis le .app et contrôler la mise en page dans Writer et Aperçu.

### Aide guidée sur un exercice

`npm run build` et `npm test` réussis (21 Node, 39 Rust). Faux fournisseur HTTP, refus sans accord, agent tiers, document modifié, réponse invalide, exclusion du brouillon et des CLI pour les documents privés. Le parcours natif reste à vérifier sur Mac. Essayer le .app avec une bibliothèque temporaire, un modèle réellement hors ligne, puis si souhaité un exercice fictif non privé avec CLI ou API. Vérifier le Trousseau, la progression et l’absence de solution. Aucun modèle réel testé.

### Profil étudiant et assistance personnalisée

`npm run build`, `npm test` (21 Node, 40 Rust) et `node --test test/tutor.browser.cjs` réussis. Chromium et vrai moteur Rust sur bibliothèque temporaire avec fournisseur HTTP de test. Scénarios 85, 86, 87 et 97 exercés, refus et apprentissage désactivé inclus. Le parcours natif reste à vérifier sur Mac. Vérifier sur une bibliothèque de test le .app, la présentation des propositions, le Trousseau et la pertinence des conseils et indices avec un modèle réel. Le test Chromium accepte `CHROMIUM` pour le chemin de l’exécutable.

### Accessibilité des cahiers et recherche au clavier

`npm run build`, `npm test` (21 Node, 40 Rust) et `node --test test/*.browser.cjs` réussis. À 860 × 590, création, choix persistants, Ctrl+K, recherche sans accent, Ctrl+N, sauvegarde immédiate à la navigation et thème sombre après rechargement. Requêtes web externes bloquées dans Chromium. Le parcours natif reste à vérifier sur Mac. Vérifier VoiceOver, ⌘K, ⌘N, fermeture via le Dock, fonctionnement Wi-Fi coupé et performances sur le M4.

### Import par lot et bilan des échecs

`npm run build`, `npm test` (21 Node, 42 Rust), `cargo check --manifest-path src-tauri/Cargo.toml --locked` avec WebKitGTK et trois passages de `node --test test/*.browser.cjs` réussis. Lot de 300 TXT, un SVG et un PDF absent, plus une restauration entre fichiers. Dialogue natif non testé. Le parcours natif reste à vérifier sur Mac. Sélectionner plusieurs fichiers sur une bibliothèque temporaire, vérifier le bilan et le premier document ouvert, mesurer durée et mémoire avec de gros PDF et des documents Office.

### Guide de prise en main et documentation de reprise

Liens locaux vérifiés. `npm run build`, `npm test` (21 Node, 42 Rust), les deux parcours Chromium et `libreoffice_round_trip` réussis. La démonstration Pronote reste bloquée par le proxy. Le parcours natif reste à vérifier sur Mac. Reprendre le guide dans une bibliothèque temporaire, vérifier installation, Trousseau, rendu et parcours réels. Décisions ouvertes dans `DECISIONS.md`.

### Moteur Writer intégré

`npm run build`, `npm test` (21 Node, 44 Rust), deux parcours Chromium, `cargo check` Tauri et `bash -n` réussis. LibreOfficeKit 25.2.3.2 a réussi `libreoffice_round_trip` et `--check-writer`, y compris un contrôle dans un dossier déplacé sans variable de développement. Le parcours natif reste à vérifier sur Mac. Le proxy Linux refuse le DMG (403). Vérifier `npm run installer`, les signatures, l’installation et la mise à jour sans affecter une autre copie de LibreOffice. Tester hors ligne sur une bibliothèque temporaire. Pas de notarisation. Vérifier les licences avant redistribution.

### Modifier une copie dans StudyDesk

`npm run build`, `npm test` (21 Node, 45 Rust), `cargo check` Tauri et trois parcours Chromium réussis, dont la correction d’un RTF avec exposant et le retour à l’original. `--check-writer` et les deux tests LibreOfficeKit passent. Les copies des trois formats sont modifiées puis réexportées en ODT et relues. Originaux identiques octet par octet. Le parcours natif reste à vérifier sur Mac. Importer dans une bibliothèque temporaire, modifier une copie, rouvrir l’original et contrôler les tableaux et les formules après export dans un nouveau fichier.

### Mise en page et aperçu paginé Writer

`npm run build`, `npm test` (21 Node, 46 Rust), quatre parcours Chromium et trois tests LibreOfficeKit réussis. Vérification visuelle de l’aperçu à 860 × 590. Poppler retrouve le format A4 paysage, deux colonnes et les champs actualisés sur chaque page après conversion des trois formats. Le parcours natif reste à vérifier sur Mac. Dans une bibliothèque temporaire, tester zoom, fermeture par Échap, pagination et impression via Aperçu. Comparer les polices et les sauts de page sur Mac. Le contrôle automatique du paquet reste à exécuter.

### Styles du texte dans les exports Writer

`npm run build`, `npm test` (21 Node, 47 Rust), `cargo check` Tauri, quatre parcours Chromium et quatre tests LibreOfficeKit réussis. Poppler retrouve le texte centré, sa taille de 24 points et sa couleur en PDF et après réouverture des DOCX et ODT. Le navigateur vérifie la transmission du surlignage et de l’interligne. Le parcours natif reste à vérifier sur Mac. Comparer les polices disponibles, les tableaux, le surlignage et l’interligne dans le .app puis dans les documents exportés. Une police absente peut être remplacée.

### Séparer Writer de WebKit

Compilation Tauri complète, `--check-writer` avec puis sans chemin de développement dans un dossier déplacé, `npm run build`, `npm test` (21 Node, 47 Rust), quatre tests LibreOfficeKit et quatre parcours Chromium réussis. Le parcours natif reste à vérifier sur Mac. Contrôler les deux exécutables et le paquet imbriqué avec `npm run installer`, puis essayer les conversions hors ligne sans LibreOffice dans /Applications.

### PaddleOCR-VL local pour les documents papier

`npm run build`, `npm test` (21 Node, 49 Rust), compilation Tauri et six parcours Chromium réussis. Parcours photo avec fournisseur de test et erreur réelle sur PDF sans modèles. PaddlePaddle 3.3.1, PaddleOCR et PaddleX 3.8.0 installés dans un environnement isolé, `pip check` et chargement de l’API réussis. Le proxy refuse les poids (HTTP 403). La préparation et l’essai réel sur page synthétique ont échoué faute de modèles. Aucune reconnaissance réelle validée. Le parcours natif reste à vérifier sur Mac. Suivre `docs/ocr.md` pour préparer les poids, lancer le test synthétique puis vérifier hors ligne sur des pages fictives. Contrôler les accents, chiffres et formules, le lien vers la bonne page, le temps et la mémoire sur M4.

### Installation en un fichier

Compilation et tests Linux réussis. L’installateur est destiné à Apple Silicon. Le contrôle automatique macOS doit encore confirmer que le paquet installe StudyDesk et son moteur Writer. Essayer aussi le premier lancement avec une bibliothèque temporaire et le comportement de Gatekeeper sur un fichier téléchargé.

### Un seul téléchargement pour installer la préversion sur Mac

GitHub Actions a refusé la compilation macOS avant le démarrage du travail, en raison d’un blocage de facturation du compte (exécution 50040711918). Le ZIP permet la préparation sur un Mac Apple Silicon. Le lanceur vérifie les empreintes des sources et des outils, lance la création du paquet avec Writer et ouvre le programme d’installation Apple. Le paquet reste dans Téléchargements.

**Linux** — `npm run build` et `npm test` réussis, 21 tests Node et 49 Rust. Contrôle de syntaxe des scripts et des empreintes des distributions ARM64 de Node et rustup.

**Sur Mac** — Tester le lanceur téléchargé, la préparation des outils, le paquet, Writer et la mise à jour. La compilation et le premier lancement natifs restent à vérifier. Le paquet de test est sans signature Developer ID ni notarisation. Les modèles OCR restent facultatifs.

### Image disque pour Mac Apple Silicon

Le lanceur .command est bloqué chez l’utilisateur. La préparation du DMG dépose dans le volume l’application complète avec Writer et le raccourci Applications. Elle vérifie une copie après éjection. Le mode de distribution utilise des références au Trousseau pour la signature Developer ID et la notarisation. Le mode GitHub produit une image de test si le Mac de compilation est disponible.

**Linux** — `npm run build` et `npm test` réussis (25 Node et 49 Rust). Quatre tests de préparation avec des outils de test couvrent le contenu du volume, l’absence du moteur, la configuration incomplète et les étapes de notarisation. Le script refuse la fabrication native sous Linux.

**Sur Mac** — Vérifier la compilation réelle, le chargement de Writer après copie, la signature et la notarisation Apple, Gatekeeper après téléchargement, le Trousseau et la mise à jour. Aucun DMG validé lors des essais Linux.

## Téléchargement du DMG depuis Releases

**Non vérifié sur Mac.** Les contrôles hors ligne de la publication passent sous Linux. Pour valider, télécharger le seul DMG joint à la préversion, vérifier son empreinte, glisser l’application dans Applications et lancer Writer après éjection. Consigner tout refus de Gatekeeper sans désactiver les protections. La signature Developer ID et la notarisation restent à valider séparément.

## Installation par paquet Apple

**Non vérifié sur le Mac de l’élève.** Les tests Linux couvrent la préparation de la publication. Le parcours attendu consiste à télécharger un seul PKG depuis Releases, suivre le programme d’installation Apple et ouvrir StudyDesk AI depuis Applications avec Writer opérationnel. Signaler tout refus de Gatekeeper en conservant les protections actives.

## Modèles par tâche et relecture des réponses

**Partiel sous Linux, non vérifié sur Mac.** Pour les parcours d’aide et de profil (85, 86, 87 et 97), le moteur et Chromium ont exercé les réglages, le second accord et l’affichage du résultat avec des fournisseurs de test. Vérifier sur Mac le choix effectif avec chaque abonnement. Un document privé doit rester local aux deux étapes. La relecture ne doit jamais valider une modification du profil.

## Lecture du guide avant installation

Le [README](../README.md) sépare les fonctions du paquet publié et celles des sources. Lien de téléchargement et empreinte vérifiés. À confirmer sur Mac avec un nouvel utilisateur, depuis l’ouverture du PKG jusqu’à la création et à la sauvegarde du premier exercice. Cette révision documentaire ne modifie aucun statut fonctionnel.

## Accès aux modèles depuis le paquet 0.1.1

**Vérifié sous Chromium avec le moteur Linux.** Dans Agents IA, chaque bouton « Modèle de… » place le curseur dans le champ correspondant. Le modèle enregistré pour les mathématiques laisse le choix général indépendant. Le contrôle automatisé du moteur installé utilise une bibliothèque temporaire. À essayer après téléchargement sur Mac avec les outils officiels et des données fictives.

## Question École Directe déjà utilisée

**Vérifié localement avec un service de test.** Une seule validation part même après deux soumissions rapprochées. La question consommée disparaît, le premier échec reste lisible et le statut du compte est actualisé localement. Un compte enregistré permet de relancer manuellement la synchronisation. La connexion réelle après validation reste à confirmer par l’élève sur Mac.
