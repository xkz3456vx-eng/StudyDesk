# Point de reprise 0.1.0

Le dépôt xkz3456vx-eng/StudyDesk était vide à l’arrivée. Le travail est local, sans commit ni push. La cible finale figure dans SPECIFICATIONS.md, et ce projet reste un chantier de développement. La matrice des 44 scénarios se trouve dans [docs/acceptance.md](docs/acceptance.md).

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

## Limites connues

- « Quitter » depuis le Dock (événement Apple `quit`) et la fermeture de session ne passent probablement pas par la sauvegarde finale. C’est une déduction : tao n’implémente pas `applicationShouldTerminate`. L’essai avec `osascript` n’a pas été concluant, car la saisie de test n’a peut-être pas atteint le champ. À refaire à la main. Le risque porte sur les 650 dernières millisecondes de saisie.
- La bibliothèque utilisée pour les essais est la vraie bibliothèque de l’application, `~/Library/Application Support/fr.studydesk.app`. Elle contient des données fictives : un cahier « Mathématiques » et des exercices « 24 bis » et « 24 ter ». Elle sera ouverte au premier vrai lancement. Il faut la supprimer avant un usage réel.
- LibreOffice n’est pas installé sur ce Mac. Le test de conversion et les exports DOCX, ODT et PDF n’ont pas été exécutés.
- L’essai hors connexion avec le réseau coupé reste à faire. Aucune mesure de performance n’a été prise.
- Aucun connecteur Claude Code ou Codex n’est opérationnel : il n’existe que des diagnostics. Aucune génération par IA n’existe.

## Défauts relevés, non corrigés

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

## Prochaines étapes (ROADMAP.md)

1. Corriger les défauts relevés ci-dessus. Faire l’essai hors connexion, l’essai d’export et une restauration à partir d’une sauvegarde altérée dans le `.app`.
2. Rédiger les documents manquants du §37 : ARCHITECTURE.md, DECISIONS.md, licences, guide utilisateur.
3. Imports en lot, OCR, index des pages et des exercices des manuels.
4. Connecteurs CLI officiels avec permissions minimales, tâches persistantes et transmissions.
