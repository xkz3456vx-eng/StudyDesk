# Protection des données
Base et sauvegardes locales en clair. Utiliser un compte privé, FileVault et uniquement ses propres sauvegardes fiables. Les empreintes détectent les corruptions accidentelles et ne garantissent pas la provenance. Les anciennes bibliothèques restent sur disque après restauration.
Utiliser des données fictives isolées en test. Ne jamais copier d’identifiants. Le serveur MCP en lecture seule exige des autorisations par UUID. Un client distant peut transmettre des contenus. Demander l’accord avant tout partage. Les diagnostics CLI ne lancent aucune tâche pédagogique.
Avant diffusion, examiner les capacités Tauri, les chemins de ressources, les sauvegardes, les conversions Office et les rendus HTML/PDF. Isoler les documents non fiables et vérifier la résistance aux injections et les permissions sur macOS. Aucun audit complet à ce stade.

## Profil étudiant
- Le profil contient des données personnelles. Il reste dans la bibliothèque locale.
- Les agents n’y accèdent que par un accès MCP explicite (`--profile`), et seulement aux sections partagées choisies par l’élève.
- L’oubli efface le texte et son historique de la base (`secure_delete`), mais pas des sauvegardes déjà faites.
- L’identité `--author` dépend du lanceur : ne pas confier son lancement à un modèle.
- Aucun diagnostic médical ou psychologique ne doit être enregistré.
