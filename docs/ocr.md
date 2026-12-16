# Lire une page papier avec PaddleOCR-VL

## Préparer le moteur local

L’OCR est facultatif. Pour cette version de développement, le .pkg ne contient ni Python ni les poids. Utiliser Python 3.10 à 3.12 en ARM64 sur Mac. Prévoir plusieurs Go libres et une connexion lors de la première préparation. Depuis le dépôt, avec le compte qui lancera StudyDesk, exécuter une fois la commande suivante.

```bash
npm run ocr:prepare
```

Si le Python par défaut ne convient pas, utiliser par exemple `PYTHON=python3.12 npm run ocr:prepare`. Le script installe un environnement isolé dans `~/.studydesk/ocr-v1.8`. Il utilise PaddlePaddle 3.3.1, PaddleOCR et PaddleX 3.8.0, le détecteur PP-DocLayoutV4 et PaddleOCR-VL-1.8. La préparation télécharge les modèles publics sans ouvrir la bibliothèque. Le script contrôle ensuite leur chargement à partir du cache. Si le téléchargement échoue, vérifier l’accès aux hébergeurs officiels avant de relancer la commande. Ce dossier appartient au compte local et reste hors des sauvegardes StudyDesk.

## Transcrire une page

1. Importer une photo JPEG ou PNG ou un PDF scanné. Pour une photo HEIC, l’exporter au préalable en JPEG. Ouvrir la ressource et sélectionner la page. Pour un PDF, la copie doit être autorisée.
2. Choisir **Reconnaître le texte**. Vérifier le cadrage et utiliser **Pivoter de 90°** si nécessaire. Fermer à ce stade ne déclenche aucune analyse.
3. Choisir **Autoriser l’analyse locale de cette page**. L’autorisation s’applique à l’image affichée, une seule fois. La première lecture peut prendre plusieurs minutes.
4. Comparer le résultat à l’original, corriger la transcription puis choisir **Créer une note privée**. La note est indexée par la recherche locale et conserve le lien vers la page d’origine. Fermer la fenêtre sans enregistrer abandonne le résultat. Pendant un calcul, fermer la fenêtre laisse le traitement local se terminer sans enregistrer la réponse.
5. Pour une autre page, revenir à la ressource et recommencer. Il n’y a pas d’analyse automatique à l’import.

## Données et limites

Le lecteur produit un JPEG de 2 400 pixels au maximum sur son grand côté, sans le nom du fichier, les métadonnées EXIF ou les autres pages. Le calcul se fait sur CPU. Rust valide le consentement, le modèle et les dimensions avant de lancer le processus local. La page et le résultat transitent par des fichiers temporaires anonymes. Le processus reçoit des chemins de modèles locaux, un dossier de travail éphémère et un environnement réduit. StudyDesk ne lance aucun serveur OCR, n’utilise aucune clé et n’essaie aucun service distant en cas d’erreur. Les réglages hors ligne ne constituent pas une isolation réseau du système. Tester réseau coupé avant un usage sensible.

Une seule page à la fois, délai maximal de cinq minutes. La reconnaissance peut confondre des mots, des signes et des nombres. Les tableaux deviennent du texte et les formules une transcription simplifiée. Les images du document restent dans l’original. La reconnaissance de l’écriture manuscrite, des tableaux complexes, des pages déformées et des formules reste à évaluer.

## Essais

Après `npm run build` et `npm test`, lancer `node --test test/ocr.browser.cjs` avec Chromium. Pour le parcours PDF sous Linux, définir également `STUDYDESK_OFFICE_DIR` comme indiqué dans [la documentation de Writer](office.md). Le parcours photo utilise un fournisseur de test. Le parcours PDF vérifie le refus réel du moteur en l’absence de modèles.

Pour le test de reconnaissance réelle après préparation, utiliser la commande ci-dessous. Définir `CHROMIUM` avec le chemin de l’exécutable Chromium ou Chrome si nécessaire. Le test utilise une image générée portant « Bonjour StudyDesk » et une bibliothèque temporaire.

```bash
STUDYDESK_TEST_OCR=1 node --test --test-name-pattern 'PaddleOCR-VL réel' test/ocr.browser.cjs
```

Références officielles — [Apple Silicon](https://github.com/PaddlePaddle/PaddleOCR/blob/main/docs/version3.x/pipeline_usage/PaddleOCR-VL-Apple-Silicon.en.md), [API de traitement des pages](https://github.com/PaddlePaddle/PaddleOCR/blob/main/docs/version3.x/pipeline_usage/PaddleOCR-VL.en.md).
