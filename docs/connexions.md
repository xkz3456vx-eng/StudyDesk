# Connecter une IA à StudyDesk

Tout se passe dans **Agents IA**, dans la barre latérale. Il existe trois façons de connecter une IA, et vous pouvez en utiliser plusieurs à la fois.

**Ce qui est envoyé.** Le bouton « Tester » envoie une seule phrase : « Réponds uniquement par le mot OK. » Aucun cours ni aucune information personnelle ne part. Les fonctions d’IA de StudyDesk (aide aux exercices, Studio, etc.) utiliseront ces connexions, mais elles ne sont pas encore intégrées.

## Choisir l’agent

En haut de la page, la section « Choix de l’agent » propose quatre réglages :

- **Agent principal** : celui qui répond par défaut.
- **Agent de vérification** : facultatif, il relit le travail du principal.
- **Ordre de secours** : en cas d’échec ou de limite d’utilisation atteinte, StudyDesk passe à l’agent suivant (routage automatique).
- **« Documents privés : uniquement les modèles locaux »** : activé par défaut, ce réglage garantit qu’un document privé ne part jamais vers un service en ligne.

Choisissez de préférence des agents marqués « testé ». Ces réglages serviront dès que les fonctions d’IA seront intégrées.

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
