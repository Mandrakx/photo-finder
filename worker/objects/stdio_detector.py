"""Qualification explicite du détecteur sur des aperçus JPEG préparés par le moteur."""

import sys
from pathlib import Path

from core.inference import ItemFailure
from core.stdio import serve
from .evaluation_native import REVISION, open_detector


class PreparedDetector:
    models = (("rt-detr-r50vd", REVISION),)

    def __init__(self, images, infer, provider):
        self.images = images
        self.infer = infer
        self.devices = (provider,)

    def batch_limit(self, model, model_version):
        return 1

    def infer_batch(self, model, model_version, items):
        (item,) = items
        if item.input_ref not in self.images:
            return {item.item_id: ItemFailure.INVALID}
        return {item.item_id: {"detections": self.infer(self.images[item.input_ref])}}


def serve_prepared(tokens):
    runtime = Path(__file__).resolve().parents[2]
    with open_detector(runtime) as (infer, metadata):
        from PIL import Image

        # Le jeton de démarrage est un UUID canonique validé par le point d'entrée.
        # Aucun champ reçu dans une requête ne sert à ouvrir un fichier.
        images = {}
        for token in tokens:
            with Image.open(runtime / "prepared" / (token + ".jpg"), formats=["JPEG"]) as preview:
                if max(preview.size) > 1600:
                    raise ValueError("Aperçu hors limites.")
                images[token] = preview.convert("RGB")
        backend = PreparedDetector(images, infer, metadata["providers"][0])
        return serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr, backend=backend)
