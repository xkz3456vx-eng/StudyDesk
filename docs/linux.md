# Vérification Linux dans le cloud

La machine de développement utilise Debian 13 amd64. Les scripts ci-dessous préparent le moteur WebKitGTK pour exécuter des tests Linux. La validation de WKWebView, de la distribution macOS et des performances Apple Silicon reste à faire sur Mac.

## Bibliothèques

Depuis `/workspace/StudyDesk`, avec le compilateur C, pkg-config et Bubblewrap fournis sur la machine, exécuter les commandes suivantes.

```bash
bash scripts/install-office.sh
bash scripts/install-webkit.sh
source scripts/gtk-env.sh
pkg-config --modversion gtk+-3.0 webkit2gtk-4.1
scripts/check-gtk.sh
```

Le premier script fournit aussi Xvfb. Le second télécharge les paquets Debian dans un dossier temporaire, vérifie la signature de l’index et les empreintes des paquets, puis extrait les fichiers dans `/workspace/.studydesk-tools/gtk`. Il adapte les chemins des fichiers pkg-config et les liens vers les bibliothèques système. Il n’écrit rien dans `/usr`. Recharger `gtk-env.sh` dans chaque nouveau shell avant de compiler le binaire graphique. Le test compile une petite vue WebKitGTK, charge une page hors ligne et attend que son JavaScript produise le titre attendu.

## Lancement

Après compilation de l’application avec la fonctionnalité Cargo `desktop`, lancer le binaire depuis le dépôt.

```bash
scripts/run-gtk.sh src-tauri/target/debug/studydesk
```

Le lanceur expose les assistants WebKitGTK à leur emplacement Debian grâce à une superposition privée en lecture seule. La création de cet espace de montage requiert l’accès aux espaces de noms Linux. Dans le cloud, les commandes de lancement et de test graphique peuvent nécessiter une autorisation distincte pour Bubblewrap. Les bibliothèques s’installent sans sudo. Si aucun écran X11 n’est disponible, Xvfb fournit un écran invisible.

Les données persistent sous `/workspace/.studydesk-tools/gtk-state/.local/share`. Le lanceur redéfinit aussi le dossier personnel, les caches et la configuration pour isoler cette exécution de développement. Les fichiers d’authentification du compte habituel ne sont donc pas recherchés dans son dossier personnel. Les écritures dans cette vue sont limitées au dossier personnel dédié et à `/tmp`. Pour répéter un test avec une bibliothèque vide sans toucher aux données précédentes, conserver le même chemin pour les lancements de ce test.

```bash
test_home=$(mktemp -d)
STUDYDESK_GTK_HOME="$test_home" scripts/run-gtk.sh src-tauri/target/debug/studydesk
```

## Résultats

La compilation C et le test JavaScript local ont réussi sous Xvfb avec GTK 3.24.49 et WebKitGTK 2.52.6. Ces contrôles valident le moteur Linux indépendamment des tests de l’application.

## Contrôle du moteur dans le binaire Tauri

Après les préparatifs ci-dessus, compiler les deux exécutables et lancer le contrôle sans ouvrir de fenêtre.

```bash
export STUDYDESK_OFFICE_DIR=/workspace/.studydesk-tools/lo/usr/lib/libreoffice/program
cargo build --manifest-path src-tauri/Cargo.toml --locked
src-tauri/target/debug/studydesk --check-writer
```

Le binaire principal dépend de WebKitGTK. Son voisin `studydesk-writer` charge uniquement les bibliothèques nécessaires à LibreOfficeKit. Une compilation sans la fonctionnalité desktop remplace le binaire de développement. Recompiler avant de lancer le bureau.
