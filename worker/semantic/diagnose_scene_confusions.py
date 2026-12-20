"""Compare sur OBJ-005-D des formulations ciblant le rivage et le relief lointain."""

import argparse
import json
import sys
from io import BytesIO
from pathlib import Path

from core.preview import read_preview
from semantic.compare_scene_thresholds import choose_thresholds, evaluate
from semantic.encode_images import encode_image
from semantic.qualify_scene_photos import (
    OBJ005_CONFIRMATION, OBJ005_VALIDATION, build_classifiers,
    formulation_profiles, score_profiles,
)
from semantic.qualify_scenes import preview_jpeg
from semantic.qualify_worker import sample_manifest
from semantic.stdio_encoder import MODEL_ID, REVISION, SiglipEncoder
from semantic.vector_payload import to_payload_json


CATEGORIES = ("beach", "mountain", "garden")
FOREGROUND_AND_BACKGROUND = {
    "beach": ("une plage avec du sable ou des galets au premier plan",
              "une bande de sable ou de galets visible entre la terre et la mer"),
    "mountain": ("des montagnes visibles à l’arrière-plan derrière le paysage",
                 "une chaîne montagneuse qui se détache à l’horizon"),
}
VISIBLE_FEATURES = {
    "beach": ("des vagues qui arrivent sur une plage de sable ou de galets",
              "une plage de baignade avec une rive de sable"),
    "mountain": ("des crêtes et des sommets montagneux derrière le premier plan",
                 "des pentes montagneuses visibles au loin au-dessus de l’horizon"),
}


def measure(runtime, calibration_copies, confirmation_copies):
    baseline = formulation_profiles()["mean"]
    profiles = {
        "mean": baseline,
        "foreground_background": baseline | FOREGROUND_AND_BACKGROUND,
        "visible_features": baseline | VISIBLE_FEATURES,
    }
    classifiers = build_classifiers(runtime, profiles)
    encoder = SiglipEncoder(runtime / "siglip2", previews=True)

    def encode_preview(image):
        preview = read_preview(BytesIO(preview_jpeg(image)))
        encoded = encode_image(preview, encoder.vision, MODEL_ID, REVISION)
        return to_payload_json(encoded), encoded["key"]

    def measure_copies(manifest_path, copies):
        samples = json.loads(manifest_path.read_text(encoding="utf-8"))
        before = sample_manifest(copies)
        expected = {sample["image_id"] + ".jpg": sample["sha256"] for sample in samples}
        if {name: info[2] for name, info in before.items()} != expected:
            raise ValueError(f"Copies différentes du manifeste : {manifest_path.name}")
        scores = score_profiles(samples, encode_preview, classifiers, copies)
        if sample_manifest(copies) != before:
            raise ValueError(f"Copies modifiées pendant la recette : {manifest_path.name}")
        return scores

    calibration = measure_copies(OBJ005_VALIDATION, calibration_copies)
    thresholds = {name: choose_thresholds(views, CATEGORIES) for name, views in calibration.items()}
    confirmation = measure_copies(OBJ005_CONFIRMATION, confirmation_copies)
    return {
        name: {
            "thresholds": thresholds[name],
            "calibration": evaluate(calibration[name], thresholds[name]),
            "confirmation": evaluate(views, thresholds[name]),
            "mixed": {
                image_id: {category: view["cosines"][category] for category in ("beach", "mountain")}
                for image_id, view in views.items()
                if {"beach", "mountain"} <= set(view["expected"])
            },
            "views": views,
        }
        for name, views in confirmation.items()
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("calibration", type=Path)
    parser.add_argument("confirmation", type=Path)
    args = parser.parse_args()
    print(json.dumps(measure(Path(sys.executable).parent, args.calibration, args.confirmation), indent=2))

