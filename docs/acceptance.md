# Matrice des 44 scénarios d’acceptation (§38)

État au 15/12/2026, sur MacBook Apple Silicon (macOS 27.2.1, arm64), avec le `.app` de version 0.1.0 non signé.

Légende :
- **Vérifié** : exécuté dans le `.app`, résultat contrôlé, y compris en base.
- **Partiel** : une partie fonctionne et a été exécutée, le reste manque.
- **Non vérifié** : du code existe, mais aucun essai ne l’a exercé sur Mac.
- **Non implémenté** : rien de livré.

Un test unitaire seul ne vaut pas « Vérifié ».

| # | Scénario | État | Preuve ou constat | Prochaine action |
|---|---|---|---|---|
| 1 | Cahiers créés depuis une présentation | Non implémenté | Création manuelle uniquement, testée dans le `.app` | Connecteur CLI, puis outil MCP `library_create_subject` en écriture, avec accord |
| 2 | Import de centaines de documents | Non vérifié | Le dialogue accepte plusieurs fichiers (`pick_files`), mais un seul PDF a été essayé | Essai en lot et mesure ; import de dossier |
| 3 | Classement par matière | Non implémenté | Aucun classement automatique | Boîte de réception avec catégorie « À vérifier » |
| 4 | Chapitres et leçons identifiés | Non implémenté | — | Analyse des documents |
| 5 | Import d’un manuel complet | Partiel | PDF d’une page importé, original conservé tel quel (SHA-256), lu avec PDF.js dans le `.app` | Essai sur un manuel de plusieurs centaines de pages, avec mesure de la mémoire |
| 6 | Exercice retrouvé par numéro et page | Non vérifié | Une recherche plein texte existe dans le lecteur PDF, mais elle n’a pas été essayée. Il n’y a pas d’index des exercices ni des pages imprimées | Indexer les pages et les numéros d’exercices |
| 7 | Espace de travail lié à l’énoncé | Partiel | Exercice créé depuis une sélection PDF avec le lien « manuel · p. 1 ». Après correctif, l’énoncé capturé correspond à une sélection faite sur une ligne. Glisser sur plusieurs lignes et sélectionner jusqu’au bord des lignes ne sont pas revérifiés | Panneaux redimensionnables du §15 |
| 8 | Rédiger une leçon complète | Partiel | Leçon avec texte accentué et équation KaTeX, enregistrée (version 5) | Fonctions manquantes du §10.2 |
| 9 | Modifier un document importé | Non vérifié | LibreOffice absent de ce Mac | Installer LibreOffice avec accord, puis lancer le test ignoré |
| 10 | Graphique manuel | Partiel | Points A(1 ; 2) et B(3 ; 4) placés au clic, mode Construction | Segments, vecteurs, annotations à vérifier |
| 11 | Graphique automatique | Vérifié | f(x) = x² − 3 tracée ; f(0) = −3, intégrale sur [0 ; 2] = −3,333, zéro 1,732 | Intersections, asymptotes, 3D |
| 12 | Modifier une figure géométrique | Non vérifié | Construction éditable selon docs/maths.md | Essai dans le `.app` |
| 13 | Équations complexes | Partiel | Saisie LaTeX avec rendu KaTeX, sans éditeur visuel | Éditeur visuel (MathLive ou équivalent) |
| 14 | Schéma manuel | Non implémenté | Aucun éditeur vectoriel identifié | Éditeur de schémas du §14 |
| 15 | Schéma modifiable généré par l’IA | Non implémenté | — | Après les connecteurs |
| 16 | Notes hors connexion | Partiel | Aucune ressource distante (CSP `default-src 'none'`), mais pas d’essai réseau coupé | Essai avec le Wi-Fi coupé |
| 17 | Notes brutes transformées en leçon | Non implémenté | — | Connecteur IA avec accord explicite |
| 18 | Fusion de séances | Non implémenté | — | — |
| 19 | Connaissances d’une autre matière | Non implémenté | Pas de graphe de connaissances | Mémoire et graphe (§18) |
| 20 | Réponse avec citations | Non implémenté | — | — |
| 21 | Accompagner sans donner la solution | Non implémenté | — | — |
| 22 | Vérifier mathématiquement une réponse | Partiel | Moteur local testé (tests `math`), non relié à une réponse d’agent | Outil MCP `math_verify` |
| 23 | Fiche de révision générée | Non implémenté | — | — |
| 24 | Quiz interactif généré | Non implémenté | Cartes et QCM manuels existants ; carte créée et planifiée dans le `.app` | Génération via un agent |
| 25 | Sujet complet généré | Non implémenté | — | — |
| 26 | Examen blanc | Non implémenté | — | — |
| 27 | Navigateur avec l’IA | Non implémenté | — | Navigateur isolé (§21) |
| 28 | Support sourcé | Non implémenté | — | — |
| 29 | Connecter réellement Claude Code | Non vérifié | Diagnostic de présence et de version dans `providers.rs` ; écran Agents IA non ouvert sur ce Mac, aucune tâche lancée | Adaptateur `stream-json` avec autorisations minimales |
| 30 | Connecter réellement Codex | Non vérifié | Même situation (diagnostic seulement) | Adaptateur `codex exec --json` |
| 31 | Changer d’agent pendant un exercice | Non implémenté | — | Transmissions persistantes (§26.2) |
| 32 | Revenir au premier agent sans perte | Non implémenté | — | — |
| 33 | Reprendre une tâche interrompue | Non implémenté | — | Tâches persistantes |
| 34 | Deux agents en parallèle | Non implémenté | — | — |
| 35 | Empêcher les conflits de modification | Partiel | Contrôle de version optimiste dans le moteur (test Rust `concurrent_edit_requires_current_version`) | Verrous de tâches entre agents |
| 36 | Alimenter le graphe de connaissances | Non implémenté | — | — |
| 37 | Profil pédagogique mis à jour | Non implémenté | — | — |
| 38 | Modifier ou supprimer les observations | Non implémenté | — | — |
| 39 | Exporter les documents | Non vérifié | Export HTML et SVG présent dans le code, non essayé dans le `.app` ; DOCX, ODT et PDF demandent LibreOffice | Essai d’export dans le `.app` |
| 40 | Sauvegarder et restaurer la bibliothèque | Vérifié | Sauvegarde : 7 éléments, PDF original, manifeste SHA-256. Restauration dans une nouvelle bibliothèque (UUID), `integrity_check` ok, ancienne bibliothèque conservée. Après redémarrage, l’application rouvre la bibliothèque restaurée avec 9 éléments et le PDF | Restauration d’une sauvegarde altérée dans le `.app` |
| 41 | Redémarrer sans perte | Partiel | Saisie suivie de ⌘Q immédiat : la phrase est en base (défaut corrigé, voir TESTING.md). Données présentes après plusieurs redémarrages. « Quitter » du Dock : essai non concluant | Refaire l’essai du Dock et de la fermeture de session |
| 42 | Fonctionnement hors connexion | Non vérifié | Voir 16 | Essai réseau coupé |
| 43 | Performances Apple Silicon | Non mesuré | `.app` de 16,5 Mo, compilation release en 54 s ; aucune mesure d’exécution | Mesures de démarrage, de mémoire et d’un gros PDF |
| 44 | Isolation et permissions des agents | Partiel | Serveur MCP en lecture seule avec accord par UUID (tests Node) ; aucun agent opérationnel | Audit des capacités Tauri et des permissions des CLI |
