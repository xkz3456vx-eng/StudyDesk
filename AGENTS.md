# StudyDesk AI : notes pour les agents (Claude Code, Codex…)

Lis ce fichier en entier avant de toucher au code. Il résume l’état réel du projet au 16/12/2026. Le détail daté est dans [PROGRESS.md](PROGRESS.md), la cible dans [SPECIFICATIONS.md](SPECIFICATIONS.md) (cahier des charges v6.0 et directive V7.2), les règles pour les agents qui aident l’élève dans [docs/agents.md](docs/agents.md).

## Ce qu’est le projet

StudyDesk AI est un espace de travail scolaire pour macOS, en français, destiné à un élève : cahiers, leçons, manuels PDF, exercices, maths, révision, profil étudiant, connexions aux IA et vie scolaire (École Directe, Pronote). Il doit fonctionner hors connexion pour tout ce qui est local.

## Décisions imposées par l’utilisateur (ne pas les remettre en cause)

- **Rust + Tauri 2, sans Electron.** Interface React 19 + TypeScript dans la WebView native.
- **Cible : vraie application `.app` sur MacBook Air M4 (Apple Silicon).** Interface et textes en français.
- **Pas de LaTeX visible** dans l’éditeur d’équations : saisie visuelle MathLive uniquement (le LaTeX reste le format interne).
- **École Directe et Pronote par leur API directement**, pas par MCP. Pronote réécrit en Rust (pas de Python embarqué). Connexion Pronote par QR code **et** par identifiant/mot de passe.
- **Ne rien publier, pousser ou supprimer sans l’accord explicite de l’utilisateur.** Un « oui » vaut pour une seule action (par exemple un seul commit).

## Règles de travail

- **Aucun bouton factice, aucune réponse d’IA simulée.** Une fonction absente est dite absente.
- **Secrets uniquement dans le Trousseau macOS** (crate `keyring`, services `fr.studydesk.app.ai` et `fr.studydesk.app.school`). Jamais dans un fichier, une sauvegarde, un journal ou un message d’erreur. Les tests vérifient qu’aucun secret n’est écrit sur disque.
- **Contenu scolaire** (cours, notes, devoirs, profil) : jamais envoyé à un fournisseur d’IA ou à un agent sans accord explicite. Les opérations `ai.*` et `school.*` sont refusées quand l’auteur n’est pas l’élève (`library.rs`).
- **École Directe bloque les comptes** : jamais de nouvel essai automatique après un refus ; la question de sécurité est toujours répondue par l’élève.
- **Vérifier chaque résultat** et dire clairement ce qui n’a pas été vérifié. Tenir à jour PROGRESS.md, TESTING.md, la matrice [docs/acceptance.md](docs/acceptance.md) et la doc concernée.
- Messages de commit en français, terminés par la ligne `Co-Authored-By` de l’agent.

## Carte du code

| Endroit | Rôle |
|---|---|
| `src-tauri/src/main.rs` | Entrée Tauri, menu français, routage des opérations `window.desk.call(op, args)` ; mode moteur `--engine --library <dossier>` (une requête JSON par ligne) |
| `library.rs`, `store.rs`, `schema.sql`, `profile_v2.sql` | Bibliothèque SQLite (FTS5, versions, conflits, corbeille, sauvegardes), schéma v2 avec le profil |
| `profile.rs` | Profil étudiant et mémoire personnelle (V7.2), rendu `STUDENT_PROFILE.md` |
| `connect.rs` | Connexions IA : CLI Claude Code/Codex, clés API (Anthropic, compatibles OpenAI), modèles locaux, choix de l’agent (`routing.json`) |
| `tutor.rs`, `src/Tutor.tsx` | Aperçu, consentement, aide guidée, observations et recommandations |
| `ocr.rs`, `paddle_ocr.py`, `src/Ocr.tsx` | [PaddleOCR-VL](docs/ocr.md) local facultatif, accord par page |
| `imports.rs`, `src/officeMath.ts` | Import par lot et représentation statique des formules |
| `ecoledirecte.rs`, `pronote.rs`, `school.rs` | Vie scolaire, lecture seule (protocole dans [docs/ecole.md](docs/ecole.md)) |
| `office.rs`, `writer.rs`, `writer_worker.rs`, `providers.rs` | Conversions LibreOfficeKit ; diagnostic des CLI |
| `desktop/mcp.cjs`, `desktop/store.cjs` | Serveur MCP local en lecture seule (Node 24) pour les agents, outils `student_profile_*` |
| `src/main.tsx`, `src/catalog.ts` | Coque, navigation (vues), bibliothèque |
| `src/Editor.tsx`, `MathInput.tsx`, `mathPalette.ts` | Éditeur Tiptap, équations MathLive + palette de symboles |
| `src/Resource.tsx`, `MathLab.tsx`, `Study.tsx`, `Profile.tsx`, `Agents.tsx`, `School.tsx` | PDF, maths, révision, profil, agents IA, vie scolaire |
| `test/*.test.cjs`, `src-tauri/src/*_tests.rs` | Tests Node et Rust |

## Construire et tester

```bash
npm ci
npm run build          # tsc + vite
npm test               # tests Node puis cargo test --no-default-features
npm start              # tauri dev
CARGO_TARGET_DIR="$HOME/Library/Caches/studydesk-target" npm run mac   # vrai .app
npm run dmg            # image Finder avec Writer, voir docs/distribution-mac.md
npm run installer      # release/StudyDesk-AI-<version>.pkg (installe dans /Applications)
```

Pièges connus :
- **OneDrive** : le dossier local de l’utilisateur est dans OneDrive, qui rend des fichiers de `node_modules` « cloud seulement ». Le build reste alors bloqué à 0 % de processeur. Remède : `npm ci` (ou garder le dossier « toujours sur cet appareil »). Toujours mettre `CARGO_TARGET_DIR` hors du dossier synchronisé.
- **Bibliothèque de test** : ne jamais tester sur la vraie bibliothèque de l’élève (`~/Library/Application Support/fr.studydesk.app`). Lancer le `.app` avec `open -n --env STUDYDESK_LIBRARY=<dossier temporaire> ".../StudyDesk AI.app"` (lancer le binaire directement empêche les captures d’écran).
- **Clavier AZERTY** : les outils d’automatisation envoient des caractères, pas de vraies touches. La touche morte `^` n’a jamais été vérifiée sur un vrai clavier.
- **LibreOfficeKit** doit faire partie de StudyDesk. Le test facultatif `libreoffice_round_trip` a réussi sous Linux. Vérifier la fabrication et la mise en page sur Mac sans installation séparée (docs/office.md).

## État et prochaines étapes

Fait et testé (voir PROGRESS.md pour les preuves) : bibliothèque et parcours natif de base, profil étudiant V7.2, connexions IA (CLI, clés, modèles locaux, choix de l’agent), installateur `.pkg` non signé, éditeur d’équations visuel, connecteurs École Directe et Pronote.

À faire, par priorité :
1. **Essais réels École Directe et Pronote.** Jamais validés. Le proxy Linux a refusé la page de démonstration (HTTP 403). L’accès à École Directe a été testé uniquement en boucle locale. Pronote peut être testé sans compte : `cargo test --manifest-path src-tauri/Cargo.toml --no-default-features -- --ignored pronote_demo` (serveur de démonstration public). École Directe se teste uniquement avec le compte de l’élève, par l’élève lui-même.
2. **Essais IA sur Mac**. Aide guidée et « Modifier avec l’IA » reliés aux connexions. Scénarios 85, 86, 87 et 97 exercés avec un fournisseur de test dans Chromium. Vérifier la qualité sur modèle réel. Discussion et Studio génératif restent à développer.
3. **Export Word/ODT/PDF**. Rendu statique depuis le MathML testé sous Linux. Vérifier sur Mac avec LibreOffice ARM64.
4. **Scénarios 45 à 80** : les directives V7 et V7.1 n’ont pas encore été fournies par l’utilisateur.
5. Signature et notarisation Apple (compte développeur nécessaire), validation OCR sur modèle réel, édition avancée, navigateur isolé, Studio (voir ROADMAP.md).

Décisions ouvertes côté utilisateur : supprimer ou non les données de test de sa vraie bibliothèque (créées pendant la première session).
