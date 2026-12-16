# Documents et passerelle LibreOffice

## Utilisation

L’édition des cours utilise Tiptap dans la fenêtre de StudyDesk. Le format interne reste indépendant de LibreOffice. Les conversions utilisent LibreOfficeKit, chargé par le processus Rust dédié de StudyDesk. Aucune installation séparée de LibreOffice n’est demandée à l’élève.

## Préparation du paquet Apple Silicon

`npm start` en développement et `npm run mac` à la fabrication utilisent `scripts/mac-office.sh`. Le script met en cache l’image ARM64 officielle 26.8.3, vérifie son SHA-256 épinglé à partir du [cask Homebrew](https://github.com/Homebrew/homebrew-cask/blob/HEAD/Casks/l/libreoffice.rb), puis contrôle signature et architecture. On peut fournir le chemin absolu de la même image avec `STUDYDESK_OFFICE_DMG`. En développement seul, elle reste montée le temps de la session.

Le script de construction recopie le paquet officiel complet dans `StudyDesk AI.app/Contents/Helpers` pour conserver les filtres, ressources, bibliothèques et licences. Cela augmente la taille du paquet. Il signe l’enveloppe localement, démonte l’image et lance `studydesk --check-writer`. Ce test convertit un document généré dans les trois formats et rouvre les sorties Word et ODT en PDF. Il est répété sur la copie préparée pour le .pkg. Un échec arrête la fabrication. Aucun téléchargement à l’usage, aucune recherche dans le PATH ou dans /Applications. La mise à jour du moteur nécessitera une nouvelle version du paquet.

Le proxy Linux refuse le téléchargement du DMG (HTTP 403). La disponibilité des bibliothèques Apple, leur chargement, la signature imbriquée et le fonctionnement du paquet restent à tester sur Mac.

## Formats

- **Importer** copie l’original par blocs de 128 Kio et vérifie les doublons par extension et empreinte SHA-256. Le nom d’origine est conservé dans les métadonnées. Le PDF sert directement d’aperçu. Les JPEG et PNG restent des images.
- **Texte**. Les premiers 1 024 Kio des TXT, Markdown et CSV sont affichés comme texte UTF-8 échappé. Le fichier complet est conservé. Un CSV importé ne lance aucun calcul.
- **Ressources bureautiques**. Pour DOCX, ODT, RTF, PPTX et XLSX, StudyDesk demande un PDF à LibreOffice. Si la conversion échoue, l’original et un avertissement restent dans la bibliothèque. HEIC et SVG sont archivés sans rendu.
- **Exporter le document**. Choisir l’extension `.html` pour conserver le rendu mathématique MathML sans dépendance de conversion. Avec Writer, choisir `.pdf`, `.docx` ou `.odt`. Ces trois sorties transforment un fragment HTML restreint en document Writer. Writer reçoit les titres, listes et tableaux avec bordures. Les fusions simples sont limitées à 64 cellules. Les URL sont supprimées. Rust reconstruit uniquement les styles reconnus, dont les cinq polices proposées, les tailles en points, les couleurs RVB, le surlignage et les alignements. Le premier interligne explicite du paragraphe s’applique à tout le paragraphe. Une police absente est remplacée par Writer. StudyDesk convertit le MathML de KaTeX en texte structuré avec indices et exposants, sans l’annotation source. Les fractions sont parenthésées, les lignes de matrices séparées et les racines indiquées par √. Une formule illisible est signalée entre crochets. Ce rendu statique peut simplifier les accents et les espacements. Vérifier la mise en page avant impression.

**Modifier une copie** ouvre un DOCX, ODT ou RTF archivé, y compris un ancien import. StudyDesk vérifie l’empreinte du fichier, convertit avec Writer puis filtre le HTML. La copie devient un cours privé, enregistré et versionné dans le même dossier. « Consulter l’original » revient à la ressource. L’export de la copie crée un nouveau document. Choisir un nouveau nom dans le dialogue de sauvegarde.

Cette copie reprend le texte, les titres et les tableaux simples. Elle perd notamment les images, liens externes, mises en page complexes et objets incorporés. Un fichier sans texte exploitable peut être refusé. L’édition native de ce fichier avec suivi des révisions, la fidélité des styles avancés et l’analyse automatique du manuel restent à développer. Voir [l’OCR par page](ocr.md).

## Mise en page et aperçu

Dans l’éditeur, ouvrir « Mise en page ». Les réglages A4 sont conservés avec chaque version du document. Choisir portrait ou paysage, une à trois colonnes et des marges égales de 10 à 40 mm. L’en-tête et le pied de page acceptent chacun 120 caractères. Le numéro de page et le total sont des champs Writer. L’éditeur garde un flux continu.

« Aperçu PDF » affiche la sortie de Writer avec navigation et zoom, à partir de la dernière version enregistrée. Fermer puis rouvrir l’aperçu pour actualiser les pages. Le PDF temporaire est limité à 16 Mo pour l’affichage. Les fichiers d’export peuvent être plus grands. Word peut recalculer les sauts de page selon les polices disponibles.

Le moteur génère un document ODF plat temporaire depuis le HTML filtré. StudyDesk écrit les styles de page et les champs dans ce document avec quick-xml, puis Writer produit le PDF, DOCX ou ODT. L’export HTML et les aperçus des originaux importés gardent leur propre présentation. La fidélité des polices et des couleurs, les notes de bas de page, le suivi des révisions et l’impression native restent à compléter.

## Choix du moteur

L’étude du dépôt officiel établit trois niveaux d’intégration.

1. [LibreOfficeKit.hxx](https://github.com/LibreOffice/core/blob/master/include/LibreOfficeKit/LibreOfficeKit.hxx) expose `documentLoad` et `saveAs`. Le rendu en tuiles, `initializeForRendering`, `paintTile` et `postUnoCommand` dépendent du bloc conditionnel `LOK_USE_UNSTABLE_API`. Le [chargeur](https://github.com/LibreOffice/core/blob/master/include/LibreOfficeKit/LibreOfficeKitInit.h) prévoit des bibliothèques dynamiques Apple. Reste à vérifier leur présence et leur chargement dans une distribution ARM64 signée, puis les événements d’édition, la sélection, la saisie accentuée, le zoom Retina et VoiceOver.
2. [UNO XStorable](https://github.com/LibreOffice/core/blob/master/offapi/com/sun/star/frame/XStorable.idl) distingue `storeAsURL` du filtre d’exportation `storeToURL`. Ce modèle permettrait de manipuler des objets Writer. Il faudrait gérer un pont UNO privé, le cycle de vie du processus et les échanges entre modèles de document.
3. StudyDesk utilise le préfixe stable des tables C de [LibreOfficeKit](https://github.com/LibreOffice/core/blob/master/include/LibreOfficeKit/LibreOfficeKit.h). L’exécutable dédié `studydesk-writer` ouvre un seul document par appel. Il est livré à côté du binaire principal sans charger WebKit. Le script macOS le signe avant de signer le paquet. La fermeture du processus libère le moteur, même si un filtre s’interrompt. L’édition reste dans Tiptap.

## Limites de sécurité

Les chemins proviennent du sélecteur natif. Le processus reçoit des arguments sans interpréteur de commandes, un environnement minimal et un profil temporaire distinct. Les [options de sécurité](https://github.com/LibreOffice/core/blob/master/officecfg/registry/schema/org/openoffice/Office/Common.xcs) demandent de désactiver les macros, le contenu actif et les liens de provenance non fiable. Le délai d’attente du lanceur est de 60 secondes. Les sorties sont contrôlées par leur en-tête PDF, ZIP, HTML ou XML avant copie. Ces contrôles ne prouvent ni la fidélité du document ni son innocuité. LibreOffice conserve les permissions locales de l’utilisateur. Le confinement du processus, du réseau et des processus enfants doit encore être qualifié. Utiliser une version à jour et des sources fiables.

## Essais reproductibles

Dans le cloud Debian 13 amd64, depuis la racine du dépôt, après installation de Rust et avec `pdftotext`, `pdftohtml` et `pdfinfo` disponibles, lancer les commandes suivantes.

```sh
bash scripts/install-office.sh
export STUDYDESK_OFFICE_DIR=/workspace/.studydesk-tools/lo/usr/lib/libreoffice/program
cargo build --manifest-path src-tauri/Cargo.toml --locked --no-default-features
src-tauri/target/debug/studydesk --check-writer
cargo test --manifest-path src-tauri/Cargo.toml --locked --no-default-features -- --ignored libreoffice
npm run build
node --test test/writer.browser.cjs
```

La variable est réservée au développement hors paquet. Les essais sous Linux avec LibreOfficeKit 25.2.3.2 comparent les originaux octet par octet et retrouvent le texte accentué et les formules dans les PDF issus des trois formats. Ils ne couvrent pas les macros, les documents protégés, les gros manuels ni les performances du Mac.

## Licences

Le paquet macOS conserve les notices d’origine. Le paquet Debian de test décrit le cœur sous MPL 2.0 et recense des composants sous d’autres licences dans `usr/share/doc/libreoffice-common/copyright` sous le répertoire d’installation. Avant toute redistribution du moteur ou de bibliothèques modifiées, faire l’inventaire par composant, conserver les mentions et licences, préparer l’accès aux sources concernées et vérifier les [conditions de LibreOffice](https://www.libreoffice.org/licenses/).

## Importer plusieurs fichiers

La sélection multiple passe par le dialogue natif. StudyDesk copie et traite chaque fichier séparément. Si un original est illisible, l’import passe au suivant. Le bilan distingue les fichiers non importés et les originaux conservés avec un aperçu limité ou absent. Le premier document enregistré s’ouvre. Le moteur renvoie son identifiant et les compteurs sans regrouper les contenus de tous les aperçus.

Une restauration pendant un lot interrompt les enregistrements pour éviter de mélanger deux bibliothèques. Un échec d’écriture en base arrête aussi le lot. Les documents déjà enregistrés restent disponibles dans leur bibliothèque. Chaque conversion Office est séquentielle. L’import de dossiers et la reprise automatique ne sont pas disponibles.
