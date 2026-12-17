"""Rejoue OBJ-005-B sur deux lots de copies Open Images annotées."""

import argparse
import json
import sys
from pathlib import Path

import onnxruntime as ort
from PIL import Image, ImageOps

from semantic.qualify_scenes import choose_threshold, describe, metrics, score_image, worker_outputs
from semantic.qualify_worker import MODEL, sample_manifest
from semantic.scene_labels import VOCABULARY, VOCABULARY_REVISION, SceneClassifier
from semantic.stdio_encoder import ARTIFACTS, PROVIDER


CORPUS = Path(__file__).with_name("scene_photo_corpus.json")
SPLITS = ("calibration", "validation")
PREVIOUS_THRESHOLD = 0.06


def verify_corpus(corpus, files):
    vocabulary = {scene.id for scene in VOCABULARY}
    expected_hashes = {}
    seen_hashes = set()
    for split in SPLITS:
        covered = set()
        has_negative = False
        for sample in corpus[split]:
            labels = set(sample["expected"])
            name = sample["image_id"] + ".jpg"
            digest = sample["sha256"]
            if name in expected_hashes or digest in seen_hashes:
                raise ValueError(f"Copie déjà présente dans le corpus : {name}")
            expected_hashes[name] = digest
            seen_hashes.add(digest)
            covered.update(labels)
            has_negative |= not labels
        if covered != vocabulary or not has_negative:
            raise ValueError(f"Lot incomplet : {split}")
    if {name: info[2] for name, info in files.items()} != expected_hashes:
        raise ValueError("Le dossier de copies ne correspond pas au manifeste OBJ-005-B.")


def score_split(samples, runtime, classifier, copies):
    rows = {}
    for sample in samples:
        image_id = sample["image_id"]
        with Image.open(copies / (image_id + ".jpg")) as source:
            image = ImageOps.exif_transpose(source).convert("RGB")
        rows[image_id] = set(sample["expected"]), score_image(runtime, classifier, image)
    return rows


def category_metrics(rows, threshold):
    return {
        scene.id: {
            "expected": sum(scene.id in view["expected"] for view in rows.values()),
            "false_positives": sum(
                scene.id not in view["expected"] and view["cosines"][scene.id] >= threshold
                for view in rows.values()
            ),
            "omissions": sum(
                scene.id in view["expected"] and view["cosines"][scene.id] < threshold
                for view in rows.values()
            ),
        }
        for scene in VOCABULARY
    }


def run(runtime, copies):
    corpus = json.loads(CORPUS.read_text(encoding="utf-8"))
    before = sample_manifest(copies)
    verify_corpus(corpus, before)
    classifier = SceneClassifier(worker_outputs(runtime, [
        {"item_id": scene.id, "text": scene.prompt} for scene in VOCABULARY
    ]))
    calibration = score_split(corpus["calibration"], runtime, classifier, copies)
    threshold = choose_threshold(calibration)
    validation = score_split(corpus["validation"], runtime, classifier, copies)
    if sample_manifest(copies) != before:
        raise ValueError("Le manifeste des copies d’essai a changé.")

    report = {
        "vocabulary": VOCABULARY_REVISION, "model": MODEL, "provider": PROVIDER,
        "onnxruntime": ort.__version__, "python": sys.version.split()[0], "artifacts": ARTIFACTS,
        "threshold": threshold, "previous_threshold": PREVIOUS_THRESHOLD,
        "copy_manifest_unchanged": True,
    }
    for split, rows in zip(SPLITS, (calibration, validation), strict=True):
        table = describe(rows, threshold)
        table["categories"] = category_metrics(table["views"], threshold)
        table["previous_threshold_metrics"] = metrics(rows, PREVIOUS_THRESHOLD)
        report[split] = table
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("copies", type=Path, help="dossier dédié des 40 copies JPEG")
    args = parser.parse_args()
    print(json.dumps(run(Path(sys.executable).resolve().parent, args.copies),
                     indent=2, ensure_ascii=True, allow_nan=False))
