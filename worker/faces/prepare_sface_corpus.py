"""Encoder sur CPU un lot de copies annotées pour qualify_sface_retrieval.py.

Le fichier JSON contient une liste de photos (file, sha256, partition, event,
faces). Chaque visage indique person, role et box = [gauche, haut, droite, bas]
en pixels dans l'image orientée. Les copies résident dans un même dossier plat.
"""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import cv2
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.qualify_resolution import iou, manifest


def encode_faces(photo, pixels, detector, sface, encode, quality=None):
    detector.setInputSize(pixels.shape[1::-1])
    _, rows = detector.detect(pixels)
    detections = []
    for row in rows if rows is not None else ():
        x, y, w, h = row[:4]
        detections.append(((x, y, x + w, y + h), row))
    used = set()
    for face in photo["faces"]:
        matches = [i for i, (box, _) in enumerate(detections) if iou(face["box"], box) >= 0.5]
        if not matches and face["role"] == "query":
            yield dict(person=face["person"], role="query", event=photo["event"], detection="missed")
            continue
        if len(matches) != 1 or matches[0] in used:
            raise ValueError(f"{photo['file']} / {face['person']} : détection absente ou ambiguë")
        index = matches[0]
        used.add(index)
        crop = sface.alignCrop(pixels, detections[index][1])
        feature = encode(crop)
        if feature.shape != (1, 128) or not np.isfinite(feature).all() or not feature.any():
            raise ValueError("Empreinte SFace inexploitable")
        if face["role"] not in ("reference", "query"):
            raise ValueError("Rôle inconnu")
        result = dict(person=face["person"], role=face["role"], event=photo["event"],
                      embedding=feature[0].tolist())
        if quality is not None:
            result["quality"] = quality(pixels, detections[index][1])
        yield result


def prepare(photos, copies, yunet, sface, *, cuda_profile=None, quality=None):
    registry = json.loads((Path(__file__).resolve().parents[2] / "crates/models/registry.json").read_text())
    for name, version, path in (("yunet", "2023mar", yunet), ("sface", "2021dec", sface)):
        entry = next(m for m in registry if (m["model"], m["version"]) == (name, version))
        if hashlib.sha256(path.read_bytes()).hexdigest() != entry["sha256"]:
            raise ValueError(f"Poids différents du registre pour {name}")
    detector = cv2.FaceDetectorYN.create(str(yunet), "", (320, 320), score_threshold=0.9)
    recognizer = cv2.FaceRecognizerSF.create(str(sface), "")
    encode = recognizer.feature
    if cuda_profile is not None:
        from faces.qualify_sface_backends import prepare_ort_encoder

        sample = np.zeros((112, 112, 3), dtype=np.uint8)
        encode = prepare_ort_encoder(sface, "CUDAExecutionProvider", cuda_profile, sample)
    result = dict(calibration=[], test=[])
    seen = set()
    before = manifest(copies)
    try:
        for photo in photos:
            name = photo["file"]
            if name not in before or before[name][2] != photo["sha256"]:
                raise ValueError(f"Copie différente de l'annotation : {name}")
            if photo["sha256"] in seen:
                raise ValueError(f"Photo répétée : {name}")
            seen.add(photo["sha256"])
            data = (copies / name).read_bytes()
            pixels = cv2.imdecode(np.frombuffer(data, np.uint8), cv2.IMREAD_COLOR)
            if pixels is None:
                raise ValueError(f"Copie illisible : {name}")
            result[photo["partition"]].extend(encode_faces(photo, pixels, detector, recognizer, encode, quality))
    finally:
        if manifest(copies) != before:
            raise RuntimeError("Manifeste des copies modifié")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("annotations", "copies", "yunet", "sface", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    if args.output.resolve().is_relative_to(args.copies.resolve()):
        parser.error("Choisir un fichier de profil hors du dossier des copies")
    photos = json.loads(args.annotations.read_text(encoding="utf-8"))
    corpus = prepare(photos, args.copies, args.yunet, args.sface)
    with args.output.open("x", encoding="utf-8") as output:
        json.dump(corpus, output, allow_nan=False)


if __name__ == "__main__":
    main()
