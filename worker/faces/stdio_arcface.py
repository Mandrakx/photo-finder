"""Encodage ArcFace CPU pour les modèles ONNX prenant un RGB 112 × 112 dans [-1, 1]."""

import hashlib
import sys
from pathlib import Path

from core.inference import ItemFailure
from core.preview import read_preview, receive_preview
from core.stdio import serve
from faces.stdio_encoder import read_regions


ALIGNMENT = "arcface-112-rgb-similarity-v1"
# Œil droit, œil gauche, nez, commissures droite et gauche du sujet.
TEMPLATE = ((38.2946, 51.6963), (73.5318, 51.5014), (56.0252, 71.7366),
            (41.5493, 92.3655), (70.7299, 92.2041))


def aligned_rgb(pixels, points):
    import cv2
    import numpy as np

    points = np.asarray(points)
    if points.shape != (5, 2) or points.dtype.kind not in "iuf" or not np.isfinite(points).all():
        raise ValueError("Cinq repères numériques sont nécessaires.")
    source = points * pixels.shape[1::-1]
    target = np.asarray(TEMPLATE)
    # Ajuster une similitude directe sur les cinq points, sans réflexion.
    centered = source - source.mean(axis=0)
    energy = np.sum(centered ** 2)
    if energy == 0:
        raise ValueError("Repères confondus.")
    x, y = centered.T
    u, v = (target - target.mean(axis=0)).T
    a = (x @ u + y @ v) / energy
    b = (x @ v - y @ u) / energy
    linear = np.array([[a, -b], [b, a]])
    if not np.isfinite(linear).all() or a * a + b * b == 0:
        raise ValueError("Alignement indéterminé.")
    offset = target.mean(axis=0) - linear @ source.mean(axis=0)
    return cv2.warpAffine(pixels, np.column_stack((linear, offset)), (112, 112))


class ArcFaceEncoder:
    devices = ("cpu",)

    def __init__(self, path, token, image, regions):
        import cv2
        import numpy as np

        weights = path.read_bytes()
        self.digest = hashlib.sha256(weights).hexdigest()
        self.models = (("arcface", self.digest),)
        self.net = cv2.dnn.readNetFromONNX(np.frombuffer(weights, np.uint8))
        self.net.setPreferableBackend(cv2.dnn.DNN_BACKEND_OPENCV)
        self.net.setPreferableTarget(cv2.dnn.DNN_TARGET_CPU)
        self.pixels = np.asarray(image)
        self.token = token
        self.regions = regions

    def batch_limit(self, model, model_version):
        return 1

    def infer_batch(self, model, model_version, items):
        import cv2
        import numpy as np

        (item,) = items
        if item.input_ref != self.token or item.item_id not in self.regions:
            return {item.item_id: ItemFailure.INVALID}
        try:
            crop = aligned_rgb(self.pixels, self.regions[item.item_id])
        except ValueError:
            return {item.item_id: ItemFailure.INVALID}
        self.net.setInput(cv2.dnn.blobFromImage(crop, 1 / 127.5, mean=(127.5,) * 3))
        vector = self.net.forward()
        if vector.shape != (1, 512) or not np.isfinite(vector).all() or not vector.any():
            return {item.item_id: ItemFailure.INTERNAL}
        return {item.item_id: {"embedding": vector[0].tolist(), "weights_sha256": self.digest,
                               "alignment_version": ALIGNMENT}}


def serve_preview(token, size):
    source = sys.stdin.buffer
    try:
        model = Path(__file__).resolve().parents[2] / "arcface" / "model.onnx"
        with read_preview(receive_preview(source, size)) as image:
            backend = ArcFaceEncoder(model, token, image, read_regions(source))
    except Exception:
        print("Impossible d'initialiser ArcFace sur les cadres de l'aperçu.", file=sys.stderr)
        return 2
    return serve(source, sys.stdout.buffer, sys.stderr, backend=backend)
