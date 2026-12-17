"""Détecteur local sur des aperçus JPEG préparés par le moteur."""

import sys
from pathlib import Path

from core.inference import ItemFailure
from core.preview import read_preview, receive_preview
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


def _serve(runtime, sources, *, raw_detections):
    expected_labels = None
    if not raw_detections:
        from .labels_fr import SLUGS

        expected_labels = {str(class_id): slug for class_id, slug in enumerate(SLUGS)}
    with open_detector(runtime, expected_labels=expected_labels) as (infer, metadata):
        images = {token: read_preview(source) for token, source in sources.items()}
        backend = PreparedDetector(images, infer, metadata["providers"][0], raw_detections=raw_detections)
        return serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr, backend=backend)


def serve_prepared(tokens, *, raw_detections=False):
    runtime = Path(__file__).resolve().parents[2]
    # Les jetons sont des UUID validés par le point d'entrée.
    sources = {token: runtime / "prepared" / (token + ".jpg") for token in tokens}
    return _serve(runtime, sources, raw_detections=raw_detections)


def serve_preview(token, size):
    # Le protocole JSON suit exactement les octets du JPEG sur le même flux.
    source = receive_preview(sys.stdin.buffer, size)
    runtime = Path(__file__).resolve().parents[2]
    return _serve(runtime, {token: source}, raw_detections=False)
