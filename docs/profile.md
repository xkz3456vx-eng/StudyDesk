# Profil étudiant et mémoire personnelle (directive V7.2)

Le profil est la mémoire personnelle de référence de StudyDesk. L’élève, Claude Code et Codex lisent et modifient le **même** profil, et ces lectures et modifications passent toutes par le moteur Rust (`src-tauri/src/profile.rs`). Chaque règle n’existe donc qu’à un seul endroit.

## Source de vérité

- **La base SQLite fait référence.** Le profil est stocké dans la bibliothèque, dans des tables dédiées.
- **`STUDENT_PROFILE.md` est un rendu de la base.**
  - Il est écrit dans le dossier de la bibliothèque, à côté de `library.sqlite`.
  - Il est réécrit de façon atomique après chaque modification, à l’ouverture et après une restauration.
  - Il est déterministe : le même profil produit le même fichier.
  - Il ne faut pas le modifier à la main, car il serait réécrit. On le modifie dans « Mon profil étudiant » ou avec les outils MCP. Ce choix évite deux sources de vérité contradictoires.
- **Le profil n’est pas stocké dans `items`.** Le déclencheur de révisions et l’index plein texte de `items` conserveraient sinon le texte d’une information oubliée.

## Modèle de données (schéma v2)

La migration `src-tauri/src/profile_v2.sql` est appliquée automatiquement, dans une seule transaction, à l’ouverture d’une bibliothèque v1. Elle ne fait qu’ajouter des tables. Une sauvegarde v1 reste lisible en lecture seule pour la vérification avant restauration, puis elle est migrée une fois restaurée.

| Table | Rôle |
|---|---|
| `profile_entries` | Une information. Champs : `section`, `label` (intitulé facultatif), `text`, `origin` (`declared`, `verified`, `observed`), `status` (`active`, `proposed`, `archived`), `confidence` (entre 0 et 1, observations seulement), `source`, `evidence` (liste JSON), `author` (dernier auteur : `user`, `claude`, `codex`), `locked`, `version`, dates UTC |
| `profile_history` | Journal en ajout seul : une ligne par version, avec l’action (`create`, `update`, `correct`, `confirm`, `lock`, `unlock`, `restore`, `consolidate`) et l’acteur |
| `profile_forgotten` | Empreintes SHA-256 sans contenu (section et texte normalisé, sans accents ni ponctuation) des informations oubliées |
| `profile_settings` | `learning` (apprentissage automatique) et `shared` (sections transmises aux agents) |

Il y a douze sections fixes : identité et parcours, études et matières, objectifs, orientation et projets, méthodes de travail, préférences pédagogiques, connaissances maîtrisées, difficultés, centres d’intérêt et motivations, disponibilités et échéances, recommandations pédagogiques, instructions pour les agents. « Ce que l’IA a appris sur moi » regroupe les informations d’origine `observed`.

## Règles

1. **Trois catégories.**
   - **Déclarée** : donnée par l’élève, directement ou relayée par un agent.
   - **Vérifiée** : donnée scolaire. Seule l’application peut l’enregistrer, un agent ne peut pas la revendiquer.
   - **Observée** : hypothèse d’un agent. Elle exige une confiance et une source.
   - **Tout ce qu’un agent écrit** (observation, fait relayé, correction) entre au statut `proposed`. Les deux agents le voient aussitôt, marqué non confirmé ; seul l’élève le confirme.
2. **L’élève prime.**
   - Un agent ne peut pas modifier, archiver ni corriger une information dont le dernier auteur est l’élève.
   - Corriger une observation la transforme en information déclarée, active et sans niveau de confiance.
3. **Verrou.** Une information verrouillée ne peut plus être modifiée ni oubliée par un agent. Un agent peut verrouiller une information, mais seul l’élève peut déverrouiller.
4. **Oubli.**
   - Effet : l’information et tout son historique sont supprimés. Il ne reste qu’une empreinte sans contenu.
   - Effacement réel : `PRAGMA secure_delete = ON` écrase les pages libérées, et le moteur vide aussitôt le journal WAL (`wal_checkpoint(TRUNCATE)`). Un test vérifie que le texte n’apparaît plus dans les octets de la base ni de son journal.
   - Toutes les formulations passées de l’information sont bloquées, pas seulement la dernière.
   - Pas de réintroduction : un agent ne peut pas réintroduire la même information, même si l’orthographe ou les accents diffèrent. L’élève, lui, peut la saisir de nouveau explicitement, ce qui lève le blocage.
   - **Limite** : les sauvegardes faites avant l’oubli contiennent encore le texte.
5. **Confidentialité.**
   - Une section non partagée est invisible et intouchable pour les agents.
   - Quand l’apprentissage automatique est désactivé, les agents ne peuvent plus ajouter d’observation.
   - Seul l’élève règle ces paramètres, importe, réinitialise et confirme.
6. **Versions.** Chaque écriture prend le verrou SQLite (`BEGIN IMMEDIATE`) et compare la version reçue. Une version périmée provoque un conflit explicite, ce qui empêche d’écraser une modification concurrente d’un autre agent.
7. **Consolidation déterministe** (« Réorganiser », `student_profile_consolidate`). Les doublons exacts dans une même section sont archivés. On garde en priorité l’information verrouillée, puis la déclarée, puis la vérifiée, puis la plus récente. Deux informations portant le même intitulé avec un texte différent sont **signalées** comme contradiction, sans être modifiées. Aucun modèle d’IA n’intervient.
8. **Contexte d’une tâche** (`student_profile_get_context`). La sélection est déterministe :
   - d’abord les sections essentielles (identité, études, objectifs, préférences, instructions) ;
   - puis les informations qui partagent des mots avec la tâche ;
   - 30 informations au plus par défaut, jamais le profil entier sans limite.

## Accès

- **Application** : la vue « Mon profil étudiant », accessible depuis l’accueil, la barre latérale et les paramètres. Elle propose :
  - la présentation libre et un questionnaire facultatif ;
  - les catégories et l’édition ;
  - la recherche ;
  - l’historique et la restauration ;
  - l’origine de chaque information ;
  - le verrou, l’archivage et l’oubli ;
  - la vue du document de mémoire et les réglages de confidentialité ;
  - l’export et l’import JSON par les dialogues natifs.
- **Agents** : les outils MCP `student_profile_*` (voir [mcp.md](mcp.md)). Le serveur Node lance le moteur Rust en mode `--engine --library <dossier> --author claude|codex` et lui transmet chaque appel.
- **Portabilité** : la sauvegarde complète de la bibliothèque inclut le profil, puisqu’il est dans la même base. L’export JSON indépendant (format 1) contient les informations, l’historique, les réglages, les empreintes d’oubli et le rendu Markdown. L’import ajoute les informations absentes et ignore celles qui existent déjà.

## Modifier avec l’IA

Dans le profil, choisissez une rubrique partagée et une déclaration à ajouter ou à reformuler. Pour un conseil de révision, sélectionnez la demande fondée sur vos objectifs. Vérifiez le contenu et le destinataire avant de donner votre accord. La demande est privée par défaut. Refuser une proposition ou quitter la vue laisse le profil intact.

Dans un exercice ou une évaluation, « Proposer une observation » extrait le texte du travail écrit. Les images et certaines équations peuvent manquer. Le moteur exige un extrait exact de ce travail et une rubrique Méthodes partagée. La confiance initiale de 40 % est un choix prudent pour une seule source, sans valeur statistique. Une analyse ne suffit pas à établir une habitude. Désactiver l’apprentissage empêche ces observations.

L’aide guidée peut joindre sur demande jusqu’à huit informations actives et partagées parmi études, objectifs, méthodes, préférences et instructions. Les déclarations sont prioritaires. Les conseils ne reçoivent que les objectifs. Les propositions en attente et les rubriques exclues restent hors de ces demandes.

### Écriture et historique

La réponse reste en mémoire avant confirmation. Au clic de l’élève, `profile.acceptSuggestion` contrôle les permissions, les empreintes d’oubli et les versions dans une transaction. Pour un ajout, l’historique v2 enregistre la proposition (acteur `assistant`, statut `proposed`) puis la confirmation (`user`, statut `active`). Pour une reformulation, seule la confirmation change la déclaration. Le nom du fournisseur figure dans la source. Une observation référence aussi le document et sa version.

## Limites actuelles

La présentation libre reste enregistrée telle quelle. Aucune analyse en arrière-plan ni lecture automatique des plateformes scolaires.
- **Confiance accordée au lanceur.** L’identité `--author` est déclarée par celui qui lance le moteur. Un agent qui aurait un accès direct au système de fichiers pourrait contourner ces règles ; seul l’accès par MCP est contrôlé.
- **Pas de verrou par section** : un verrou se pose sur une information.
