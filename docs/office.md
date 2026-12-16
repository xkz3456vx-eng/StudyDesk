# Documents et passerelle LibreOffice

## Utilisation

L’édition des cours utilise Tiptap dans la fenêtre de StudyDesk. Le format interne reste indépendant de LibreOffice. Les commandes de conversion de `src-tauri/src/office.rs` utilisent une installation locale facultative. Sur Mac, installer [LibreOffice pour Apple Silicon](https://www.libreoffice.org/download/download-libreoffice/) dans `/Applications/LibreOffice.app`. Sous Linux, fournir `soffice` dans le PATH avec Writer, Calc et Impress.

- **Importer** copie l’original par blocs de 128 Kio et vérifie les doublons par extension et empreinte SHA-256. Le nom d’origine est conservé dans les métadonnées. Le PDF sert directement d’aperçu. Les JPEG et PNG restent des images.
- **Texte**. Les premiers 1 024 Kio des TXT, Markdown et CSV sont affichés comme texte UTF-8 échappé. Le fichier complet est conservé. Un CSV importé ne lance aucun calcul.
- **Ressources bureautiques**. Pour DOCX, ODT, RTF, PPTX et XLSX, StudyDesk demande un PDF à LibreOffice. Si la conversion échoue, l’original et un avertissement restent dans la bibliothèque. HEIC et SVG sont archivés sans rendu.
- **Exporter le document**. Choisir l’extension `.html` pour conserver le rendu mathématique MathML sans dépendance de conversion. Avec Writer, choisir `.pdf`, `.docx` ou `.odt`. Ces trois sorties transforment un fragment HTML restreint en document Writer. Les titres, listes et tableaux sont transmis sans CSS ni URL. StudyDesk convertit le MathML de KaTeX en texte structuré avec indices et exposants, sans l’annotation source. Les fractions sont parenthésées, les lignes de matrices séparées et les racines indiquées par √. Une formule illisible est signalée entre crochets. Ce rendu statique peut simplifier les accents et les espacements. Vérifier la mise en page avant impression.

L’importation d’un fichier Word crée une ressource consultable. L’édition native de ce fichier avec suivi des révisions, la fidélité des styles avancés, l’OCR et l’analyse automatique du manuel restent à développer.

## Choix du moteur

L’étude du dépôt officiel établit trois niveaux d’intégration.

1. [LibreOfficeKit.hxx](https://github.com/LibreOffice/core/blob/master/include/LibreOfficeKit/LibreOfficeKit.hxx) expose `documentLoad` et `saveAs`. Le rendu en tuiles, `initializeForRendering`, `paintTile` et `postUnoCommand` dépendent du bloc conditionnel `LOK_USE_UNSTABLE_API`. Le [chargeur](https://github.com/LibreOffice/core/blob/master/include/LibreOfficeKit/LibreOfficeKitInit.h) prévoit des bibliothèques dynamiques Apple. Reste à vérifier leur présence et leur chargement dans une distribution ARM64 signée, puis les événements d’édition, la sélection, la saisie accentuée, le zoom Retina et VoiceOver.
2. [UNO XStorable](https://github.com/LibreOffice/core/blob/master/offapi/com/sun/star/frame/XStorable.idl) distingue `storeAsURL` du filtre d’exportation `storeToURL`. Ce modèle permettrait de manipuler des objets Writer. Il faudrait gérer un pont UNO privé, le cycle de vie du processus et les échanges entre modèles de document.
3. [Le moteur de conversion en ligne de commande](https://github.com/LibreOffice/core/blob/master/desktop/source/app/dispatchwatcher.cxx) utilise lui-même `XStorable::storeToURL`. Le prototype retient cette interface pour obtenir les filtres locaux sans inclure le moteur dans le paquet macOS. L’éditeur riche reste disponible hors connexion et sans installation de Writer.

## Limites de sécurité

Les chemins proviennent du sélecteur natif. Le processus reçoit des arguments sans interpréteur de commandes, un environnement minimal et un profil temporaire distinct. Les [options de sécurité](https://github.com/LibreOffice/core/blob/master/officecfg/registry/schema/org/openoffice/Office/Common.xcs) demandent de désactiver les macros, le contenu actif et les liens de provenance non fiable. Le délai d’attente du lanceur est de 60 secondes. Les sorties sont contrôlées par signature PDF ou ZIP avant copie. Ces contrôles ne prouvent ni la fidélité du document ni son innocuité. LibreOffice conserve les permissions locales de l’utilisateur. Le confinement du processus, du réseau et des processus enfants doit encore être qualifié. Utiliser une version à jour et des sources fiables.

## Essais reproductibles

Dans le cloud Debian 13 amd64, depuis la racine du dépôt, après installation de Rust et avec `pdftotext` disponible, lancer les commandes suivantes.

```sh
bash scripts/install-office.sh
export PATH="/workspace/.studydesk-tools/lo/bin:$PATH"
cargo test --manifest-path src-tauri/Cargo.toml --locked --no-default-features office:: -- --include-ignored
```

Le script installe les outils de test locaux via les paquets Debian dont l’index signé et les condensats sont vérifiés. Il inclut Xvfb pour les essais de l’application Linux. Sur Mac, ignorer les deux premières lignes et installer également Poppler pour le test de lecture des PDF.

La suite ciblée a réussi **4 tests sur 4** dans le cloud avec LibreOffice 25.2.3.2. Elle vérifie les doublons, la détection d’altération et l’échappement, le refus des extensions non prises en charge, le filtrage des ressources externes et la chaîne HTML → PDF, DOCX et ODT → réimportation → lecture du PDF. La dernière vérification compare les originaux octet par octet et recherche le titre accentué et le texte du paragraphe dans chaque PDF. Les quatre tests ont pris 10,76 s sur une exécution Linux, compilation exclue. Le dernier test est facultatif et ignoré par défaut.

Un essai séparé du même module a retrouvé le texte attendu dans quatre aperçus issus d’un RTF simple, d’une présentation python-pptx, d’une feuille openpyxl et d’un fichier python-docx. Les essais ne couvrent pas les macros, les documents protégés, les gros manuels ni les performances du Mac M4. La compilation de LibreOfficeKit sur Apple Silicon et l’édition interactive native restent à vérifier sur macOS avec Xcode.

## Licences

Le paquet macOS utilise LibreOffice installé séparément. Le paquet Debian de test décrit le cœur sous MPL 2.0 et recense des composants sous d’autres licences dans `usr/share/doc/libreoffice-common/copyright` sous le répertoire d’installation. Avant toute redistribution du moteur ou de bibliothèques modifiées, faire l’inventaire par composant, conserver les mentions et licences, préparer l’accès aux sources concernées et vérifier les [conditions de LibreOffice](https://www.libreoffice.org/licenses/).

## Importer plusieurs fichiers

La sélection multiple passe par le dialogue natif. StudyDesk copie et traite chaque fichier séparément. Si un original est illisible, l’import passe au suivant. Le bilan distingue les fichiers non importés et les originaux conservés avec un aperçu limité ou absent. Le premier document enregistré s’ouvre. Le moteur renvoie son identifiant et les compteurs sans regrouper les contenus de tous les aperçus.

Une restauration pendant un lot interrompt les enregistrements pour éviter de mélanger deux bibliothèques. Un échec d’écriture en base arrête aussi le lot. Les documents déjà enregistrés restent disponibles dans leur bibliothèque. Chaque conversion Office est séquentielle. L’import de dossiers et la reprise automatique ne sont pas disponibles.
