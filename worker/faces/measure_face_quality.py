"""Mesurer les filtres de qualité candidats sur les scènes FAC-001 de calibration."""

import argparse
import json
import sys
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces import qualify_profile as scenes
from faces.qualify_resolution import iou, manifest


SCENES = (
    (scenes.WEDDING_FILE, scenes.WEDDING_DIGEST, scenes.WEDDING_SCENE, ()),
    (scenes.BEACH_FILE, scenes.BEACH_DIGEST, scenes.BEACH_SCENE, ()),
    (scenes.TENNIS_FILE, scenes.TENNIS_DIGEST, scenes.TENNIS_SCENE, ()),
    (scenes.RECEPTION_FILE, scenes.RECEPTION_DIGEST, scenes.RECEPTION_SCENE, ()),
    (scenes.NIGHT_FILE, scenes.NIGHT_DIGEST, scenes.NIGHT_SCENE, scenes.NIGHT_IGNORE),
)


def sharpness(gray):
    return float(cv2.Laplacian(gray, cv2.CV_64F).var())


def normalized_gray(preview, x, y, w, h):
    crop = preview.crop((int(x), int(y), int(np.ceil(x + w)), int(np.ceil(y + h))))
    return np.asarray(crop.convert("L").resize((64, 64), Image.Resampling.BILINEAR))


def measure(source, model, annotations, ignored):
    remaining = dict(annotations)
    rows = []
    # Même aperçu 512 px et même ordre de score que la recette FAC-001.
    preview = source.resize((512, round(512 * source.height / source.width)), Image.Resampling.LANCZOS)
    for box, face in scenes.detections(source, 512, model, score_threshold=0.75):
        overlap, name = max(((iou(box, ref), key) for key, ref in remaining.items()), default=(0, None))
        if overlap >= 0.5:
            del remaining[name]
            kind = "annotated"
        else:
            name = None
            x, y = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2
            ambiguous = any(left <= x < right and top <= y < bottom for left, top, right, bottom in ignored)
            kind = "ignored" if ambiguous else "unmatched"

        x, y = face["x"] * preview.width, face["y"] * preview.height
        w, h = face["width"] * preview.width, face["height"] * preview.height
        gray = normalized_gray(preview, x, y, w, h)
        # Témoin apparié : ne changer que le flou, après détection et normalisation.
        blurred = cv2.GaussianBlur(gray, (0, 0), sigmaX=2)
        rows.append(dict(kind=kind, annotation=name, min_side_px=min(w, h), confidence=face["score"],
                         sharpness=sharpness(gray), blurred_sharpness=sharpness(blurred)))
    return dict(missed=list(remaining), detections=rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("copies", type=Path)
    parser.add_argument("yunet", type=Path)
    args = parser.parse_args()
    before = manifest(args.copies)
    report = {}
    try:
        for name, digest, annotations, ignored in SCENES:
            if before[name][2] != digest:
                raise ValueError(f"Copie de calibration inattendue : {name}")
            with Image.open(args.copies / name) as image:
                report[name] = measure(image.convert("RGB"), args.yunet, annotations, ignored)
    finally:
        if manifest(args.copies) != before:
            raise RuntimeError("Manifeste des copies modifié")
    matched = [row for scene in report.values() for row in scene["detections"] if row["kind"] == "annotated"]
    candidates = []
    for confidence in (0.75, 0.90):
        for side in (0, 32):
            eligible = [row for row in matched if row["confidence"] >= confidence and row["min_side_px"] >= side]
            for variance in (0, 20):
                candidates.append(dict(min_confidence=confidence, min_side_px=side, min_variance=variance,
                                       retained=sum(row["sharpness"] >= variance for row in eligible),
                                       retained_after_blur=sum(row["blurred_sharpness"] >= variance for row in eligible)))
    print(json.dumps(dict(manifest_files=len(before), scenes=report, candidates=candidates),
                     indent=2, allow_nan=False))


if __name__ == "__main__":
    main()
