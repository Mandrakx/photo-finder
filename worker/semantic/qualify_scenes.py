"""Rejoue OBJ-005 sur des images synthétiques et des copies déjà qualifiées."""

import argparse
import json
import sys
from io import BytesIO
from pathlib import Path
from uuid import uuid4

import onnxruntime as ort
from PIL import Image, ImageDraw, ImageOps

from core.preview import read_preview
from objects.evaluation_independent import SAMPLES
from semantic.encode_images import invalidation_key
from semantic.qualify_worker import MODEL, cli, frame, infer_frame, sample_manifest
from semantic.scene_labels import VOCABULARY, VOCABULARY_REVISION, SceneClassifier
from semantic.stdio_encoder import ARTIFACTS, MODEL_ID, PROVIDER, REVISION


COPY_LABELS = {
    "bus.jpg": {"building"},
    "zidane.jpg": {"activity"},
    "grace_hopper.jpg": set(),
    "flower.jpg": set(),
    "brick.png": set(),
}

# Polygones en coordonnées d’une image 320 × 240. Les annotations et la
# séparation des vues sont fixées avant le calcul des scores.
CALIBRATION = {
    "dune": (
        "#89d1f6", {"beach", "landscape"},
        (("#236692", (0, 100, 319, 102, 319, 239, 0, 239)),
         ("#e5c592", (0, 155, 90, 166, 230, 141, 319, 137, 319, 239, 0, 239))),
    ),
    "neve": (
        "#97b8d7", {"mountain", "landscape"},
        (("#646985", (0, 205, 87, 43, 141, 141, 215, 33, 319, 216)),
         ("#eff3fa", (65, 83, 87, 43, 112, 90, 88, 78)),
         ("#eff3fa", (183, 81, 215, 33, 250, 96, 220, 74)),
         ("#405e48", (0, 205, 160, 173, 319, 204, 319, 239, 0, 239))),
    ),
    "maison": (
        "#b9d1df", {"building"},
        (("#7b955c", (0, 184, 319, 184, 319, 239, 0, 239)),
         ("#f0e2c7", (84, 105, 223, 105, 223, 213, 84, 213)),
         ("#9f4f41", (66, 108, 157, 41, 242, 108)),
         ("#549aa4", (100, 131, 135, 131, 135, 163, 100, 163)),
         ("#549aa4", (174, 131, 208, 131, 208, 163, 174, 163)),
         ("#745242", (147, 168, 172, 168, 172, 213, 147, 213))),
    ),
    "damier": (
        "#2e2430", set(),
        (("#ae8ba4", (0, 0, 159, 0, 159, 119, 0, 119)),
         ("#ae8ba4", (160, 120, 319, 120, 319, 239, 160, 239))),
    ),
}

VALIDATION = {
    "crique": (
        "#8db9dc", {"beach", "landscape", "mountain"},
        (("#776b61", (0, 112, 77, 37, 143, 111, 201, 88, 319, 121, 0, 145)),
         ("#f3eddb", (54, 60, 77, 37, 103, 66, 76, 57)),
         ("#1e848b", (0, 139, 319, 122, 319, 239, 0, 239)),
         ("#e0bb81", (0, 169, 60, 174, 101, 209, 195, 220, 263, 205, 319, 175,
                      319, 239, 0, 239))),
    ),
    "plaine": (
        "#cacfe9", {"landscape"},
        (("#697f36", (0, 143, 69, 141, 134, 117, 204, 127, 319, 139, 319, 239, 0, 239)),
         ("#b2a84e", (0, 186, 128, 147, 190, 149, 319, 205, 319, 239, 0, 239)),
         ("#a1999e", (110, 239, 161, 159, 180, 160, 218, 239))),
    ),
    "facade": (
        "#cbd2d5", {"building"},
        (("#bc9a86", (51, 56, 256, 39, 256, 212, 51, 213)),
         ("#4e646e", (70, 76, 101, 74, 101, 111, 70, 111)),
         ("#4e646e", (121, 73, 157, 70, 157, 110, 121, 110)),
         ("#4e646e", (184, 68, 229, 65, 229, 109, 184, 109)),
         ("#4e646e", (70, 130, 101, 130, 101, 163, 70, 163)),
         ("#4e646e", (121, 130, 157, 129, 157, 167, 121, 167)),
         ("#4e646e", (184, 127, 229, 126, 229, 213, 184, 213)),
         ("#797679", (0, 213, 319, 209, 319, 239, 0, 239))),
    ),
    "aplat": ("#b1b5b1", set(), ()),
}


def illustration(spec):
    background, _, shapes = spec
    image = Image.new("RGB", (320, 240), background)
    draw = ImageDraw.Draw(image)
    for color, coordinates in shapes:
        draw.polygon(coordinates, fill=color)
    return image


def worker_outputs(runtime, items, jpeg=None):
    args = ["--siglip2"]
    if jpeg is not None:
        args = ["--siglip2-preview", items[0]["input_ref"], str(len(jpeg))]
    requests = b"".join(infer_frame(item["item_id"], item) for item in items)
    hello, *replies = cli(runtime, args, (jpeg or b"") + frame("hello", "hello", {}) + requests)
    if hello != {"version": 1, "id": "hello", "result": {
        "versions": [1], "models": [MODEL], "devices": [PROVIDER],
    }}:
        raise ValueError("Négociation SigLIP 2 inattendue.")
    payloads = {}
    for request, reply in zip(items, replies, strict=True):
        item_id = request["item_id"]
        if reply["id"] != item_id or "error" in reply:
            raise ValueError(f"Réponse inattendue pour {item_id} : {reply.get('error', '')}")
        (output,) = reply["result"]["items"]
        if output["item_id"] != item_id or "error" in output:
            raise ValueError(f"Vecteur absent pour {item_id} : {output.get('error', '')}")
        payloads[item_id] = json.dumps(output["output"])
    return payloads


def preview_jpeg(image):
    image.thumbnail((1600, 1600))
    buffer = BytesIO()
    image.save(buffer, format="JPEG", quality=85)
    return buffer.getvalue()


def image_payload(runtime, image):
    jpeg = preview_jpeg(image)
    payload = worker_outputs(runtime, [{"item_id": "image", "input_ref": str(uuid4())}], jpeg)["image"]
    key = invalidation_key(read_preview(BytesIO(jpeg)), MODEL_ID, REVISION)
    return payload, key


def score_image(runtime, classifier, image):
    payload, key = image_payload(runtime, image)
    return classifier.classify(payload, expected_image_key=key, minimum_cosine=-1)


def metrics(rows, threshold):
    tp = fp = fn = abstentions = negative_with_labels = 0
    for expected, scores in rows.values():
        predicted = {score.scene.id for score in scores if score.cosine >= threshold}
        tp += len(expected & predicted)
        fp += len(predicted - expected)
        fn += len(expected - predicted)
        abstentions += not predicted
        negative_with_labels += bool(predicted) and not expected
    return {"true_positives": tp, "false_positives": fp, "omissions": fn,
            "abstentions": abstentions, "negative_views_with_labels": negative_with_labels}


def choose_threshold(calibration):
    # Seuil global conservateur. Ne départager qu’à partir de la calibration.
    candidates = []
    for hundredth in range(-100, 101):
        threshold = hundredth / 100
        result = metrics(calibration, threshold)
        candidates.append((result["false_positives"], result["omissions"], threshold))
    return min(candidates)[2]


def describe(rows, threshold):
    return {"metrics": metrics(rows, threshold), "views": {
        name: {
            "expected": sorted(expected),
            "suggested": [score.scene.id for score in scores if score.cosine >= threshold],
            "cosines": {score.scene.id: score.cosine for score in scores},
        } for name, (expected, scores) in rows.items()
    }}


def run(runtime, copies):
    before = sample_manifest(copies)
    if {name: info[2] for name, info in before.items()} != SAMPLES:
        raise ValueError("Empreintes des copies OBJ-001-B inattendues.")
    classifier = SceneClassifier(worker_outputs(runtime, [
        {"item_id": scene.id, "text": scene.prompt} for scene in VOCABULARY
    ]))
    calibration = {name: (spec[1], score_image(runtime, classifier, illustration(spec)))
                   for name, spec in CALIBRATION.items()}
    threshold = choose_threshold(calibration)
    validation = {name: (spec[1], score_image(runtime, classifier, illustration(spec)))
                  for name, spec in VALIDATION.items()}
    for name, labels in COPY_LABELS.items():
        with Image.open(copies / name) as source:
            image = ImageOps.exif_transpose(source).convert("RGB")
        validation[name] = labels, score_image(runtime, classifier, image)
    if sample_manifest(copies) != before:
        raise ValueError("Le manifeste des copies d’essai a changé.")
    return {
        "vocabulary": VOCABULARY_REVISION, "model": MODEL, "provider": PROVIDER,
        "onnxruntime": ort.__version__, "python": sys.version.split()[0], "artifacts": ARTIFACTS,
        "threshold": threshold, "calibration": describe(calibration, threshold),
        "validation": describe(validation, threshold), "copy_manifest_unchanged": True,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("copies", type=Path, help="copie dédiée des cinq images OBJ-001-B")
    args = parser.parse_args()
    print(json.dumps(run(Path(sys.executable).resolve().parent, args.copies),
                     indent=2, ensure_ascii=True, allow_nan=False))
