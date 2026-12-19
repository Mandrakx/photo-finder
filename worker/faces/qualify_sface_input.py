"""Vérifie sur le portrait U03-C le passage des repères YuNet aux entrées SFace."""

import argparse
import hashlib
import json
import sys
from io import BytesIO
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from core.inference import BatchInput
from faces.qualify_landmarks import CENTER, POINTS
from faces.qualify_resolution import SAMPLES, manifest
from faces.stdio_detector import LANDMARKS, MODEL_ID, MODEL_VERSION, PreviewDetector


def measure(portrait, angle, size, yunet, sface):
    oriented = portrait.rotate(angle, Image.Resampling.BICUBIC, center=CENTER)
    preview = oriented.resize((size, size), Image.Resampling.LANCZOS)
    detector = PreviewDetector(yunet, "preview", preview)
    result = detector.infer_batch(MODEL_ID, MODEL_VERSION, [BatchInput("face", "preview", None)])
    face, = result["face"]["faces"]
    # alignCrop lit les cinq points dans les colonnes 4 à 13 de la ligne YuNet.
    row = np.zeros(15, dtype=np.float32)
    points = face["landmarks"]
    row[4:14] = [points[name][axis] * extent for name in LANDMARKS
                 for axis, extent in zip(("x", "y"), oriented.size)]
    pixels = cv2.cvtColor(np.asarray(oriented), cv2.COLOR_RGB2BGR)
    crop = sface.alignCrop(pixels, row)
    if crop.shape != (112, 112, 3) or crop.dtype != np.uint8:
        raise ValueError("Format du recadrage incompatible avec SFace")
    feature = sface.feature(crop)
    if feature.shape != (1, 128) or not np.isfinite(feature).all() or np.linalg.norm(feature) == 0:
        raise ValueError("Empreinte SFace inexploitable")

    rotation = cv2.getRotationMatrix2D(CENTER, angle, 1)
    reference = row.copy()
    reference[4:14] = np.concatenate([rotation @ (*POINTS[name], 1) for name in LANDMARKS])
    # Mesurer le décalage d'échantillonnage par rapport au crop des cinq annotations.
    y, x = np.indices(pixels.shape[:2], dtype=np.float32)
    grid = np.dstack((x, y, np.ones_like(x)))
    measured, expected = (sface.alignCrop(grid, landmarks) for landmarks in (row, reference))
    if np.any(measured[:, :, 2] != 1) or np.any(expected[:, :, 2] != 1):
        raise ValueError("Recadrage hors du portrait")
    shift = np.linalg.norm(measured[:, :, :2] - expected[:, :, :2], axis=2)
    return dict(angle=angle, preview_px=size, feature_dimensions=feature.size,
                median_source_shift_px=round(float(np.median(shift)), 2),
                max_source_shift_px=round(float(shift.max()), 2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("samples", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    registry = Path(__file__).resolve().parents[2] / "crates/models/registry.json"
    model = next(m for m in json.loads(registry.read_text()) if m["model"] == "sface" and m["version"] == "2021dec")
    if hashlib.sha256(args.sface.read_bytes()).hexdigest() != model["sha256"]:
        raise ValueError("Poids SFace différents du registre")
    recognizer = cv2.FaceRecognizerSF.create(str(args.sface), "")
    before = manifest(args.samples)
    data = (args.samples / "astronaut.png").read_bytes()
    if hashlib.sha256(data).hexdigest() != SAMPLES["astronaut.png"]:
        raise ValueError("Copie différente du portrait annoté")
    with Image.open(BytesIO(data)) as portrait:
        for angle in (0, 20):
            for size in (384, 512):
                print(json.dumps(measure(portrait, angle, size, args.yunet, recognizer)))
    if before != manifest(args.samples):
        raise RuntimeError("Manifeste des copies modifié")


if __name__ == "__main__":
    main()
