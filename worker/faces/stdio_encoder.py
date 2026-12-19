"""Encodage CPU des cadres YuNet d'un aperçu JPEG déjà orienté.

Après les octets JPEG, une ligne JSON associe chaque item_id aux cinq couples
[x, y] normalisés de pending_sface_regions. Les requêtes infer suivantes
désignent ces cadres et portent le jeton de l'aperçu dans input_ref.
"""

import hashlib
import json
import sys
from pathlib import Path

from core.inference import ItemFailure
from core.preview import read_preview, receive_preview
from core.stdio import MAX_LINE_BYTES, is_token, serve, unique_fields


MODEL_SHA256 = "0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79"


def read_regions(source):
    line = source.readline(MAX_LINE_BYTES + 1)
    if len(line) > MAX_LINE_BYTES or not line.endswith(b"\n"):
        raise ValueError("Liste de cadres incomplète ou trop grande.")
    regions = json.loads(line, object_pairs_hook=unique_fields)
    if not isinstance(regions, dict) or not all(is_token(face) for face in regions):
        raise ValueError("Identifiants de cadres invalides.")
    return regions


def aligned_crop(encoder, pixels, points):
    import numpy as np

    # alignCrop lit les cinq repères à partir de la cinquième colonne YuNet.
    row = np.zeros(15, dtype=np.float32)
    row[4:14] = (points * pixels.shape[1::-1]).ravel()
    return encoder.alignCrop(pixels, row)


class PreviewEncoder:
    models = (("sface", "2021dec"),)
    devices = ("cpu",)

    def __init__(self, path, token, image, regions):
        import cv2
        import numpy as np

        with path.open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != MODEL_SHA256:
                raise ValueError("Empreinte du modèle SFace inattendue.")
        self.encoder = cv2.FaceRecognizerSF.create(
            str(path), "", cv2.dnn.DNN_BACKEND_OPENCV, cv2.dnn.DNN_TARGET_CPU,
        )
        self.pixels = cv2.cvtColor(np.asarray(image), cv2.COLOR_RGB2BGR)
        self.token = token
        self.regions = regions

    def batch_limit(self, model, model_version):
        return 1

    def infer_batch(self, model, model_version, items):
        import numpy as np

        (item,) = items
        if item.input_ref != self.token or item.item_id not in self.regions:
            return {item.item_id: ItemFailure.INVALID}
        points = np.asarray(self.regions[item.item_id])
        if points.shape != (5, 2) or points.dtype.kind not in "iuf" or not np.isfinite(points).all():
            return {item.item_id: ItemFailure.INVALID}
        crop = aligned_crop(self.encoder, self.pixels, points)
        vector = self.encoder.feature(crop)
        if vector.shape != (1, 128) or not np.isfinite(vector).all() or not vector.any():
            return {item.item_id: ItemFailure.INTERNAL}
        return {item.item_id: {"embedding": vector[0].tolist()}}


def serve_preview(token, size):
    source = sys.stdin.buffer
    try:
        with read_preview(receive_preview(source, size)) as image:
            model = Path(__file__).resolve().parents[2] / "sface" / "model.onnx"
            backend = PreviewEncoder(model, token, image, read_regions(source))
    except Exception:
        print("Impossible d'initialiser SFace sur les cadres de l'aperçu.", file=sys.stderr)
        return 2
    return serve(source, sys.stdout.buffer, sys.stderr, backend=backend)
