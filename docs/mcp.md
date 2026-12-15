# Outils locaux StudyDesk

## Lancement depuis les sources

La bibliothèque appartient au moteur Rust. L’adaptateur Node.js (`desktop/store.cjs`) ouvre la base existante avec SQLite en lecture seule et vérifie son format. Après une restauration, arrêter le serveur et utiliser le nouveau chemin fourni par l’application.

Le serveur MCP utilise l’entrée et la sortie standard d’un processus Node.js 24. Il n’écoute sur aucun port. Le lancer **via un client MCP local de confiance** après `npm ci`. L’exécutable du client est le chemin absolu de Node (`node -p process.execPath`). Ses arguments, dans l’ordre, sont ceux qui suivent `node` dans cette commande.

```sh
node "/chemin/StudyDesk/desktop/mcp.cjs" --db "/chemin/absolu/library.sqlite" --allow "UUID-de-la-leçon" --allow "UUID-de-l’exercice"
```

Remplacer les chemins et les identifiants par les valeurs locales. Chaque `--allow` vaut pour **un seul** élément. Autoriser une matière n’autorise aucun chapitre. De 1 à 32 UUID sont acceptés par processus. La base doit déjà exister. Une session sans sélection valide est refusée. Lancé seul dans un terminal, le serveur attend des messages MCP. Le test `node --test test/agents.test.cjs` exécute une session complète sur une bibliothèque temporaire créée et modifiée par le moteur Rust (Cargo requis pour les tests).

Au lancement, le serveur mémorise la version courante de chaque élément autorisé. Il vérifie la version et la corbeille à chaque appel. Tout changement rend cette version inaccessible. Fermer le processus pour révoquer les accès futurs. Chaque redémarrage accorde l’accès aux **versions alors courantes**. Ne pas conserver une configuration de lancement automatique si l’accès doit être ponctuel.

## Contrat de lecture

| Outil | Arguments | Résultat |
| --- | --- | --- |
| `agent_get_context` | `{}` | Inventaire visible |
| `library_list_subjects` | `{}` | Matières visibles |
| `library_list_chapters` | `{subjectId?}` | Chapitres visibles, filtrables par matière autorisée |
| `library_search` | `{query}` | Correspondance littérale dans le titre ou le texte, sans distinction de casse ou d’accents. De 1 à 256 caractères |
| `document_read` | `{id, offset?}` | Métadonnées, `text`, `nextOffset`. Commencer à zéro et reprendre à la valeur retournée, jusqu’à `null` |

Les quatre inventaires renvoient `{documents: [...]}`. Chaque ligne contient `id`, `kind`, `title`, `version` et `parentId` (nul si le parent est absent ou hors périmètre). Les identifiants sont des UUID. Les extraits sont paginés par blocs de 8 000 unités UTF-16 au maximum. Le serveur lit uniquement le champ texte HTML transformé en texte brut. Il exclut les attributs des liens, les images, les fichiers et les métadonnées internes. Les textes visibles peuvent eux-mêmes contenir des URL ou des informations privées.

Entrées strictes et sorties structurées validées avec Zod. En cas d’erreur d’outil, vérifier `isError` et relire le contexte. Un document non autorisé ne se distingue pas d’un document absent. Aucun outil ne prend de chemin, de SQL ou de commande.

## Limites de confidentialité

Le client et la personne qui lance le processus contrôlent ses arguments. Ces permissions protègent l’interface MCP. Elles ne restreignent pas les autres outils d’un agent qui posséderait déjà un accès au système de fichiers. Ne pas confier l’exécution du lanceur à un modèle. Le serveur ne transmet rien au réseau. Un client connecté à un fournisseur distant peut transmettre des extraits. Vérifier le destinataire, le périmètre et le consentement avant tout partage. Les données déjà lues ne peuvent pas être révoquées chez le destinataire.

L’écriture de documents, la lecture de pièces jointes, les graphiques structurés, la mémoire partagée et les transmissions automatiques restent à implémenter. Voir [le protocole de session](agents.md).

## Profil étudiant

Le profil a son propre accès, distinct de l’accès aux documents. Il n’est accordé que si `--profile` est fourni :

```sh
node desktop/mcp.cjs --profile write --agent claude \
  --engine "/Applications/StudyDesk AI.app/Contents/MacOS/studydesk" \
  --library "$HOME/Library/Application Support/fr.studydesk.app"
```

- `--profile read` expose seulement les outils de lecture. `write` ajoute les outils d’écriture, annotés `readOnlyHint: false`.
- `--agent` (`claude` ou `codex`) identifie l’auteur dans l’historique.
- Le serveur lance le moteur Rust (`--engine`), qui applique toutes les règles : sections partagées, verrous, précédence de l’élève, observations proposées, oubli définitif. Voir [profile.md](profile.md).
- `--allow` peut être omis quand seul le profil est autorisé.

| Outil | Effet |
| --- | --- |
| `student_profile_read`, `student_profile_search` | Informations des sections partagées |
| `student_profile_get_context` | Sélection déterministe pour une tâche. À appeler en début de session |
| `student_profile_get_goals`, `student_profile_get_preferences` | Objectifs et orientation ; préférences et méthodes |
| `student_profile_get_history`, `student_profile_get_evidence` | Versions, auteurs, source et preuves |
| `student_profile_export` | Export des sections partagées, sans les empreintes d’oubli |
| `student_profile_add_fact`, `student_profile_update_goals`, `student_profile_update_preferences` | Information déclarée par l’élève dans la conversation |
| `student_profile_add_observation` | Hypothèse avec confiance et source, au statut `proposed` |
| `student_profile_update`, `student_profile_correct_observation` | Modification ou correction. Refusée sur une information verrouillée ou saisie par l’élève |
| `student_profile_remove_fact`, `student_profile_remove_observation` | Oubli définitif. Réintroduction refusée |
| `student_profile_lock_field`, `student_profile_consolidate` | Verrou ; archivage des doublons et signalement des contradictions |

En cas de refus, le moteur renvoie la règle appliquée, en français, dans `isError`.
