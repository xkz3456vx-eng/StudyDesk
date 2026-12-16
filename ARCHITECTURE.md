# Architecture de StudyDesk AI

## Du document à la sauvegarde

La fenêtre Tauri 2 charge le build Vite de React et TypeScript. `src/bridge.ts` expose `window.desk.call`. Le moteur Rust répartit les opérations dans `src-tauri/src/main.rs`. Le même moteur accepte une ligne JSON par requête avec `--engine --library <dossier>`. Les dialogues natifs restent propres à l’application.

- L’éditeur Tiptap transmet les modifications à `useDraft.ts`. Les sauvegardes sont sérialisées. La navigation attend le brouillon. Une écriture exige la version lue.
- `Library` gère le répertoire actif et les restaurations. `Store` gère les transactions SQLite, les versions, la recherche FTS5 et la corbeille. Voir [le contrat de stockage](docs/storage.md).
- `imports.rs` traite les fichiers un à un. `office.rs` archive les originaux par empreinte et lance les conversions hors du verrou de bibliothèque. Après une restauration, un lot en cours ne peut plus enregistrer dans la nouvelle bibliothèque.
- Le profil vit dans la même base, dans des tables distinctes. `STUDENT_PROFILE.md` est une vue régénérée. Les sauvegardes contiennent le profil et les ressources référencées. Les archives antérieures à un oubli conservent leur contenu.

## Connexions et autorisations

| Parcours | Accès et limites |
|---|---|
| Aide intégrée | `Tutor.tsx` demande un aperçu à `tutor.rs`. Au consentement, le moteur recalcule les données et le routage, contrôle le destinataire, puis libère le verrou avant l’appel. La réponse est traitée comme du texte. |
| Profil | `profile.rs` vérifie rubriques, statut, verrous, version et empreintes d’oubli. Une proposition de l’interface attend la confirmation de l’élève en mémoire. Les propositions MCP suivent [le parcours du profil](docs/profile.md). |
| Fournisseurs | `connect.rs` lit les connexions et le routage hors de la bibliothèque. Les clés des API passent par le Trousseau. Les CLI utilisent leur authentification officielle. Le contrôle des processus est dans `providers.rs`. |
| Vie scolaire | `school.rs` appelle les clients Rust de chaque API. Les deux fichiers de métadonnées et de cache scolaire sont distincts des sauvegardes. Aucun partage avec l’aide intégrée. |
| MCP | `desktop/mcp.cjs` communique par entrée et sortie standard. Les documents ont des autorisations par UUID et version. L’accès au profil est distinct. Une session d’agent ne peut appeler les opérations IA ou scolaires. Voir [MCP](docs/mcp.md). |

Les [règles de confidentialité](SECURITY.md) et la [matrice d’acceptation](docs/acceptance.md) précisent les limites. Les tests Chromium utilisent le build de production et le moteur temporaire. Ils ne reproduisent ni les dialogues natifs ni le Trousseau.
