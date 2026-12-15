# Point de reprise 0.1.0

Dépôt xkz3456vx-eng/StudyDesk vide à l’arrivée. Travail local sans commit ni push. La cible finale figure dans SPECIFICATIONS.md. Cette version est un chantier de développement.

- Le moteur Rust contient SQLite, FTS5, versionnage, corbeille, recherche, gestion des pièces jointes, sauvegarde et restauration vers une autre bibliothèque. Voir docs/storage.md.
- L’interface React/TypeScript embarquée dans Tauri contient accueil, cahiers, chapitres, notes, leçons, exercices, échéances, thèmes, recherche, liens et paramètres. Les liens sont affichés en liste. La coque et ses styles viennent d’être assemblés. Il faut tester leur fonctionnement global.
- Tiptap fournit le texte riche, les tableaux, les formules, l’historique, les liens internes et l’export HTML. PDF.js fournit navigation, recherche textuelle, sélection et annotations. Les conversions reposent sur LibreOffice séparé. Voir docs/office.md.
- Le laboratoire inclut des tracés, calculs et constructions éditables. Voir docs/maths.md. Le Studio contient les cartes manuelles, les QCM, la planification et des statistiques.
- Les diagnostics de Claude Code et Codex testent présence, version et état de session. Le serveur MCP Node 24 séparé est en lecture seule. Lire docs/mcp.md. Aucun modèle n’a produit de contenu et aucun compte n’est inclus.

L’interface compile et le binaire Tauri de développement Linux a été construit. Les tests de composants Chromium ont utilisé des adaptateurs isolés. Le parcours natif complet, particulièrement les dialogues de fichiers, les échanges Tauri, le chargement du worker PDF, la fermeture avec sauvegarde et le redémarrage, reste à contrôler. Aucune application macOS compilée, signée ou notarisée. Aucun environnement publié. Voir TESTING.md.
