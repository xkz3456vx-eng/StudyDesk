# Priorités de reprise

1. Reproduire les tests, lancer la vraie fenêtre Tauri sur Mac et corriger le premier parcours de bout en bout. Vérifier les conflits de versions, la navigation et la fermeture. Tester le thème, les raccourcis, VoiceOver et les fenêtres étroites. Vérifier les performances des paquets JS signalés par Vite.
2. Fiabiliser les imports en lot et la lecture hors ligne, l’OCR, l’indexation des pages, la correspondance avec la pagination papier, la classification et les outils d’édition, de dessin et de mathématiques restants. Vérifier la fidélité des exports et LibreOfficeKit/UNO sur ARM64.
3. Développer les connecteurs CLI officiels et le contrôle des permissions. Ajouter les outils MCP manquants, les tâches persistantes, la reprise, les transmissions, les verrous et le journal. Aucune donnée personnelle sans accord.
4. Mettre en œuvre la mémoire, le graphe sémantique, le profil pédagogique modifiable, l’assistant avec citations, le navigateur isolé, le Studio enrichi, le planning et les notifications.
5. Conserver la portée intégrale des sections 1 à 40. Établir la matrice des 44 scénarios du §38, tester sécurité et performances M4, produire la documentation et les livrables du §39.

## Point de reprise après les essais Linux

- **Parcours natif**. Deux parcours Chromium passent sur le moteur temporaire. Refaire le parcours sur Mac avec VoiceOver et Wi-Fi coupé. Contrôler la fermeture par le Dock et le temps de démarrage. Vite signale encore des modules de plus de 500 ko.
- **Documents**. Le traitement par lot a été exercé sur 301 fichiers lisibles et un fichier absent. Poursuivre avec de gros manuels, l’indexation des pages imprimées et la validation de PaddleOCR-VL sur Apple Silicon. L’export des équations est statique.
- **IA**. L’aide guidée et les propositions de profil utilisent le routage. Comparer les résultats sur modèles réels avec consentement avant de développer la reprise et les transmissions. Les indices restent en mémoire durant la séance.
- **Documentation**. Voir [les choix ouverts](DECISIONS.md), [l’architecture](ARCHITECTURE.md), [le guide](docs/guide.md) et [l’inventaire initial des licences](docs/licences.md). Les scénarios absents ne sont pas déduits des autres directives.
