# Stockage local

Le module Rust `src-tauri/src/store.rs` utilise SQLite via `rusqlite` et initialise le schéma commun de `src-tauri/src/schema.sql`. Chaque connexion est synchrone. Les opérations du bureau passent par une tâche de travail Tauri et un verrou de bibliothèque. Le serveur MCP dispose d’une connexion Node distincte, en lecture seule.

Exemple depuis la fenêtre de l’application, avec la passerelle `src/bridge.ts` active.

```ts
const notebook = await window.desk.call('save', { kind: 'subject', title: 'Mathématiques', year: '2026–2027' })
const note = await window.desk.call('save', { kind: 'note', title: 'Analyse', parentId: notebook.id })
await window.desk.call('save', { id: note.id, version: note.version, content: '<p>Dérivée</p>' })
const results = await window.desk.call('search', { query: 'deriv' })
```

## Opérations

Le contrat de l’interface est décrit par `Item` dans `src/types.ts`. Un résumé contient tous les champs sauf `content`. Les dates de création et de modification sont en UTC. Une échéance est une date civile locale au format `AAAA-MM-JJ` ou une chaîne vide.

| Appel à `call` | Arguments | Résultat |
|---|---|---|
| `list` | aucun | Résumés par modification décroissante, corbeille comprise |
| `read` | `{ id }` | Élément courant, même dans la corbeille |
| `save` | `{ title, kind, … }` pour créer ou `{ id, version, … }` pour modifier | Élément enregistré avec sa nouvelle version |
| `history` | `{ id }` | Résumés des versions de la plus récente à la première, version actuelle comprise |
| `version` | `{ id, version }` | Élément complet dans son état historique |
| `search` | `{ query }` | Jusqu’à 100 résumés actifs classés par pertinence |
| `trash`, `restore` | `{ id, version }` | Racine du sous-arbre après l’opération |

- Les identifiants sont des UUID stables. Un cahier est une matière à la racine, avec une année facultative. Une note peut être créée sans classement. Un chapitre rattaché à un parent exige un cahier. Aucun déplacement dans un descendant ou dans la corbeille n’est autorisé.
- Les mises à jour sont partielles. Le champ `meta`, lorsqu’il est transmis, remplace l’objet entier. Le type est immuable. Pour transformer une note en leçon en conservant la source, créer une leçon distincte et stocker la référence à la note.
- Conserver la version reçue lors de la lecture. Un conflit exige une relecture et une résolution explicite. Pour reprendre une version passée, envoyer ses champs modifiables avec le numéro de la version courante.
- La mise à la corbeille touche seulement les descendants actifs. Restaurer d’abord le parent. Les éléments supprimés antérieurement restent en corbeille et peuvent être restaurés séparément. Aucune purge automatique.
- La recherche FTS5 demande tous les préfixes saisis, avec un poids plus fort pour le titre. L’index porte sur le titre et le texte extrait du HTML. `meta`, les pièces jointes, le balisage et les versions précédentes ne sont pas recherchés. Les opérateurs saisis sont traités comme des mots. Les accents courants du français ne sont pas discriminants.
- Le stockage limite le titre à 512 caractères, la recherche à 512, le corps à 8 000 000 et les métadonnées JSON à 1 000 000 d’unités UTF-16. Le HTML stocké reste une donnée non fiable à assainir avant affichage. La base et ses sauvegardes locales ne sont pas chiffrées par ce module.

## Cohérence et sauvegardes

Le schéma v1 porte `application_id = 0x53444149` et `user_version = 1`. La version 2 ajoute les tables du profil étudiant (`src-tauri/src/profile_v2.sql`, voir [profile.md](profile.md)) dans une migration automatique faite d’une seule transaction et limitée à des ajouts. Une base v1 reste lisible en lecture seule, pour vérifier une ancienne sauvegarde avant de la restaurer. Les connexions en écriture activent `secure_delete`. Une nouvelle base vide est initialisée dans une transaction. Une version inconnue est refusée. Les futures migrations devront conserver les révisions et reconstruire la vue `snapshots` ainsi que le déclencheur d’archivage en cas de changement de colonnes.

La journalisation WAL autorise des lecteurs simultanés. Chaque écriture prend le verrou via `BEGIN IMMEDIATE` avant la comparaison de version. Les modifications, la conservation de la version précédente et l’indexation sont atomiques. L’historique conserve le contenu intégral de chaque révision. Prévoir un suivi de l’espace utilisé avant les imports volumineux.

- `Store::open_read_only(path)` ouvre une base existante en lecture seule. La passerelle MCP `desktop/store.cjs` emploie la même protection. Le filtrage des autorisations par document relève du serveur MCP.
- `store.snapshot(dest)` crée un fichier SQLite cohérent par `VACUUM INTO`, y compris les transactions validées encore dans le journal. Le chemin doit être libre.
- `store.assets()` collecte les noms distincts présents dans `meta.asset` et `meta.pdf` sur toutes les versions, y compris les documents en corbeille. La sauvegarde de `src-tauri/src/library.rs` copie ces fichiers et calcule les empreintes SHA-256 répertoriées dans `manifest.json`.
- `store.check()` vérifie l’intégrité SQLite, les clés étrangères et l’accès aux vues et à l’index. Ces contrôles ne prouvent ni l’authenticité ni la sûreté d’une base externe. Restaurer uniquement une sauvegarde de confiance.
- Une restauration copie et vérifie la base et ses pièces jointes dans un nouveau dossier avant de basculer le pointeur `current`. Le dossier précédent reste sur disque. Un serveur MCP déjà connecté à une ancienne bibliothèque reste lié à celle-ci. Fermer cette session et recréer les autorisations souhaitées après restauration.

## Vérification

À la racine, lancer `cargo test --manifest-path src-tauri/Cargo.toml --locked --no-default-features store::tests`. Les sept scénarios de `src-tauri/src/store_tests.rs` couvrent la réouverture sur disque, l’indexation, deux connexions concurrentes, la corbeille, les rejets, la sauvegarde avec fichiers historiques et le refus d’une base étrangère. Le test `library::tests::recovery` couvre la restauration sur disque et le refus d’un fichier altéré.

Essai ponctuel du module Rust en mode développement, Linux x86-64, dans une base sur disque temporaire. L’enregistrement et l’indexation de 500 leçons synthétiques de 100 paragraphes courts chacune ont pris 2,22 s. Une recherche de deux préfixes a retourné 100 résultats en 6,3 ms, la liste 500 résumés en 6,1 ms et l’instantané SQLite a pris 17,8 ms. La réouverture de la copie a retrouvé les 500 éléments avec un contrôle d’intégrité réussi. Ces mesures concernent uniquement la couche SQLite sur la machine de développement. L’import de fichiers, l’interface, l’OCR et le matériel Apple restent à mesurer séparément.
