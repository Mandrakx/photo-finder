"""Effet de la commissure gauche sur le recadrage OpenCV du témoin U03-C."""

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
from faces.qualify_landmarks import CENTER, POINTS
from faces.qualify_resolution import SAMPLES, manifest
from faces.stdio_detector import LANDMARKS, PreviewDetector


def measure(portrait, size, model):
    preview = portrait.rotate(20, Image.Resampling.BICUBIC, center=CENTER)
    preview = preview.resize((size, size), Image.Resampling.LANCZOS)
    detector = PreviewDetector(model, "preview", preview)
    _, rows = detector.detector.detect(detector.pixels)
    if rows is None or len(rows) != 1:
        raise ValueError("Un seul visage attendu sur le témoin U03-C")

    observed = rows[0]
    corrected = observed.copy()
    rotation = cv2.getRotationMatrix2D(CENTER, 20, 1)
    corner = rotation @ (*POINTS["left_mouth"], 1)
    offset = 4 + 2 * LANDMARKS.index("left_mouth")
    corrected[offset:offset + 2] = corner * size / portrait.width

    # alignCrop utilise seulement les cinq repères. Le constructeur exige
    # un réseau OpenCV valide ; aucune inférence d’empreinte n’est appelée.
    aligner = cv2.FaceRecognizerSF.create(str(model), "")
    crops = [aligner.alignCrop(detector.pixels, row) for row in (observed, corrected)]
    if any(crop.shape != (112, 112, 3) for crop in crops):
        raise ValueError("Dimensions du recadrage inattendues")

    # Appliquer le même recadrage aux coordonnées source mesure directement
    # le déplacement du point échantillonné à chaque pixel de sortie.
    y, x = np.indices((size, size), dtype=np.float32)
    coordinates = np.dstack((x, y, np.ones_like(x)))
    maps = [aligner.alignCrop(coordinates, row) for row in (observed, corrected)]
    if any(np.any(grid[:, :, 2] != 1) for grid in maps):
        raise ValueError("Le recadrage déborde de l’aperçu")
    shift = np.linalg.norm(maps[0][:, :, :2] - maps[1][:, :, :2], axis=2)
    return dict(preview_px=size, corner_shift_px=round(float(np.linalg.norm(
        corrected[offset:offset + 2] - observed[offset:offset + 2])), 2),
        median_sampling_shift_px=round(float(np.median(shift)), 2),
        max_sampling_shift_px=round(float(shift.max()), 2),
        mean_channel_change_0_255=round(float(cv2.absdiff(*crops).mean()), 2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("model", type=Path)
    args = parser.parse_args()
    before = manifest(args.samples)
    data = (args.samples / "astronaut.png").read_bytes()
    if hashlib.sha256(data).hexdigest() != SAMPLES["astronaut.png"]:
        raise ValueError("Copie différente de celle annotée")
    with Image.open(BytesIO(data)) as portrait:
        for size in (384, 512):
            result = measure(portrait, size, args.model)
            if manifest(args.samples) != before:
                raise RuntimeError("Manifeste des copies modifié")
            print(json.dumps(result))


if __name__ == "__main__":
    main()
