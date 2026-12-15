# Mission de reprise pour Claude Code — StudyDesk AI

Tu reprends le développement de StudyDesk AI commencé avec Codex. Travaille en français dans le dossier du projet fourni. Commence par lire ce message et le fichier SPECIFICATIONS.md en entier. Il contient mon cahier des charges original v6.0, y compris les 44 scénarios d’acceptation. Si le présent message est suivi directement du cahier des charges, c’est le même document.

**Ma décision technique ultérieure est impérative. Utilise Rust avec Tauri 2, sans Electron.** Cette décision prime sur les recommandations initiales du §30 pour le socle de bureau. Conserve l’interface React/TypeScript embarquée dans la WebView native et les fonctions locales hors connexion. La cible est une vraie application .app, en français, sur MacBook Air M4, 16 Go de RAM et 256 Go de stockage.

## Retrouver le travail déjà fait

L’archive StudyDesk-reprise.zip contient les sources en cours, les fichiers de verrouillage, les tests et la documentation. Le dépôt GitHub xkz3456vx-eng/StudyDesk était vide à l’ouverture de la session. Codex n’a effectué ni commit ni push. Ne remplace pas ces fichiers par un clone vide. Si tu n’as que le texte et aucun fichier source, demande-moi l’archive avant de repartir de zéro. Préserve les modifications existantes. Ne publie rien sans mon accord.

Lis README.md, PROGRESS.md, TESTING.md, ROADMAP.md, SECURITY.md, docs/agents.md et les notes techniques de docs/. Vérifie les fichiers réels et les versions avant de modifier le projet. Ne confonds pas les exigences du cahier des charges avec des fonctionnalités livrées.

## État technique

- src-tauri/src/main.rs expose les opérations Tauri. store.rs, schema.sql et library.rs gèrent SQLite FTS5, les versions, les conflits, la corbeille et les sauvegardes. office.rs conserve les originaux et utilise LibreOffice pour certaines conversions.
- src/main.tsx assemble la navigation, la bibliothèque et les paramètres. src/bridge.ts relie la WebView à Rust. Les modules Editor, Resource, MathLab et Study couvrent déjà une partie du traitement de texte Tiptap, des PDF, des graphiques, des exercices, des cartes, des QCM manuels et du planning. L’assemblage global et les styles sont récents.
- providers.rs diagnostique les deux CLI. desktop/mcp.cjs et desktop/store.cjs forment un serveur MCP local Node.js 24 en lecture seule, avec sélection explicite par UUID et contrôle de version. Les agents ne sont pas encore des tuteurs opérationnels. Il n’existe pas encore de génération, de collaboration synchronisée ni de mémoire adaptative complète.
- Vérification sous Linux x86-64 uniquement. Compilation TypeScript/Vite et binaire graphique Rust/Tauri de développement réussis. 12 tests Node et 13 tests Rust réussis, avec un test LibreOffice supplémentaire exécuté séparément. Tests Chromium isolés de composants. Aucune validation complète du parcours natif, aucune compilation macOS, aucune signature ou notarisation. Les outils de la machine cloud ne font pas partie de l’archive.

## Première mission concrète

1. Inspecte le système disponible. Sur Mac, vérifie Xcode Command Line Tools, Rust stable ARM64, Node 24, npm et les dépendances facultatives. À la racine, lance npm ci, npm run build, npm test puis npm start. Sur Linux, consulte docs/linux.md et adapte les chemins à ton environnement. Utilise une bibliothèque de test séparée.
2. Priorité au parcours natif complet. Crée un cahier, un chapitre et une leçon avec équation. Importe un PDF, sélectionne un énoncé, crée un exercice lié à sa page, puis une carte. Teste le graphique, la recherche accentuée, la fermeture immédiate après saisie, le redémarrage hors connexion, la corbeille, l’export et la restauration dans une bibliothèque distincte. Corrige les défauts constatés et ajoute des tests de régression. Vérifie les autorisations Tauri, le chargement PDF.js, les dialogues et les raccourcis macOS. Vérifie que le moteur de stockage n’est pas bloqué pendant les conversions.
3. Sur Mac, lance npm run mac et ouvre réellement le .app. Si tu es sous Linux, poursuis les tâches portables et indique précisément les vérifications Apple restantes.
4. Tiens une matrice des 44 scénarios avec preuves, résultats, limites et prochaines actions. Continue ensuite le cahier des charges par phases fonctionnelles selon ROADMAP.md. Priorise la fiabilité et la protection des données, puis l’OCR et l’édition avancée, les connecteurs officiels Claude Code et Codex, les droits MCP, la transmission des tâches, la mémoire pédagogique, le navigateur isolé et le Studio.
5. Mets à jour PROGRESS.md, TESTING.md et la documentation à chaque étape. Termine les documents manquants du §37, notamment l’architecture, les décisions, les licences et le guide utilisateur. Conserve les objectifs des §38 à 40.

Développe réellement et teste au fur et à mesure. N’ajoute aucun bouton factice et ne simule jamais de réponse IA. Réutilise les authentifications officielles autorisées sans extraire les secrets. Aucun contenu scolaire ne doit être transmis à un fournisseur sans accord explicite. Ne désactive pas les protections des CLI. Prends les décisions ordinaires de façon autonome. Commence maintenant par vérifier les sources et lancer les tests.
