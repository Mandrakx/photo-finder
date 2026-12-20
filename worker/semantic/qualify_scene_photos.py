"""Qualifie les scènes OBJ-005-B ou VIS-06 sur des copies Open Images annotées."""

import argparse
import json
import sys
from dataclasses import asdict
from io import BytesIO
from pathlib import Path

import onnxruntime as ort
from PIL import Image, ImageOps

from core.preview import read_preview
from semantic.compare_scene_thresholds import REFERENCE, choose_thresholds, evaluate, fit_formulations
from semantic.encode_images import encode_image
from semantic.qualify_scenes import (
    choose_threshold, describe, image_payload, metrics, preview_jpeg, score_image, worker_outputs,
)
from semantic.qualify_worker import MODEL, sample_manifest
from semantic.scene_labels import (
    ALTERNATIVE_PROMPTS, VIS06_VOCABULARY, VIS06_VOCABULARY_REVISION, VOCABULARY, VOCABULARY_REVISION, SceneClassifier,
)
from semantic.stdio_encoder import ARTIFACTS, MODEL_ID, PROVIDER, REVISION, SiglipEncoder
from semantic.vector_payload import to_payload_json


CORPUS = Path(__file__).with_name("scene_photo_corpus.json")
OBJ005_VALIDATION = Path(__file__).with_name("scene_obj005_validation.json")
OBJ005_CONFIRMATION = Path(__file__).with_name("scene_obj005_confirmation.json")
OBJ005_CALIBRATION = Path(__file__).with_name("scene_obj005_calibration.json")
SPLITS = ("calibration", "validation")
PREVIOUS_THRESHOLD = 0.06


def verify_corpus(corpus, files, vocabulary=VOCABULARY, previous_samples=()):
    category_ids = {scene.id for scene in vocabulary}
    expected_hashes = {}
    seen_hashes = {sample["sha256"] for sample in previous_samples}
    seen_names = {sample["image_id"] + ".jpg" for sample in previous_samples}
    for split in SPLITS:
        covered = set()
        has_negative = False
        for sample in corpus[split]:
            labels = set(sample["expected"])
            name = sample["image_id"] + ".jpg"
            digest = sample["sha256"]
            if name in seen_names or digest in seen_hashes:
                raise ValueError(f"Copie déjà présente dans le corpus : {name}")
            seen_names.add(name)
            expected_hashes[name] = digest
            seen_hashes.add(digest)
            covered.update(labels)
            has_negative |= not labels
        if covered != category_ids or not has_negative:
            raise ValueError(f"Lot incomplet : {split}")
    if {name: info[2] for name, info in files.items()} != expected_hashes:
        raise ValueError("Le dossier de copies ne correspond pas au manifeste demandé.")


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


def formulation_profiles():
    return {
        "descriptive": {scene.id: (scene.prompt,) for scene in VIS06_VOCABULARY},
        "alternative": {scene.id: (ALTERNATIVE_PROMPTS[scene.id],) for scene in VIS06_VOCABULARY},
        "mean": {scene.id: (scene.prompt, ALTERNATIVE_PROMPTS[scene.id]) for scene in VIS06_VOCABULARY},
    }


def build_classifiers(runtime, profiles):
    prompts = dict.fromkeys(
        prompt for profile in profiles.values() for phrases in profile.values() for prompt in phrases
    )
    ids = {prompt: f"prompt-{index}" for index, prompt in enumerate(prompts)}
    outputs = worker_outputs(runtime, [
        {"item_id": item_id, "text": prompt} for prompt, item_id in ids.items()
    ])
    return {
        name: SceneClassifier(
            {prompt: outputs[ids[prompt]] for phrases in profile.values() for prompt in phrases},
            vocabulary=VIS06_VOCABULARY, formulations=profile,
        )
        for name, profile in profiles.items()
    }


def score_profiles(samples, encode_preview, classifiers, copies):
    views = {name: {} for name in classifiers}
    for sample in samples:
        image_id = sample["image_id"]
        with Image.open(copies / (image_id + ".jpg")) as source:
            image = ImageOps.exif_transpose(source).convert("RGB")
        payload, key = encode_preview(image)
        for name, classifier in classifiers.items():
            scores = classifier.classify(payload, expected_image_key=key, minimum_cosine=-1)
            views[name][image_id] = {
                "expected": sample["expected"],
                "cosines": {score.scene.id: score.cosine for score in scores},
            }
    return views


def run_obj005(runtime, copies, *, confirm=False):
    manifest = OBJ005_CONFIRMATION if confirm else OBJ005_VALIDATION
    samples = json.loads(manifest.read_text(encoding="utf-8"))
    prior = json.loads(CORPUS.read_text(encoding="utf-8"))
    previous_hashes = {
        sample["sha256"]
        for corpus in (prior, prior["u07_4"])
        for split in SPLITS
        for sample in corpus[split]
    }
    if confirm:
        previous_hashes.update(
            sample["sha256"]
            for sample in json.loads(OBJ005_VALIDATION.read_text(encoding="utf-8"))
        )
    before = sample_manifest(copies)
    expected_hashes = {sample["image_id"] + ".jpg": sample["sha256"] for sample in samples}
    if (
        len(expected_hashes) != len(samples)
        or len(set(expected_hashes.values())) != len(samples)
        or previous_hashes.intersection(expected_hashes.values())
        or {name: info[2] for name, info in before.items()} != expected_hashes
    ):
        raise ValueError("Copies OBJ-005 absentes, modifiées ou déjà mesurées.")

    formulations = formulation_profiles()["mean"]
    reference = json.loads(REFERENCE.read_text(encoding="utf-8"))["u07_4"]
    calibration = reference["calibration"]["views"]["mean"]
    categories = list(formulations)
    if confirm:
        calibration |= json.loads(OBJ005_CALIBRATION.read_text(encoding="utf-8"))
        categories = ("beach", "mountain", "garden")
    thresholds = choose_thresholds(calibration, categories)
    classifiers = build_classifiers(runtime, {"mean": formulations})
    encoder = SiglipEncoder(runtime / "siglip2", previews=True)

    def encode_preview(image):
        preview = read_preview(BytesIO(preview_jpeg(image)))
        encoded = encode_image(preview, encoder.vision, MODEL_ID, REVISION)
        return to_payload_json(encoded), encoded["key"]

    views = score_profiles(samples, encode_preview, classifiers, copies)["mean"]
    if sample_manifest(copies) != before:
        raise ValueError("Le manifeste des copies d’essai a changé.")
    return {
        "thresholds": thresholds,
        "views": views,
        "mixed": {
            image_id: [category for category, threshold in thresholds.items()
                       if view["cosines"][category] >= threshold]
            for image_id, view in views.items()
            if {"beach", "mountain"} <= set(view["expected"])
        },
        "validation": evaluate(views, thresholds),
    }


def run_vis06(runtime, copies):
    manifest = json.loads(CORPUS.read_text(encoding="utf-8"))
    corpus = manifest["u07_4"]
    before = sample_manifest(copies)
    previous_samples = manifest["calibration"] + manifest["validation"]
    verify_corpus(corpus, before, VIS06_VOCABULARY, previous_samples)
    profiles = formulation_profiles()
    classifiers = build_classifiers(runtime, profiles)
    def encode_preview(image):
        return image_payload(runtime, image)

    calibration = score_profiles(corpus["calibration"], encode_preview, classifiers, copies)
    selected, candidates = fit_formulations(calibration, [scene.id for scene in VIS06_VOCABULARY])

    # Le candidat est fixé avant le premier encodage d’image de validation.
    choice = candidates[selected]
    profile, thresholds = choice["formulation"], choice["thresholds"]
    validation = score_profiles(
        corpus["validation"], encode_preview, {profile: classifiers[profile]}, copies,
    )[profile]
    for view in validation.values():
        view["suggested"] = [
            scene for scene, score in view["cosines"].items() if score >= thresholds[scene]
        ]
    if sample_manifest(copies) != before:
        raise ValueError("Le manifeste des copies d’essai a changé.")
    return {
        "vocabulary": VIS06_VOCABULARY_REVISION,
        "scenes": [asdict(scene) for scene in VIS06_VOCABULARY],
        "model": MODEL, "provider": PROVIDER, "artifacts": ARTIFACTS,
        "onnxruntime": ort.__version__, "python": sys.version.split()[0],
        "formulations": profiles, "aggregation": "l2_normalized_mean_of_unit_vectors",
        "selected": selected, "copy_manifest_unchanged": True,
        "calibration": {"candidates": candidates, "views": calibration},
        "validation": {**evaluate(validation, thresholds), "views": validation},
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("copies", type=Path, help="dossier dédié des copies JPEG du corpus choisi")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--vis06", action="store_true", help="rejouer la qualification U07.4")
    group.add_argument("--obj005", action="store_true", help="valider les scènes OBJ-005")
    group.add_argument("--obj005-confirm", action="store_true", help="confirmer le profil OBJ-005")
    args = parser.parse_args()
    runtime = Path(sys.executable).resolve().parent
    if args.obj005 or args.obj005_confirm:
        result = run_obj005(runtime, args.copies, confirm=args.obj005_confirm)
    else:
        result = (run_vis06 if args.vis06 else run)(runtime, args.copies)
    print(json.dumps(result, indent=2, ensure_ascii=True, allow_nan=False))
