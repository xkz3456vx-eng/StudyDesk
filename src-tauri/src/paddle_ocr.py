"""Adaptateur local de l’API officielle PaddleOCRVL 3.8, sans service HTTP."""
import json
import os
from pathlib import Path
import sys


def pipeline(prepare):
    from paddleocr import PaddleOCRVL

    cache = Path(os.environ["PADDLE_PDX_CACHE_HOME"]) / "official_models"
    models = {}
    if not prepare:
        layout = cache / "PP-DocLayoutV4"
        if not layout.is_dir():
            layout = cache / "PP-DocLayoutV4_safetensors"
        vl = cache / "PaddleOCR-VL-1.8"
        if not (layout.is_dir() and vl.is_dir()):
            raise RuntimeError("Modèles incomplets")
        models = dict(layout_detection_model_dir=str(layout), vl_rec_model_dir=str(vl))
    return PaddleOCRVL(pipeline_version="v1.8", device="cpu", use_queues=False,
                       format_block_content=False, **models)


def recognize(engine, pixels):
    pages = engine.predict(input=pixels)
    if len(pages) != 1:
        raise ValueError("Nombre de pages incorrect")
    blocks = pages[0].json["res"]["parsing_res_list"]
    return [{"kind": block["block_label"], "text": block["block_content"]}
            for block in blocks if block.get("block_content")]


def main():
    if sys.argv[1:] == ["--prepare"]:
        # Préparer sans ouvrir la bibliothèque, puis contrôler le chargement
        # par chemins locaux avant de signaler que le moteur est disponible.
        try:
            pipeline(True)
            pipeline(False)
        except Exception:
            sys.exit("Impossible de préparer PaddleOCR-VL. Vérifiez le réseau, les poids et la mémoire.")
        (Path(os.environ["PADDLE_PDX_CACHE_HOME"]) / "ready").touch()
        return
    # Réserver le flux de sortie au JSON, y compris si une bibliothèque native
    # écrit sur stdout. Le processus Rust ne conserve aucun diagnostic.
    output = os.dup(1)
    os.dup2(2, 1)
    import cv2
    import numpy as np

    engine = pipeline(False)
    pixels = cv2.imdecode(np.frombuffer(sys.stdin.buffer.read(), np.uint8), cv2.IMREAD_COLOR)
    if pixels is None:
        raise ValueError("Image illisible")
    result = recognize(engine, pixels)
    with os.fdopen(output, "w", encoding="utf-8") as stream:
        json.dump(result, stream, ensure_ascii=False)


if __name__ == "__main__":
    main()
