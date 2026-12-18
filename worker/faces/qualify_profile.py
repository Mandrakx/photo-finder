"""Mesurer les repères visibles de YuNet sur le profil du photographe."""

import argparse
import hashlib
import json
import sys
from math import dist
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from core.inference import BatchInput
from faces.qualify_resolution import iou, manifest
from faces.stdio_detector import LANDMARKS, MODEL_ID, MODEL_VERSION, PreviewDetector


# Annotations à vue dans camera.png (512 x 512), fixées avant inférence.
# L’œil et la commissure du côté gauche du sujet sont occultés.
DIGEST = "b0793d2adda0fa6ae899c03989482bff9a42d3d5690fc7e3648f2795d730c23a"
FACE = (182, 112, 256, 200)
VISIBLE = {"right_eye": (237, 147), "nose": (252, 168), "right_mouth": (231, 182)}


def measure(source, size, model):
    preview = source.resize((size, size), Image.Resampling.LANCZOS)
    detector = PreviewDetector(model, "preview", preview)
    item = BatchInput("profile", "preview", None)
    faces = detector.infer_batch(MODEL_ID, MODEL_VERSION, [item])["profile"]["faces"]
    matches = []
    for face in faces:
        x, y = face["x"] * source.width, face["y"] * source.height
        box = (x, y, x + face["width"] * source.width, y + face["height"] * source.height)
        overlap = iou(box, FACE)
        if overlap >= 0.5:
            matches.append((overlap, face))
    result = dict(size=size, missed=int(not matches), false_positives=len(faces) - int(bool(matches)),
                  visible_errors_px=None, occluded=[name for name in LANDMARKS if name not in VISIBLE])
    if matches:
        overlap, face = max(matches, key=lambda match: match[0])
        errors = {}
        for name, reference in VISIBLE.items():
            point = face["landmarks"][name]
            observed = (point["x"] * source.width, point["y"] * source.height)
            errors[name] = round(dist(reference, observed) * size / source.width, 2)
        result.update(iou=round(overlap, 3), visible_errors_px=errors)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path, help="Dossier des copies de recette")
    parser.add_argument("model", type=Path)
    args = parser.parse_args()
    before = manifest(args.samples)
    if before["camera.png"][2] != DIGEST:
        raise ValueError("Copie différente de celle annotée")
    with Image.open(args.samples / "camera.png") as image:
        source = image.convert("RGB")
    for size in (384, 512):
        result = measure(source, size, args.model)
        if manifest(args.samples) != before:
            raise RuntimeError(f"Manifeste modifié après la passe à {size} px")
        print(json.dumps(result))


if __name__ == "__main__":
    main()
