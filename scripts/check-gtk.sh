#!/bin/bash
# Test isolé du chargement d'une page locale et de l'exécution de JavaScript.
set -euo pipefail
cd "$(dirname "$0")"
source gtk-env.sh
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cat > "$tmp/check.c" <<'C'
#include <webkit2/webkit2.h>
#include <string.h>
static void title_changed(GObject *view, GParamSpec *prop, gpointer data) {
  const char *title = webkit_web_view_get_title(WEBKIT_WEB_VIEW(view));
  if (title && !strcmp(title, "StudyDesk")) gtk_main_quit();
}
int main(int argc, char **argv) {
  gtk_init(&argc, &argv);
  GtkWidget *view = webkit_web_view_new();
  g_signal_connect(view, "notify::title", G_CALLBACK(title_changed), NULL);
  webkit_web_view_load_html(WEBKIT_WEB_VIEW(view),
    "<!doctype html><script>document.title = 'Study' + 'Desk'</script>", NULL);
  gtk_main();
  puts("WebKitGTK — JavaScript local validé.");
  return 0;
}
C
gcc "$tmp/check.c" $(pkg-config --cflags --libs webkit2gtk-4.1) -o "$tmp/check"
STUDYDESK_GTK_HOME="$tmp" timeout 45 ./run-gtk.sh "$tmp/check"
