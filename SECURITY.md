# Protection des données
Base et sauvegardes locales en clair. Utiliser un compte privé, FileVault et uniquement ses propres sauvegardes fiables. Les empreintes détectent les corruptions accidentelles et ne garantissent pas la provenance. Les anciennes bibliothèques restent sur disque après restauration.
Utiliser des données fictives isolées en test. Ne jamais copier d’identifiants. Le serveur MCP en lecture seule exige des autorisations par UUID. Un client distant peut transmettre des contenus. Demander l’accord avant tout partage. Les diagnostics CLI ne lancent aucune tâche pédagogique.
Avant diffusion, examiner les capacités Tauri, les chemins de ressources, les sauvegardes, les conversions Office et les rendus HTML/PDF. Isoler les documents non fiables et vérifier la résistance aux injections et les permissions sur macOS. Aucun audit complet à ce stade.

## Profil étudiant
- Le profil contient des données personnelles. Il reste dans la bibliothèque locale.
- Les agents MCP doivent recevoir un accès explicite (`--profile`). Les fonctions intégrées exigent un accord par envoi. Les deux parcours respectent les sections partagées choisies par l’élève.
- L’oubli efface le texte et son historique de la base (`secure_delete`), mais pas des sauvegardes déjà faites.
- L’identité `--author` dépend du lanceur : ne pas confier son lancement à un modèle.
- Aucun diagnostic médical ou psychologique ne doit être enregistré.

## Connexions IA
- **Clés API** : elles sont rangées uniquement dans le Trousseau macOS (service `fr.studydesk.app.ai`). Elles ne figurent ni dans les fichiers, ni dans les sauvegardes, ni dans les journaux, et l’interface ne peut pas les relire.
- **Envoi des clés** : uniquement en https, sauf vers un serveur local, et sans suivre de redirection.
- **Tests de connexion** : ils envoient une phrase fixe, jamais de contenu scolaire.
- **CLI** : elles sont lancées sans outils, en lecture seule, sans session enregistrée et avec un environnement réduit. Leurs protections ne sont jamais désactivées.
- **Agents** : ils ne peuvent ni lire ni modifier les connexions.

## Aide guidée

L’élève autorise un destinataire à la fois après aperçu. L’application n’enregistre ni la démarche saisie dans le panneau ni les indices. Les CLI reçoivent le texte sur leur entrée standard. Le fournisseur choisi peut avoir sa propre politique de conservation. Pour un document privé, le moteur impose une adresse de boucle locale et désactive le proxy HTTP pour ce trajet. Il faut configurer un serveur de confiance qui exécute réellement le modèle hors ligne. StudyDesk ne contrôle pas les redirections internes de ce serveur.
