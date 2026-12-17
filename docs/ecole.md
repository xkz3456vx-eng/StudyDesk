# Vie scolaire : École Directe et Pronote

StudyDesk se connecte directement aux deux plateformes, sans serveur MCP intermédiaire. Les deux API sont **non officielles** et peuvent changer sans prévenir.

Sources :
- la documentation communautaire `EduWireApps/ecoledirecte-api-docs` ;
- le serveur EcoleDirecteMCP (licence MIT), qui fonctionne sur ce Mac ;
- `bain3/pronotepy` (licence MIT), dont la partie utile est réécrite en Rust.

## Règles communes

- **Lecture seule** : emploi du temps, devoirs et notes. StudyDesk ne coche aucun devoir et n’envoie aucun message.
- **Secrets** : le mot de passe, les jetons, les réponses de double authentification et l’identifiant d’appareil sont enregistrés uniquement dans le Trousseau macOS (service `fr.studydesk.app.school`). Ils ne vont jamais dans un fichier, une sauvegarde, un journal ou un message d’erreur.
- **Aucun nouvel essai automatique** après un refus : École Directe bloque les comptes. La question de sécurité est toujours répondue par l’élève.
- **Confidentialité** : les données restent dans la bibliothèque locale. Elles ne sont transmises ni aux agents, ni à une IA, ni au profil étudiant.

## École Directe

La base est `https://api.ecoledirecte.com/v3`, avec le paramètre `v=` (constante `ED_VERSION`). Chaque appel envoie un corps de la forme `data=<JSON>`.

1. **Cookie GTK** : `GET login.awp?gtk=1` pose le cookie `GTK`, renvoyé ensuite dans l’en-tête `X-GTK`.
2. **Connexion** : `POST login.awp` avec les champs `identifiant`, `motdepasse`, `isReLogin`, `uuid` et `fa`. La réponse dépend du code :
   - 200 : le jeton arrive dans l’en-tête `X-Token` ;
   - 250 : une double authentification est demandée ;
   - 505 : les identifiants sont refusés.
3. **Question de sécurité** (code 250) :
   - `POST connexion/doubleauth.awp?verbe=get` renvoie la question et les propositions, encodées en Base64 ;
   - l’élève choisit une réponse ;
   - `POST connexion/doubleauth.awp?verbe=post` avec `{choix}` renvoie `cn` et `cv`.
4. **Connexion finale** : nouveau GTK, puis login avec `cn` et `cv`, à la racine et dans `fa`. Le couple `cn`/`cv` est gardé dans le Trousseau pour les connexions suivantes.
5. **Données** :
   - `E/{id}/emploidutemps.awp` (emploi du temps), avec `{dateDebut, dateFin, avecTrous}` ;
   - `Eleves/{id}/cahierdetexte.awp` (devoirs) ;
   - `eleves/{id}/notes.awp` (notes).

## Pronote

1. **Page de démarrage** : `GET <url>/eleve.html`, ou `mobile.eleve.html?fd=1&bydlg=A6ABB224-12DD-4E31-AD3E-8A39A1C2C335&login=true` pour la connexion appli mobile. La page contient `Start({h, a, CrA, CoA, http})` : `h` est la session, `a` l’espace.
2. **Chiffrement** : AES-128-CBC, avec la clé initiale `MD5("")` et un IV initial nul.
   - `FonctionParametres` envoie `iv_temp`, chiffré en RSA-1024 PKCS#1 v1.5 si `http` est présent.
   - L’IV devient ensuite `MD5(iv_temp)`.
3. **Appels** : `POST <racine>/appelfonction/{a}/{h}/{no}` avec `{session, no, id, dataSec}`.
   - `no` est le numéro d’appel (1, 3, 5…), chiffré puis écrit en hexadécimal.
   - Avec `CoA`, les données sont converties en hexadécimal, compressées en deflate brut, puis réécrites en hexadécimal.
   - Avec `CrA`, elles sont aussi chiffrées.
4. **Authentification** : `Identification` renvoie `challenge`, `alea`, `modeCompLog` et `modeCompMdp`.
   - La clé est `MD5(identifiant + SHA256(alea + motdepasse))`, le hash SHA256 étant écrit en hexadécimal majuscule.
   - Le challenge chiffré avec cette clé est envoyé dans `Authentification`.
   - La réponse contient `cle`, qui donne la clé de session.
5. **QR code** : le QR contient `{jeton, login, url}`, chiffrés avec `MD5(code à 4 chiffres)`. La connexion en mode appli mobile renvoie `jetonConnexionAppliMobile`, un jeton réutilisable qui change à chaque connexion.
6. **Identifiant et mot de passe** : connexion directe, puis `JetonAppliMobile` avec un code tiré au hasard, ce qui permet de basculer sur le jeton. Le mot de passe n’est jamais conservé. Cette méthode ne passe pas par un ENT ; dans ce cas, il faut utiliser le QR code.
7. **Données** :
   - `PageEmploiDuTemps` (onglet 16), semaine par semaine ;
   - `PageCahierDeTexte` (onglet 88) ;
   - `DernieresNotes` (onglet 198), période par période.

### Contrôle hors ligne de Pronote

Comparaison avec pronotepy 2.15.7 (MIT, fichiers `pronoteAPI.py` et `clients.py`). La préparation de l’IV, l’ordre compression puis chiffrement à l’envoi, le déchiffrement puis la décompression à la réception et le calcul du challenge concordent à la lecture. StudyDesk utilise des messages fixes pour les erreurs de l’API et refuse une réponse sans `dataSec`. La comparaison ne valide pas le protocole actuel du serveur.

### Cas particuliers École Directe

- Au code 250 avec `data.totp` vrai, StudyDesk attend la saisie de l’élève, puis demande un nouveau GTK et envoie le code une fois dans `fa`. Il ne conserve pas le code.
- Pour un compte famille principal, le premier enfant de `profile.eleves` fournit l’identifiant des requêtes. Le choix d’un autre enfant reste à développer.
- Les codes 520, 521 et 525 interrompent la synchronisation, y compris pendant le chargement du texte journalier des devoirs. L’élève décide de la prochaine tentative. Le cache précédent est conservé.

### Après la validation d’une question

Chaque question ou code correspond à une seule tentative. StudyDesk ferme le formulaire après une erreur et conserve le premier message affiché. Une nouvelle question fournie par la plateforme demande une nouvelle décision de l’élève.

Si la connexion finale échoue après acceptation de la réponse, le message précise cette étape. Si le compte a été enregistré avant une erreur de chargement, le statut local et le dernier cache disponible restent visibles. Le message indique la partie concernée (emploi du temps, devoirs ou notes). Seule une action de l’élève relance la synchronisation.

Dans une ancienne version, valider une seconde fois la même question pouvait masquer l’erreur initiale avec « Aucune connexion École Directe en cours ». Ce message ne permet pas de conclure que la réponse était incorrecte.
