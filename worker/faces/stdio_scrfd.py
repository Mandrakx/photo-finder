"""Détection CPU avec les graphes SCRFD à cinq repères et deux ancres par cellule."""

import hashlib
import sys
from pathlib import Path

from core.inference import ItemFailure
from core.preview import read_preview, receive_preview
from core.stdio import serve
from faces.stdio_detector import add_face_quality, normalized_faces


SIZE = 640
STRIDES = (8, 16, 32)
SCORE_THRESHOLD = 0.5
NMS_THRESHOLD = 0.4


def prepare_input(image):
    import cv2
    import numpy as np

    width, height = image.size
    longest = max(width, height)
    resized = (max(1, width * SIZE // longest), max(1, height * SIZE // longest))
    canvas = np.zeros((SIZE, SIZE, 3), dtype=np.uint8)
    canvas[:resized[1], :resized[0]] = cv2.resize(np.asarray(image), resized)
    blob = cv2.dnn.blobFromImage(canvas, 1 / 128, mean=(127.5,) * 3)
    return blob, np.array(resized) / image.size


def decode(outputs, scale, size):
    import cv2
    import numpy as np

    # Les noms et l'ordre des sorties dépendent de l'export ONNX.
    heads = {}
    for output in outputs:
        if output.ndim == 3 and output.shape[0] == 1:
            output = output[0]
        if output.ndim != 2 or output.shape in heads or not np.isfinite(output).all():
            raise ValueError("Sortie SCRFD invalide.")
        heads[output.shape] = output

    rows = []
    for stride in STRIDES:
        cells = SIZE // stride
        count = cells * cells * 2
        scores = heads.pop((count, 1))[:, 0]
        boxes = heads.pop((count, 4))
        landmarks = heads.pop((count, 10))
        for index in np.flatnonzero(scores >= SCORE_THRESHOLD):
            y, x = divmod(int(index) // 2, cells)
            center = np.array((x, y)) * stride
            left_top = (center - boxes[index, :2] * stride) / scale
            right_bottom = (center + boxes[index, 2:] * stride) / scale
            points = (center + landmarks[index].reshape(5, 2) * stride) / scale
            rows.append([*left_top, *(right_bottom - left_top), *points.flat, scores[index]])
    if heads:
        raise ValueError("Têtes SCRFD inattendues.")

    faces = normalized_faces(rows, *size)
    boxes = [[face[k] for k in ("x", "y", "width", "height")] for face in faces]
    # NMSBoxes utilise un seuil de score strict. Les candidats sont déjà filtrés.
    keep = cv2.dnn.NMSBoxes(boxes, [face["score"] for face in faces], 0.0, NMS_THRESHOLD)
    return [faces[index] for index in keep]


class ScrfdDetector:
    devices = ("cpu",)

    def __init__(self, path, token, image):
        import cv2
        import numpy as np

        weights = path.read_bytes()
        self.models = (("scrfd", hashlib.sha256(weights).hexdigest()),)
        self.net = cv2.dnn.readNetFromONNX(np.frombuffer(weights, np.uint8))
        self.net.setPreferableBackend(cv2.dnn.DNN_BACKEND_OPENCV)
        self.net.setPreferableTarget(cv2.dnn.DNN_TARGET_CPU)
        blob, self.scale = prepare_input(image)
        self.net.setInput(blob)
        self.token = token
        self.size = image.size
        self.pixels = cv2.cvtColor(np.asarray(image), cv2.COLOR_RGB2BGR)

    def batch_limit(self, model, model_version):
        return 1

    def infer_batch(self, model, model_version, items):
        (item,) = items
        if item.input_ref != self.token:
            return {item.item_id: ItemFailure.INVALID}
        outputs = self.net.forward(self.net.getUnconnectedOutLayersNames())
        faces = decode(outputs, self.scale, self.size)
        add_face_quality(faces, self.pixels)
        return {item.item_id: {"faces": faces}}


def serve_preview(token, size):
    source = sys.stdin.buffer
    try:
        model = Path(__file__).resolve().parents[2] / "scrfd" / "model.onnx"
        with read_preview(receive_preview(source, size)) as image:
            backend = ScrfdDetector(model, token, image)
    except Exception:
        print("Impossible d'initialiser SCRFD sur l'aperçu.", file=sys.stderr)
        return 2
    return serve(source, sys.stdout.buffer, sys.stderr, backend=backend)
