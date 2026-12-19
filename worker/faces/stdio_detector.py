"""Détection YuNet sur l'aperçu déjà orienté et transmis par Rust."""

import sys
from hashlib import sha256
from math import ceil, isfinite
from pathlib import Path

from core.inference import ItemFailure
from core.preview import read_preview, receive_preview
from core.stdio import serve


MODEL_ID = "yunet"
MODEL_VERSION = "2023mar"
MODEL_SIZE = 232_589
MODEL_SHA256 = "8f2383e4dd3cfbb4553ea8718107fc0423210dc964f9f4280604804ed2552fa4"
LANDMARKS = ("right_eye", "left_eye", "nose", "right_mouth", "left_mouth")


def normalized_faces(rows, width, height):
    faces = []
    if rows is None:
        return faces

    for row in rows:
        x, y, w, h, *points, score = map(float, row)
        if len(points) != 10 or not all(isfinite(value) for value in (x, y, w, h, *points, score)):
            raise ValueError("Sortie YuNet invalide.")
        if not (0 <= score <= 1 and w > 0 and h > 0):
            raise ValueError("Taille ou score YuNet invalide.")

        left, top = max(x, 0), max(y, 0)
        right, bottom = min(x + w, width), min(y + h, height)
        # Le modèle peut proposer une boîte entièrement dans le remplissage de bord.
        if right <= left or bottom <= top:
            continue

        faces.append({
            "x": left / width,
            "y": top / height,
            "width": (right - left) / width,
            "height": (bottom - top) / height,
            "score": score,
            # Garder les repères hors cadre pour l'alignement d'un visage coupé.
            "landmarks": {
                name: {"x": px / width, "y": py / height}
                for name, px, py in zip(LANDMARKS, points[::2], points[1::2], strict=True)
            },
        })
    return faces


def add_face_quality(faces, pixels):
    if not faces:
        return

    import cv2
    import numpy as np
    from PIL import Image

    # Même échelle que la calibration FAC-012, indépendamment de la résolution analysée.
    image = Image.fromarray(cv2.cvtColor(pixels, cv2.COLOR_BGR2RGB))
    width = 512
    height = max(1, round(width * image.height / image.width))
    preview = image.resize((width, height), Image.Resampling.LANCZOS)
    for face in faces:
        x, y = face["x"] * width, face["y"] * height
        w, h = face["width"] * width, face["height"] * height
        patch = preview.crop((int(x), int(y), ceil(x + w), ceil(y + h)))
        gray = patch.convert("L").resize((64, 64), Image.Resampling.BILINEAR)
        face["quality"] = {
            "min_side_px": min(w, h),
            "laplacian_variance": float(cv2.Laplacian(np.asarray(gray), cv2.CV_64F).var()),
        }


class PreviewDetector:
    models = ((MODEL_ID, MODEL_VERSION),)
    devices = ("cpu",)

    def __init__(self, path, token, image):
        with path.open("rb") as stream:
            weights = stream.read(MODEL_SIZE + 1)
        if len(weights) != MODEL_SIZE or sha256(weights).hexdigest() != MODEL_SHA256:
            raise ValueError("Empreinte du modèle YuNet inattendue.")

        import cv2
        import numpy as np

        self.token = token
        self.size = image.size
        self.pixels = cv2.cvtColor(np.asarray(image), cv2.COLOR_RGB2BGR)
        self.detector = cv2.FaceDetectorYN.create(
            "onnx", np.frombuffer(weights, dtype=np.uint8), np.empty(0, dtype=np.uint8), self.size,
            score_threshold=0.9, nms_threshold=0.3, top_k=5000,
            backend_id=cv2.dnn.DNN_BACKEND_OPENCV, target_id=cv2.dnn.DNN_TARGET_CPU,
        )

    def batch_limit(self, model, model_version):
        return 1

    def infer_batch(self, model, model_version, items):
        (item,) = items
        if item.input_ref != self.token:
            return {item.item_id: ItemFailure.INVALID}
        _, rows = self.detector.detect(self.pixels)
        faces = normalized_faces(rows, *self.size)
        add_face_quality(faces, self.pixels)
        return {item.item_id: {"faces": faces}}


def serve_preview(token, size):
    source = sys.stdin.buffer
    try:
        with read_preview(receive_preview(source, size)) as image:
            model_path = Path(__file__).resolve().parents[2] / "yunet" / "model.onnx"
            backend = PreviewDetector(model_path, token, image)
    except Exception:
        print("Impossible d'initialiser la détection YuNet sur l'aperçu.", file=sys.stderr)
        return 2
    return serve(source, sys.stdout.buffer, sys.stderr, backend=backend)
