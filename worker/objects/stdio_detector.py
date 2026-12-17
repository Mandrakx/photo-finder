"""Détecteur local sur des aperçus JPEG préparés par le moteur."""

import sys
from pathlib import Path

from core.inference import ItemFailure
from core.stdio import serve
from .evaluation_native import REVISION, open_detector


class PreparedDetector:
    models = (("rt-detr-r50vd", REVISION),)

    def __init__(self, images, infer, provider, *, raw_detections):
        self.images = images
        self.infer = infer
        self.devices = (provider,)
        self.raw_detections = raw_detections

    def batch_limit(self, model, model_version):
        return 1

    def infer_batch(self, model, model_version, items):
        (item,) = items
        if item.input_ref not in self.images:
            return {item.item_id: ItemFailure.INVALID}
        image = self.images[item.input_ref]
        detections = self.infer(image)
        if self.raw_detections:
            return {item.item_id: {"detections": detections}}

        from .regions import normalized_regions

        return {item.item_id: {"regions": normalized_regions(detections, image.width, image.height)}}


def serve_prepared(tokens, *, raw_detections=False):
    runtime = Path(__file__).resolve().parents[2]
    expected_labels = None
    if not raw_detections:
        from .labels_fr import SLUGS

        expected_labels = {str(class_id): slug for class_id, slug in enumerate(SLUGS)}
    with open_detector(runtime, expected_labels=expected_labels) as (infer, metadata):
        from PIL import Image

        # Le jeton de démarrage est un UUID canonique validé par le point d'entrée.
        # Aucun champ reçu dans une requête ne sert à ouvrir un fichier.
        images = {}
        for token in tokens:
            with Image.open(runtime / "prepared" / (token + ".jpg"), formats=["JPEG"]) as preview:
                if max(preview.size) > 1600:
                    raise ValueError("Aperçu hors limites.")
                images[token] = preview.convert("RGB")
        backend = PreparedDetector(images, infer, metadata["providers"][0], raw_detections=raw_detections)
        return serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr, backend=backend)
