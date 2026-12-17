# Connecter une IA à StudyDesk

Tout se passe dans **Agents IA**, dans la barre latérale. Il existe trois façons de connecter une IA, et vous pouvez en utiliser plusieurs à la fois.

**Ce qui est envoyé.** Le bouton « Tester » envoie une seule phrase : « Réponds uniquement par le mot OK. » Aucun cours ni aucune information personnelle ne part. L’aide guidée utilise ces connexions après présentation et confirmation de chaque envoi.

## Choisir l’agent

En haut de la page, la section « Choix de l’agent » propose quatre réglages :

- **Agent principal** : celui qui répond par défaut.
- **Agent de vérification** : choisissez un autre agent pour demander un deuxième avis après une réponse.
- **Ordre de secours** : les agents sont proposés dans cet ordre. Chaque destinataire demande votre accord.
- **« Documents privés : uniquement les modèles locaux »** : cette règle obligatoire garantit qu’un document privé ne part jamais vers un service en ligne.

Choisissez de préférence des agents marqués « testé ». Pour les demandes privées, vérifiez que le serveur local utilise bien un modèle hors ligne.

## 1. Claude Code ou Codex, avec votre abonnement

1. **Installer.** Si la carte indique « Non installé », le bouton « Page d’installation officielle » ouvre la documentation du fournisseur. Suivez-la, puis cliquez sur « Vérifier à nouveau ».
2. **Se connecter.** « Se connecter » ouvre le Terminal sur la commande officielle (`claude auth login` ou `codex login`). Suivez les instructions dans le navigateur. StudyDesk ne voit ni votre mot de passe ni votre jeton.
3. **Tester.** Revenez dans StudyDesk et cliquez sur « Tester ». Si la réponse « OK » s’affiche, la carte passe à « Connecté », avec la date du test.

Le test passe par le mode non interactif officiel de chaque outil, avec des droits réduits :

- **Claude Code** : `-p` sans aucun outil (`--tools ""`), mode `dontAsk`, sans session enregistrée ni serveur MCP.
- **Codex** : `exec` en bac à sable en lecture seule, éphémère, sans votre configuration personnelle.

Dans les deux cas, le test tourne dans un dossier vide et temporaire.

## 2. Une clé API, chez n’importe quel fournisseur

1. **Créer la clé.** Faites-le sur le site du fournisseur : Anthropic, OpenAI, Mistral, Google Gemini, Groq, OpenRouter, DeepSeek, xAI, ou tout autre service compatible OpenAI.
2. **Remplir le formulaire.** Dans « Ajouter une clé API », choisissez le fournisseur ; l’adresse se remplit seule et reste modifiable. Collez la clé, puis cliquez sur « Enregistrer ».
3. **Choisir le modèle.** « Charger les modèles » interroge le service et confirme au passage que la clé est acceptée. Choisissez un modèle dans la liste.
4. **Tester.** Cliquez sur « Tester ».

La clé est rangée dans le **Trousseau macOS**. Elle n’apparaît dans aucun fichier de StudyDesk, ni dans les sauvegardes, et l’application ne l’affiche plus jamais. « Supprimer » l’efface du Trousseau ; pensez aussi à la révoquer sur le site du fournisseur si nécessaire. Les adresses doivent commencer par `https://`, et les redirections sont refusées, pour que la clé ne parte jamais vers un autre serveur.

## 3. Des modèles locaux, sur ce Mac et sans Internet

1. **Installer l’application.** Installez [Ollama](https://ollama.com/download) ou [LM Studio](https://lmstudio.ai) ; le bouton « Site officiel » y mène.
2. **Préparer un modèle.** Téléchargez un modèle dans l’application. Pour LM Studio, démarrez aussi son serveur local.
3. **Ajouter la connexion.** Cliquez sur « Vérifier à nouveau » : StudyDesk détecte le serveur (ports 11434 et 1234 sur ce Mac). Cliquez ensuite sur « Ajouter », puis sur « Tester ».

Avec un modèle local, rien ne sort de l’ordinateur. Prévoyez de la place : un modèle pèse souvent plusieurs gigaoctets.

## Modèles de Codex et Claude Code

Dans **Agents IA**, cliquez sur **Modèle de Codex** ou **Modèle de Claude Code** en haut de la page. Vous pouvez préparer les réglages avant d’installer l’outil. Pour envoyer une demande, installez-le puis cliquez sur **Vérifier à nouveau**. Choisissez **Par défaut** ou une tâche. Saisissez l’identifiant accepté par votre abonnement, choisissez l’effort de raisonnement et cliquez sur **Enregistrer pour cette tâche**. Un champ vide reprend sa valeur par défaut. Si cette valeur est vide aussi, le fournisseur décide. Codex ignore la configuration personnelle. Le bouton **Tester** vérifie le réglage par défaut enregistré.

Pour un exercice, choisissez Général, Mathématiques, Rédaction ou Correction avant de décrire votre démarche. Ce choix règle le modèle de l’aide guidée. Le profil, l’analyse du travail, les conseils et la vérification ont chacun leur réglage. Les connexions API et locales conservent le modèle choisi sur leur propre carte.

L’aperçu indique le modèle demandé. Après la réponse, StudyDesk affiche le nom renvoyé dans les métadonnées du fournisseur ou « non précisé ». Un identifiant ou un effort non pris en charge peut entraîner un refus. Essayez alors le réglage par défaut.

## Demander une relecture

Par exemple, choisissez Codex comme agent principal et Claude Code comme agent de vérification, ou inversement. Après une réponse, cliquez sur **Préparer une relecture**. Pour un exercice, affichez d’abord les trois indices. Examinez la demande, la réponse et le destinataire, puis autorisez cet envoi séparément. La relecture ne change ni la réponse initiale ni le profil. Pour un document privé, les deux agents doivent être des connexions locales distinctes.
