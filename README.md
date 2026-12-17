# StudyDesk AI

StudyDesk AI est un espace de travail scolaire en français pour **Mac Apple Silicon**. Vous pouvez y classer vos cours, lire un manuel PDF, résoudre des exercices, préparer une évaluation et réviser avec des cartes. Les documents restent sur votre Mac. La bibliothèque, l’éditeur, les mathématiques et les révisions fonctionnent hors ligne, sans compte IA.

**[Télécharger un paquet Mac publié dans GitHub Releases](https://github.com/xkz3456vx-eng/StudyDesk/releases)**

Le choix des modèles Codex et Claude Code et la correction du formulaire École Directe nécessitent la version **0.1.1**. Vérifiez la présence de `StudyDesk-AI-0.1.1.pkg` dans les fichiers de la préversion 4. Si seule la préversion 3 est disponible, ces changements attendent encore leur publication.

> [!WARNING]
> Cette préversion de test ne possède ni signature Developer ID ni notarisation Apple. macOS peut bloquer son ouverture. Gardez les protections du Mac actives. Commencez avec des documents d’essai et sauvegardez votre bibliothèque avant toute mise à jour.

[Installation](#installer-studydesk-avec-le-paquet-apple) · [Premier exercice](#du-manuel-à-la-révision) · [Fonctions](#repères-dans-la-barre-latérale) · [Documents](#documents-et-équations) · [OCR](#lire-une-feuille-papier) · [IA](#choisir-et-utiliser-une-ia) · [Vie scolaire](#vie-scolaire) · [Sauvegardes](#protéger-et-restaurer-ses-données) · [Dépannage](#dépannage) · [Développement](#développer-et-tester)

## Installer StudyDesk avec le paquet Apple

1. Dans ** → À propos de ce Mac**, vérifiez que le Mac possède une puce Apple et utilise **macOS 14 ou ultérieur**. Ce paquet cible uniquement les Mac ARM64.
2. Sur la page de la version souhaitée, choisissez le fichier `.pkg` sous **Assets**. Les archives « Source code » servent au développement.
3. Double-cliquez sur le paquet dans **Téléchargements**, puis suivez le programme d’installation Apple. Il place **StudyDesk AI** dans **Applications**.
4. Ouvrez l’application depuis **Applications**. Dans **Paramètres**, choisissez le thème système, clair ou sombre et la couleur d’accent.

Writer est inclus. L’installation de base ne demande ni LibreOffice séparé, ni Node.js, ni Rust. Les modèles d’IA, les outils Codex et Claude Code et le moteur de reconnaissance des pages papier sont facultatifs et se préparent séparément.

<details>
<summary>Vérifier le téléchargement et comprendre les contrôles effectués</summary>

Dans Terminal, adaptez le nom du fichier à la version téléchargée, puis exécutez cette commande facultative.

```sh
shasum -a 256 "$HOME/Downloads/StudyDesk-AI-0.1.1.pkg"
```

Comparez l’empreinte SHA-256 avec celle indiquée dans [les notes de la version téléchargée](https://github.com/xkz3456vx-eng/StudyDesk/releases). Si elle diffère, n’ouvrez pas le paquet. Cette comparaison vérifie que les octets correspondent au fichier publié. Elle ne certifie pas l’identité de l’éditeur.

Avant publication, le Mac GitHub installe la version 0.1.0 puis la 0.1.1. Il contrôle la version installée, les exécutables ARM64, la signature locale de l’application, les conversions Writer et les choix de modèles dans une bibliothèque temporaire. Le premier lancement graphique après téléchargement, Gatekeeper et le Trousseau restent à vérifier sur un Mac personnel.

</details>

## Quelle version utilisez-vous ?

| Fonction | Préversion 3 (0.1.0) | Préversion 4 (0.1.1) |
| --- | --- | --- |
| Cahiers, PDF, exercices, maths, cartes et Writer intégré | Inclus | Inclus |
| Aide guidée et propositions de profil | Avec une connexion IA configurée | Avec une connexion IA configurée |
| Codex et Claude Code | Modèle par défaut de chaque outil | Modèle et effort réglables par tâche |
| Relecture par un second agent | Le choix du vérificateur est mémorisé | Deuxième avis après accord séparé |
| PaddleOCR-VL | Interface incluse, moteur et poids à préparer | Même préparation |
| École Directe et Pronote | Connexions expérimentales | Essais réels encore nécessaires |

**Mise à jour depuis la préversion 3** — Sauvegardez votre bibliothèque, quittez StudyDesk AI avec ⌘Q, installez le paquet 0.1.1 puis relancez l’application depuis Applications. Ouvrez **Agents IA** et choisissez **Modèle de Codex** ou **Modèle de Claude Code** en haut de la page.

## Du manuel à la révision

Prenons un exercice de géométrie sur le théorème de Pythagore. Ce parcours fonctionne sans IA.

1. Dans **Accueil**, créez le cahier *Mathématiques*, choisissez une couleur et un pictogramme, puis ajoutez un chapitre *Triangles rectangles*.
2. Cliquez sur **Importer** et choisissez votre manuel PDF. Consultez le bilan d’import. Dans **Ressources**, ouvrez le manuel et retrouvez l’exercice.
3. Si le PDF autorise la copie, sélectionnez le passage utile pour créer un exercice. Sinon, créez un exercice manuellement et indiquez la page de référence. Pour une page sans texte sélectionnable, consultez la [procédure OCR](#lire-une-feuille-papier).
4. Notez votre démarche, par exemple « Je repère l’angle droit puis le côté opposé ». Insérez une équation avec la palette visuelle. Attendez la mention **Enregistré** avant de quitter.
5. Dans **Studio**, créez une carte avec la question « Comment reconnaître l’hypoténuse ? » et la réponse « C’est le côté opposé à l’angle droit. » Associez la source pour pouvoir la retrouver.
6. Lors de la révision, essayez de répondre de mémoire. Cliquez sur **Voir la réponse**, puis évaluez votre rappel. Consultez **Planning** pour la prochaine échéance et **Progression** pour suivre les révisions.

**Raccourcis Mac** — **⌘K** ouvre la recherche et **⌘N** crée une note rapide. Le [guide de prise en main](docs/guide.md) détaille les premiers parcours.

## Repères dans la barre latérale

| Rubrique | À quoi sert-elle ? |
| --- | --- |
| **Accueil** | Reprendre un travail récent et repérer les échéances à venir. |
| **Mes cahiers** et **Notes rapides** | Organiser les matières, chapitres et leçons ou saisir une idée à la volée. |
| **Exercices** | Regrouper les énoncés, rédiger une démarche et suivre les exercices terminés. |
| **Ressources** | Retrouver les originaux importés, parcourir un PDF et ouvrir une copie de travail. |
| **Mathématiques** | Placer des points, construire une figure, tracer des fonctions et effectuer des calculs. |
| **Studio** | Créer des cartes, ajouter des réponses alternatives pour un QCM et réviser à intervalles espacés. Une alerte signale une source modifiée. |
| **Réseau** | Suivre les liens entre documents, chapitres, sources et leçons associées. |
| **Planning** et **Progression** | Consulter les exercices, évaluations et rappels, puis les révisions effectuées et les résultats des QCM. |
| **Mon profil étudiant** | Déclarer ses objectifs, gérer les observations et choisir les rubriques partageables. |
| **Agents IA** et **Vie scolaire** | Paramétrer les assistants ou consulter les services scolaires. Ces connexions sont indépendantes. |
| **Corbeille** et **Paramètres** | Retrouver un élément supprimé, régler l’apparence, sauvegarder et restaurer la bibliothèque. |

## Documents et équations

### Importer, modifier et exporter

Lors d’un import en lot, examinez le bilan fichier par fichier. Un document archivé peut ne pas avoir d’aperçu. Conservez vos originaux, notamment quand le document contient des images, des notes de bas de page ou un suivi des modifications.

| Besoin | Marche à suivre |
| --- | --- |
| Lire un PDF | Ouvrez la ressource, changez de page, zoomez ou recherchez du texte. Une photo de texte nécessite une transcription. |
| Modifier un DOCX, ODT ou RTF | Choisissez **Modifier une copie**. La copie devient un cours privé avec son propre historique. **Consulter l’original** rouvre la ressource. |
| Préparer une impression | Réglez **Mise en page**, enregistrez puis ouvrez **Aperçu PDF**. Fermez et rouvrez l’aperçu après une modification. |
| Partager le résultat | Exportez en PDF pour conserver les pages, en DOCX ou ODT pour poursuivre l’édition, ou en HTML pour une lecture continue. Choisissez un nouveau nom pour protéger l’original. |

L’éditeur de StudyDesk utilise Tiptap. Un processus dédié charge LibreOfficeKit pour les conversions Writer. Les images, les styles complexes, les polices absentes et les sauts de page peuvent modifier le résultat. L’aperçu PDF est limité à 16 Mo. Un export plus volumineux reste possible. Voir les [formats et limites de Writer](docs/office.md).

### Écrire une formule et construire une figure

La palette d’équations permet de remplir une fraction, une racine ou une puissance visuellement. La touche **/** crée une fraction. L’export HTML conserve les mathématiques en MathML. Les exports Word, ODT et PDF produisent du texte mathématique lisible, sans code LaTeX visible. Les équations exportées sont statiques. Relisez les matrices, fractions imbriquées et accents avant de rendre un devoir.

Dans **Mathématiques → Construction**, placez deux points, sélectionnez un segment ou un cercle puis cliquez sur **Tracer**. Déplacez un point pour voir la figure se mettre à jour. Pour étudier une courbe ou régler le cadrage, consultez le [laboratoire de mathématiques](docs/maths.md).

## Lire une feuille papier

La reconnaissance optique de caractères (OCR) transforme une image en texte à corriger. StudyDesk utilise **PaddleOCR-VL** sur le Mac. L’import seul ne déclenche aucune analyse.

**Préparation facultative.** Cette préversion nécessite une copie des sources, Node.js avec npm, Python 3.10 à 3.12 en ARM64, plusieurs Go libres et Internet pour télécharger les modèles. Depuis la racine du dépôt, avec le compte macOS qui utilisera StudyDesk, lancez une fois la commande suivante.

```sh
npm run ocr:prepare
```

1. Importez une photo JPEG ou PNG, ou un PDF scanné dont la copie est autorisée. Convertissez les photos HEIC en JPEG au préalable.
2. Choisissez **Reconnaître le texte** et vérifiez l’orientation de la page.
3. Cliquez sur **Autoriser l’analyse locale de cette page**. L’autorisation vaut pour une seule page.
4. Comparez le texte avec l’original, notamment les signes et les nombres. Corrigez-le puis choisissez **Créer une note privée**.

L’analyse se fait sur le processeur et peut prendre plusieurs minutes. Aucun service distant ne prend le relais en cas d’échec. La reconnaissance réelle avec les poids téléchargés reste à valider sur Apple Silicon, en particulier pour le manuscrit, les tableaux et les formules. Voir la [préparation et le test hors ligne](docs/ocr.md).

## Choisir et utiliser une IA

Vous pouvez ignorer cette étape et utiliser la bibliothèque normalement. Dans **Agents IA**, choisissez une connexion adaptée à votre usage.

| Connexion | Préparation | Où la demande est-elle traitée ? |
| --- | --- | --- |
| **Claude Code ou Codex** | Installez l’outil officiel sur le Mac. Cliquez sur **Se connecter**, suivez la procédure officielle puis revenez dans StudyDesk et cliquez sur **Tester**. | Service en ligne de l’outil, selon les droits de votre compte. |
| **API Anthropic ou compatible OpenAI** | Configurez le service et sa clé, puis utilisez **Charger les modèles** et choisissez un modèle. | Chez le fournisseur choisi. Une facturation API peut s’appliquer. |
| **Ollama ou LM Studio** | Téléchargez un modèle, démarrez le serveur local et sélectionnez-le dans StudyDesk. | Sur le Mac si le modèle fonctionne réellement hors ligne. Vérifiez-le en coupant le réseau. |

**Tester** envoie uniquement une courte demande de réponse « OK » sans document scolaire. Choisissez ensuite un **Agent principal**. Les agents de secours sont d’autres destinataires possibles. Chaque nouvel envoi exige votre accord.

### Demander un indice

Dans un exercice, ouvrez **Aide guidée avec l’IA** et décrivez votre tentative. Choisissez si vous souhaitez utiliser le profil partagé. Cliquez sur **Voir avant envoi**, lisez les données affichées et vérifiez le destinataire. Vous pouvez annuler. **J’autorise cet envoi** déclenche la demande. Les trois indices sont révélés progressivement avec **Indice suivant**. Ils ne sont pas conservés après fermeture.

> [!IMPORTANT]
> Les documents privés sont réservés aux modèles locaux. Une adresse locale peut désigner un serveur qui relaie les demandes sur Internet. Vérifiez le fonctionnement hors ligne avant d’utiliser un document sensible. Si aucun modèle admissible n’est disponible, l’envoi reste bloqué.

### Choisir le modèle et demander une relecture

**Dans la préversion 3**, Codex et Claude Code choisissent leur modèle par défaut. StudyDesk lance Codex sans sa configuration personnelle. La version installée de l’outil et le compte peuvent influer sur le modèle disponible.

**Dans la préversion 4**, la carte de chaque outil permet de saisir un identifiant de modèle et un niveau d’effort. Choisissez le réglage par défaut ou une tâche, par exemple Mathématiques, Rédaction ou Correction, puis enregistrez. Un champ vide reprend le réglage par défaut. Le modèle demandé et celui communiqué par le fournisseur sont distingués. Si le fournisseur ne donne aucun nom exploitable, StudyDesk affiche « non précisé ».

Pour faire relire une réponse de Codex par Claude Code, choisissez Claude Code comme **Agent de vérification**. L’ordre inverse est possible. Après le dernier indice, choisissez **Préparer une relecture**. Vérifiez la demande initiale et la réponse, puis autorisez séparément ce deuxième envoi. Un travail privé exige deux connexions locales distinctes.

Voir les [réglages des connexions](docs/connexions.md) et le [fonctionnement de l’aide guidée](docs/aide-guidee.md).

### Garder la main sur son profil

Dans **Mon profil étudiant → Confidentialité**, choisissez les rubriques que vous acceptez de partager. **Modifier avec l’IA** peut proposer une formulation ou un conseil lié à vos objectifs. Un exercice ou une évaluation peut aussi servir à proposer une observation sur votre méthode de travail.

Relisez l’extrait cité. Une hypothèse sur un seul exercice peut être fausse. **Refuser** écarte la proposition. **Confirmer dans mon profil** l’enregistre. Une relecture ne confirme rien à votre place. Le [guide du profil](docs/profile.md) décrit les sources, les corrections et l’oubli.

## Vie scolaire

**Vie scolaire** consulte l’emploi du temps, les devoirs et les notes en lecture seule. StudyDesk utilise directement les API non officielles d’École Directe et de Pronote. Il ne valide aucun devoir et n’envoie aucun message. Les données récupérées ne sont pas transmises aux agents IA ni ajoutées au profil.

- **École Directe** — Saisissez vos identifiants dans l’application. Répondez vous-même à la question de sécurité ou saisissez le code temporaire demandé. Après un refus, vérifiez vos accès sur le site officiel avant un nouvel essai. Pour un compte famille principal, seul le premier enfant est pris en charge.
- **Pronote** — Si vous passez par un ENT, utilisez le QR code de connexion à l’application mobile dans Pronote. Collez la capture dans StudyDesk et saisissez le code à quatre chiffres choisi. La connexion directe par identifiant et mot de passe existe aussi.

Depuis la préversion 4, une question validée se ferme après une erreur. Consultez le message avant de relancer une connexion. Si la connexion a réussi et que la synchronisation a échoué, vous pouvez utiliser **Synchroniser** sur le compte enregistré.

Ces intégrations sont expérimentales. Les parcours avec des comptes réels restent à vérifier. Les plateformes peuvent modifier leurs API. Ne communiquez jamais un QR code, un mot de passe ou un code de sécurité dans un rapport de problème. Voir les [méthodes de connexion et limites](docs/ecole.md).

## Protéger et restaurer ses données

La bibliothèque se trouve par défaut dans `~/Library/Application Support/fr.studydesk.app`. Les documents, l’historique et le profil utilisent une base SQLite locale. Les clés API et les secrets scolaires passent par le Trousseau macOS. Les outils Codex et Claude Code gèrent leur propre connexion officielle.

1. Avant une mise à jour, ouvrez **Paramètres → Bibliothèque locale → Sauvegarder**. Choisissez un emplacement privé et attendez la confirmation.
2. Conservez la sauvegarde complète, avec les documents, leurs versions et les fichiers originaux. Les secrets du Trousseau et les modèles OCR ne sont pas inclus.
3. Pour récupérer un travail, vérifiez d’abord la **Corbeille** et l’historique. Pour restaurer toute la bibliothèque, choisissez **Restaurer une sauvegarde** et sélectionnez une sauvegarde StudyDesk de confiance. La bibliothèque précédente reste sur le disque.

**La base et les sauvegardes ne sont pas chiffrées par StudyDesk.** Utilisez un compte macOS personnel et protégez le disque avec FileVault. Oublier une information du profil ne la supprime pas des anciennes sauvegardes. Consultez les [précautions de sécurité](SECURITY.md) et le [format de stockage](docs/storage.md).

## Dépannage

| Problème | Que vérifier ? |
| --- | --- |
| macOS bloque le paquet | Vérifiez la provenance, la version et l’empreinte. Si macOS indique que le paquet est malveillant ou endommagé, arrêtez l’installation. Ne désactivez pas Gatekeeper. |
| Le modèle par tâche est introuvable | Vérifiez que la version installée est 0.1.1. Dans Agents IA, choisissez Modèle de Codex ou Modèle de Claude Code, puis Tâche. |
| Aucun destinataire compatible | Vérifiez le statut privé du document et la présence d’un modèle local dans le routage. Gardez le document privé. |
| Le test de connexion échoue | Vérifiez que l’outil est installé, que la connexion officielle est active et que le modèle choisi est accessible à votre compte. |
| L’OCR ne démarre pas | Vérifiez la préparation des modèles sous le même compte macOS et la version de Python. |
| La mise en page diffère dans Word | Comparez l’aperçu PDF et les polices disponibles. Exportez en PDF si la position des éléments est prioritaire. |

Pour [signaler un problème](https://github.com/xkz3456vx-eng/StudyDesk/issues), indiquez la version du paquet, la puce du Mac, la version de macOS et les étapes pour reproduire le problème avec un document fictif. Retirez les données scolaires, les noms et les identifiants des captures. Pour un problème de sécurité, consultez [SECURITY.md](SECURITY.md) avant toute publication.

## Développer et tester

### Retrouver le bon code

Les changements sont proposés par branches et pull requests. Pour essayer la version 0.1.1 avant publication, utilisez la branche de la PR nº 23.

```sh
git clone --branch sujet/ecole-validation https://github.com/xkz3456vx-eng/StudyDesk.git
cd StudyDesk
```

### Construire sur Mac Apple Silicon

Prévoyez macOS 14 ou ultérieur, les outils de développement Xcode, Node.js 24 avec npm et Rust stable avec Cargo. Travaillez dans un dossier local hors synchronisation OneDrive ou iCloud.

```sh
export CARGO_TARGET_DIR="$HOME/Library/Caches/studydesk-target"
npm ci
npm run build
npm test
```

| Commande depuis la racine | Résultat |
| --- | --- |
| `npm start` | Lance la fenêtre Tauri de développement. Fermez-la avant de fabriquer un paquet. |
| `npm run mac` | Construit l’application ARM64 avec Writer dans `$CARGO_TARGET_DIR/aarch64-apple-darwin/release/bundle/macos/`. |
| `npm run installer` | Construit l’application puis le paquet Apple dans `release/StudyDesk-AI-0.1.1.pkg`. |
| `npm run dmg` | Prépare une image disque distincte sur Mac. Le téléchargement proposé en haut de cette page est le PKG. |
| `npm run ocr:prepare` | Prépare le moteur OCR et ses modèles pour le compte local. |

Le script Mac télécharge et vérifie l’image officielle de LibreOffice lors de la première préparation. Le moteur intégré est contrôlé après démontage de l’image. Pour la distribution, consulter [la procédure macOS](docs/distribution-mac.md) et [les licences des composants](docs/licences.md).

### Tester sans toucher aux cours

Utilisez une bibliothèque temporaire et un compte macOS de test. La variable `STUDYDESK_LIBRARY` isole les documents de la fenêtre Tauri. Le Trousseau reste commun aux applications du même compte macOS.

```sh
STUDYDESK_LIBRARY="$(mktemp -d)" npm start
```

Sous Linux, les tests du moteur sans interface native et certains parcours Chromium fonctionnent avec Node.js 24, Rust stable et les dépendances décrites dans le [guide Linux](docs/linux.md). Pour le parcours de tutorat, installez Chromium et définissez `CHROMIUM` si son chemin diffère de `/usr/bin/chromium`.

```sh
npm ci
npm run build
npm test
cargo build --manifest-path src-tauri/Cargo.toml --no-default-features
node --test test/tutor.browser.cjs
```

`npm test` lance les tests Node et Rust sans l’interface Tauri. Certains essais nécessitant un réseau ou un moteur externe sont ignorés par défaut. Les tests avec des fournisseurs de test valident les règles d’envoi et l’interface. Les résultats des modèles réels, la WebView macOS, VoiceOver et le Trousseau demandent des essais séparés.

### Se repérer dans le dépôt

| Emplacement | Rôle |
| --- | --- |
| [src/](src/) | Interface React et TypeScript en français, éditeur, lecteurs, mathématiques et parcours de consentement. |
| [src-tauri/src/](src-tauri/src/) | Moteur Rust et Tauri 2, base SQLite, fichiers, conversions, connexions et contrôle des accès. |
| [desktop/](desktop/) | Adaptateur Node.js et serveur MCP local facultatif en lecture seule pour une sélection explicite de documents. Voir [le périmètre MCP](docs/mcp.md). |
| [scripts/](scripts/) | Préparation des dépendances, de Writer, de l’OCR et des installateurs. |
| [test/](test/) | Tests Node et parcours Chromium. Les tests Rust sont dans le moteur. |

Pour contribuer, commencez par [AGENTS.md](AGENTS.md), puis lisez [l’avancement](PROGRESS.md), [les scénarios d’acceptation](docs/acceptance.md), [les spécifications](SPECIFICATIONS.md) et [les règles des agents](docs/agents.md). Les spécifications décrivent la cible du projet. Les résultats vérifiés et les limites sont consignés dans [TESTING.md](TESTING.md).

Pour approfondir, consultez [l’architecture](ARCHITECTURE.md), [les décisions ouvertes](DECISIONS.md), [la feuille de route](ROADMAP.md) et [les consignes de reprise](PROMPT_CLAUDE.md).
