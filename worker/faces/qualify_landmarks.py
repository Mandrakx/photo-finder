"""Mesure des cinq repères de YuNet sur une copie de portrait annotée à vue."""

import argparse
import hashlib
import json
import sys
from io import BytesIO
from math import cos, dist, radians, sin
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.qualify_resolution import SAMPLES, manifest
from core.inference import BatchInput
from faces.stdio_detector import MODEL_ID, MODEL_VERSION, PreviewDetector


# Centres des pupilles, pointe du nez et commissures sur la copie 512 x 512.
POINTS = {
    "right_eye": (203, 101),
    "left_eye": (246, 103),
    "nose": (224, 128),
    "right_mouth": (202, 140),
    "left_mouth": (245, 140),
}
CENTER = POINTS["nose"]


def measure(portrait, angle, size, model):
    preview = portrait.rotate(angle, Image.Resampling.BICUBIC, center=CENTER)
    preview = preview.resize((size, size), Image.Resampling.LANCZOS)
    detector = PreviewDetector(model, "preview", preview)
    item = BatchInput("portrait", "preview", None)
    faces = detector.infer_batch(MODEL_ID, MODEL_VERSION, [item])["portrait"]["faces"]
    if len(faces) != 1:
        raise ValueError(f"{angle}°, {size} px : {len(faces)} visages au lieu d’un")

    # Rotation dans un repère image (y croissant vers le bas).
    c, s = cos(radians(angle)), sin(radians(angle))
    errors = {}
    for name, (x, y) in POINTS.items():
        dx, dy = x - CENTER[0], y - CENTER[1]
        expected = (CENTER[0] + c * dx + s * dy, CENTER[1] - s * dx + c * dy)
        point = faces[0]["landmarks"][name]
        observed = (point["x"] * portrait.width, point["y"] * portrait.height)
        errors[name] = dist(expected, observed) * size / portrait.width
    eye_distance = dist(POINTS["left_eye"], POINTS["right_eye"]) * size / portrait.width
    return errors, max(errors.values()) / eye_distance


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("model", type=Path)
    args = parser.parse_args()
    before = manifest(args.samples)
    data = (args.samples / "astronaut.png").read_bytes()
    if hashlib.sha256(data).hexdigest() != SAMPLES["astronaut.png"]:
        raise ValueError("Copie différente de celle annotée")
    outside_tolerance = []
    with Image.open(BytesIO(data)) as portrait:
        for angle in (0, 20):
            for size in (384, 512):
                errors, relative = measure(portrait, angle, size, args.model)
                print(json.dumps(dict(angle=angle, size=size, errors_px={
                    name: round(error, 2) for name, error in errors.items()
                }, max_interocular_pct=round(100 * relative, 2))))
                if manifest(args.samples) != before:
                    raise RuntimeError("Manifeste des copies modifié")
                # Tolérance de cette recette sur annotations manuelles uniquement.
                if relative > 0.20:
                    outside_tolerance.append((angle, size))
    if outside_tolerance:
        raise SystemExit(f"Écart supérieur à 20 % de la distance entre pupilles (angle, px) : {outside_tolerance}")


if __name__ == "__main__":
    main()
