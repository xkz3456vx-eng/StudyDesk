#!/bin/bash
# À charger avec « source scripts/gtk-env.sh » dans le shell de développement.
gtk_prefix=/workspace/.studydesk-tools/gtk/usr
gtk_lib="$gtk_prefix/lib/x86_64-linux-gnu"
export PKG_CONFIG_PATH="$gtk_lib/pkgconfig:$gtk_prefix/share/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
export LD_LIBRARY_PATH="$gtk_lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export LIBRARY_PATH="$gtk_lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
export WEBKIT_INJECTED_BUNDLE_PATH="$gtk_lib/webkit2gtk-4.1/injected-bundle"
export PATH="$gtk_prefix/bin:$PATH"
unset gtk_prefix gtk_lib
