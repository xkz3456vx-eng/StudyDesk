# Décisions et points ouverts

## Décisions de l’élève

- Rust, Tauri 2 et React/TypeScript en français sur Apple Silicon. Le système fournit la WebView. Les fonctions locales restent utilisables sans service IA.
- Saisie mathématique visuelle. MathLive sert à la saisie et KaTeX au rendu. La notation source reste interne.
- API scolaires directes en Rust, en lecture seule. La réponse de sécurité appartient à l’élève. Aucun nouvel essai automatique après refus.
- Tout envoi de contenu scolaire à une IA requiert un accord explicite. Les documents privés sont réservés aux modèles locaux. Seul l’élève confirme une modification du profil.

## Choix de mise en œuvre révisables

- Les exercices et évaluations sans indication de confidentialité sont privés. Un agent de secours se sélectionne explicitement. Cette règle évite une transmission à un second service après un échec.
- Les trois indices arrivent dans une réponse unique et se dévoilent un à un. Cela limite les envois. Il faut relancer une demande pour une autre démarche. La reprise d’une séance après fermeture reste à développer.
- L’export Writer utilise des fractions parenthésées, des symboles et des indices ou exposants. La représentation reste statique. Les objets mathématiques natifs et la fidélité exacte des accents restent ouverts.
- Les imports conservent chaque succès. La fenêtre reçoit un bilan compact. Les conversions séquentielles limitent les processus concurrents au prix d’un délai sur les gros lots.

## Décisions et apports attendus

| Sujet | Ce qui dépend de l’élève |
|---|---|
| LibreOffice | Choisir de l’installer sur le Mac pour les conversions locales. L’export HTML reste disponible sans installation. |
| Anciennes données fictives | Décider de leur conservation ou d’un nettoyage séparé après sauvegarde. Aucun nettoyage automatique. |
| Directives V7 et V7.1 | Transmettre les textes pour définir les scénarios 45 à 80. |
| Distribution macOS | Décider de la signature et de la notarisation avec un compte Apple Developer. |
| Essais réels | Choisir les fournisseurs autorisés, utiliser des contenus fictifs et saisir les accès uniquement dans les interfaces prévues. École Directe est réservé à l’élève. |
