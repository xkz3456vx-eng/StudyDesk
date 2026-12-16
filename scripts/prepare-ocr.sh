#!/bin/bash
# Préparation facultative. Aucune page de la bibliothèque n’est utilisée ici.
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
root="$HOME/.studydesk/ocr-v1.8"
python="${PYTHON:-python3}"
"$python" -c 'import sys; sys.exit(0 if (3,10) <= sys.version_info[:2] <= (3,12) else "Utilisez Python 3.10, 3.11 ou 3.12 pour PaddleOCR-VL.")'
"$python" -m venv "$root/venv"
exe="$root/venv/bin/python"
"$exe" -m pip install --disable-pip-version-check "paddlepaddle==3.3.1" "paddleocr[doc-parser]==3.8.0" "paddlex==3.8.0"
HF_HUB_DISABLE_IMPLICIT_TOKEN=1 HF_HUB_DISABLE_TELEMETRY=1 PADDLE_PDX_CACHE_HOME="$root/cache" "$exe" -I -B src-tauri/src/paddle_ocr.py --prepare
echo 'PaddleOCR-VL est prêt pour les analyses locales.'
