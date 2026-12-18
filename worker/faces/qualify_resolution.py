"""Mesure FAC-001 sur une composition contrôlée et un témoin sans visage."""

import argparse
import hashlib
import json
import sys
from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from core.inference import BatchInput
from core.preview import read_preview
from faces.stdio_detector import MODEL_ID, MODEL_VERSION, PreviewDetector


# Cadre annoté à vue sur astronaut.png (512 x 512), avant toute inférence.
FACE = (176, 65, 274, 180)
SAMPLES = {
    "astronaut.png": "88431cd9653ccd539741b555fb0a46b61558b301d4110412b5bc28b5e3ea6cb5",
    "rocket.jpg": "c2dd0de7c538df8d111e479619b129464d0269d0ae5fd18ca91d33a7fdfea95c",
}


def prepare(samples, copies):
    data = {}
    for name, digest in SAMPLES.items():
        data[name] = (samples / name).read_bytes()
        if hashlib.sha256(data[name]).hexdigest() != digest:
            raise ValueError(f"Copie de recette inattendue : {name}")
    (copies / "rocket.jpg").write_bytes(data["rocket.jpg"])
    group = Image.new("RGB", (1024, 512), "#686868")
    boxes = []
    with Image.open(BytesIO(data["astronaut.png"])) as portrait:
        for x, size in [(0, 512), (560, 128), (816, 64)]:
            group.paste(portrait.resize((size, size), Image.Resampling.LANCZOS), (x, 0))
            left, top, right, bottom = (v * size / 512 for v in FACE)
            boxes.append((x + left, top, x + right, bottom))
    group.save(copies / "group.jpg", quality=94)
    return {"group.jpg": boxes, "rocket.jpg": []}


def manifest(copies):
    return {p.name: (p.stat().st_size, p.stat().st_mtime_ns, hashlib.sha256(p.read_bytes()).hexdigest())
            for p in copies.iterdir()}


def iou(a, b):
    width = max(0, min(a[2], b[2]) - max(a[0], b[0]))
    height = max(0, min(a[3], b[3]) - max(a[1], b[1]))
    intersection = width * height
    area = sum((r - l) * (d - t) for l, t, r, d in (a, b))
    return intersection / (area - intersection)


def measure(path, boxes, limit, model):
    with Image.open(path) as source:
        width, height = source.size
        target = (limit, round(limit * height / width))
        stream = BytesIO()
        source.resize(target, Image.Resampling.LANCZOS).save(stream, "JPEG", quality=90)
    stream.seek(0)
    with read_preview(stream) as preview:
        detector = PreviewDetector(model, "preview", preview)
        item = BatchInput("sample", "preview", None)
        faces = detector.infer_batch(MODEL_ID, MODEL_VERSION, [item])["sample"]["faces"]

    remaining = set(range(len(boxes)))
    false_positives = 0
    for face in sorted(faces, key=lambda f: f["score"], reverse=True):
        x, y = face["x"] * width, face["y"] * height
        detected = (x, y, x + face["width"] * width, y + face["height"] * height)
        overlap, index = max(((iou(detected, boxes[i]), i) for i in remaining), default=(0, -1))
        if overlap >= 0.5:
            remaining.remove(index)
        else:
            false_positives += 1
    # Classe fixée sur la composition 1024 px, identique pour les deux passes.
    small = {i for i, box in enumerate(boxes) if box[2] - box[0] < 32}
    return dict(preview=target, expected=len(boxes), small=len(small), missed=len(remaining),
                small_missed=len(small & remaining), false_positives=false_positives)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("model", type=Path)
    args = parser.parse_args()
    with TemporaryDirectory(prefix="photo-finder-u03-") as directory:
        copies = Path(directory)
        annotations = prepare(args.samples, copies)
        before = manifest(copies)
        for limit in (512, 1024):
            for name, boxes in annotations.items():
                print(json.dumps({"image": name, **measure(copies / name, boxes, limit, args.model)}))
            if manifest(copies) != before:
                raise RuntimeError("Manifeste des copies modifié")
        print("Manifestes identiques après les deux passes.")


if __name__ == "__main__":
    main()
