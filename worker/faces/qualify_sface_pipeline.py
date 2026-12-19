"""Mesurer à chaud le parcours CPU sur la copie annotée du groupe Apollo."""

import argparse
import hashlib
import json
import sys
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory
from time import perf_counter

import cv2
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.qualify_profile import APOLLO_DIGEST, APOLLO_FILE, APOLLO_SCENE
from faces.qualify_resolution import manifest
from faces.qualify_sface_backends import align_apollo


def measure(source, yunet, sface, profile):
    registry = json.loads((Path(__file__).resolve().parents[2] / "crates/models/registry.json").read_text())
    for name, version, path in [("yunet", "2023mar", yunet), ("sface", "2021dec", sface)]:
        entry = next(m for m in registry if (m["model"], m["version"]) == (name, version))
        if hashlib.sha256(path.read_bytes()).hexdigest() != entry["sha256"]:
            raise ValueError(f"Poids différents du registre pour {name}")

    detector = cv2.FaceDetectorYN.create(str(yunet), "", (320, 320), score_threshold=0.9)
    recognizer = cv2.FaceRecognizerSF.create(str(sface), "")
    timings = []
    for run in range(21):
        output = profile / f"apollo-{run}.npz"
        start = perf_counter()
        data = np.frombuffer(source.read_bytes(), np.uint8)
        pixels = cv2.imdecode(data, cv2.IMREAD_COLOR)
        decoded = perf_counter()
        detector.setInputSize(pixels.shape[1::-1])
        _, rows = detector.detect(pixels)
        detected = perf_counter()
        crops = align_apollo(pixels, rows, recognizer)
        aligned = perf_counter()
        vectors = {name: recognizer.feature(crop).copy() for name, crop in crops.items()}
        encoded = perf_counter()
        np.savez(output, **vectors)
        saved = perf_counter()
        with np.load(output, allow_pickle=False) as archive:
            if set(archive.files) != set(APOLLO_SCENE):
                raise ValueError("Régions Apollo manquantes")
            for name, vector in vectors.items():
                if vector.shape != (1, 128) or not np.isfinite(vector).all() or not vector.any():
                    raise ValueError(f"Empreinte invalide pour {name}")
                np.testing.assert_array_equal(archive[name], vector)
        if run:
            timings.append((decoded - start, detected - decoded, aligned - detected, encoded - aligned,
                            saved - encoded, saved - start))

    stages = ("read_decode", "detect", "match_align", "encode", "write", "total")
    milliseconds = {name: round(1000 * median(times), 3) for name, times in zip(stages, zip(*timings))}
    return dict(opencv=cv2.__version__, timed_passes=len(timings), faces_per_photo=len(APOLLO_SCENE),
                median_ms=milliseconds, photos_per_second=len(timings) / sum(t[-1] for t in timings))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("samples", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    before = manifest(args.samples)
    if before[APOLLO_FILE][2] != APOLLO_DIGEST:
        raise ValueError("Copie Apollo différente de celle annotée")
    try:
        with TemporaryDirectory() as profile:
            result = measure(args.samples / APOLLO_FILE, args.yunet, args.sface, Path(profile))
    finally:
        if manifest(args.samples) != before:
            raise RuntimeError("Manifeste des copies modifié")
    print(json.dumps(dict(**result, manifest_files=len(before))))


if __name__ == "__main__":
    main()
