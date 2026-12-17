# Distribution par paquet Apple

Sur Apple Silicon, exécuter `npm ci`, `npm run build`, `npm test` puis `npm run installer`. Les outils Apple `pkgbuild` et `productbuild` produisent `release/StudyDesk-AI-0.1.1.pkg` avec Writer dans l’application. Le paquet cible `/Applications`.

La branche `sujet/ecole-validation` installe la préversion 3 après contrôle de son empreinte puis la préversion 4. Elle vérifie la version installée, la persistance du modèle et de l’effort par tâche dans une bibliothèque temporaire, le reçu du paquet, la signature locale de l’application, l’architecture des deux exécutables et les conversions Writer. Une tâche séparée compare l’empreinte SHA-256 avant de joindre le paquet au tag `v0.1.1-mac-preview.4`. La préversion ne comporte ni signature Developer ID ni notarisation. Vérifier le téléchargement, Gatekeeper, la première ouverture et la mise à jour sur un Mac de test. Une distribution signée exige aussi un certificat Developer ID Installer pour le paquet.

# Distribution par image disque

La fabrication du DMG s’effectue sur un Mac Apple Silicon. Le .app doit déjà contenir Writer au moment de créer l’image. Le processus vérifie la copie après éjection pour détecter les dépendances qui resteraient sur le volume monté.

## Image de test

Depuis une copie propre, avec Node 24, Rust stable et les outils de développement Apple, lancer les commandes suivantes.

```bash
npm ci
npm run build
npm test
npm run dmg
```

Sans identité et profil, le résultat est `release/StudyDesk-AI-<version>-arm64-test.dmg`. Le travail GitHub Actions de la branche `sujet/image-disque-mac` utilise ce mode. Il conserve le résultat pour vérification pendant sept jours si la compilation réussit. La signature ad hoc de l’application ne garantit pas son ouverture par Gatekeeper. Ne pas présenter cette image comme une version validée pour le public.

## Signature et notarisation

Le Mac de distribution doit disposer d’un certificat **Developer ID Application** avec sa clé privée et d’un profil `notarytool` dans le Trousseau. Renseigner uniquement les noms de ces entrées dans `STUDYDESK_SIGNING_IDENTITY` et `STUDYDESK_NOTARY_PROFILE` lors de la commande `npm run dmg`. Ne placer aucune clé ni aucun mot de passe dans le dépôt, les variables ou les journaux.

Le script signe le processus Writer et l’application avec l’exécution renforcée et un horodatage. La copie de LibreOffice conserve sa signature d’origine. Vérifier la compatibilité des bibliothèques imbriquées avec la validation du code sur Mac. Si Writer échoue, interrompre la livraison. Le script signe ensuite l’image, la soumet à Apple, lui agrafe le ticket de notarisation et vérifie Gatekeeper pour l’image et l’application copiée. Un contrôle en échec interrompt la fabrication.

## Avant publication

1. Vérifier le fichier final `release/StudyDesk-AI-<version>-arm64.dmg` et son empreinte SHA-256. Vérifier aussi les notices et obligations de redistribution de LibreOffice.
2. Sur un autre Mac, tester le téléchargement avec Safari, le montage par double clic, le glisser-déposer dans Applications, l’éjection et le premier lancement avec Gatekeeper actif. Utiliser un compte macOS de test et une bibliothèque temporaire.
3. Vérifier Writer hors ligne, l’accès au Trousseau et la conservation des données après mise à jour. Les modèles PaddleOCR-VL restent facultatifs.
4. Joindre le DMG validé directement à la version GitHub. Les archives de code source générées par GitHub sont destinées au développement.

## Préversion GitHub pour les essais

La branche `sujet/publication-dmg` déclenche une publication unique sous le tag `v0.1.0-mac-preview.2`. Après les contrôles du Mac, une tâche séparée vérifie l’empreinte SHA-256 et joint directement le fichier `StudyDesk-AI-0.1.0-arm64-test.dmg` à la préversion du commit compilé. Elle ne modifie ni la préversion précédente ni `main`. Seule cette tâche peut écrire dans le dépôt. Le lien dans les notes de version vise le DMG brut.

Si GitHub bloque le démarrage du Mac, corriger la facturation puis relancer le workflow de **cette branche** dans Actions. Le workflow de `sujet/image-disque-mac` conserve uniquement un artefact temporaire. Une fois la préversion publiée, vérifier le téléchargement depuis Releases et comparer `shasum -a 256` aux notes. Cette image de test ne bénéficie ni de la signature Developer ID ni de la notarisation.
