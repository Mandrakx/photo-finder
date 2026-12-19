"""Mesurer sur CK et CL l'effet du filtre FAC-012, une photo floutée ou réduite à la fois."""

import argparse
import json
import sys
from collections import Counter
from pathlib import Path
from statistics import median

import cv2
import numpy as np
from PIL import Image, ImageFilter

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.compare_sface_retrieval import THRESHOLDS, describe
from faces.measure_sface_quality import eligible, quality
from faces.prepare_sface_corpus import encode_faces, prepare
from faces.qualify_resolution import manifest
from faces.qualify_sface_retrieval import rank_identities


def proposals(rows, filtered):
    admitted = []
    for row in rows:
        if "embedding" in row and (not filtered or eligible(row["quality"])):
            admitted.append(row)
        elif row["role"] == "query":
            admitted.append(dict(person=row["person"], role="query", detection="missed"))
    return [describe(scores, THRESHOLDS["CK"])["proposed"]
            for _, _, scores in rank_identities(admitted)]


def experiment(photos, copies, yunet, sface, partition, mode):
    baseline = prepare(photos, copies, yunet, sface, quality=quality)[partition]
    detector = cv2.FaceDetectorYN.create(str(yunet), "", (320, 320), score_threshold=0.9)
    recognizer = cv2.FaceRecognizerSF.create(str(sface), "")
    totals = Counter()
    cases = []
    offset = 0
    for photo in photos:
        faces = photo["faces"]
        sizes = [min(right - left, bottom - top) for left, top, right, bottom in
                 (face["box"] for face in faces)]
        radius = median(sizes) / 32
        pixels = cv2.imdecode(np.frombuffer((copies / photo["file"]).read_bytes(), np.uint8), cv2.IMREAD_COLOR)
        boxes = [face["box"] for face in faces]
        if mode == "blur":
            derived = np.asarray(Image.fromarray(pixels).filter(ImageFilter.GaussianBlur(radius)))
            settings = dict(radius_px=radius)
        else:
            height, width = pixels.shape[:2]
            scale = min(28 / median(sizes), 512 / max(height, width))
            small = cv2.resize(pixels, (round(width * scale), round(height * scale)), interpolation=cv2.INTER_AREA)
            h, w = small.shape[:2]
            x, y = (512 - w) // 2, (512 - h) // 2
            derived = np.full((512, 512, 3), 127, dtype=np.uint8)
            derived[y:y + h, x:x + w] = small
            boxes = [[x + lft * w / width, y + top * h / height,
                      x + right * w / width, y + bottom * h / height] for lft, top, right, bottom in boxes]
            settings = dict(width=w, height=h)
        # La recette CK exige une référence détectée. Ici sa perte est une mesure.
        probe = dict(photo, faces=[dict(face, role="query", box=box) for face, box in zip(faces, boxes, strict=True)])
        variants = list(encode_faces(probe, derived, detector, recognizer, recognizer.feature, quality))
        events = []
        for face, variant, clean in zip(faces, variants, baseline[offset:offset + len(faces)], strict=True):
            role = variant["role"] = face["role"]
            assert (clean["person"], clean["role"], clean["event"]) == (face["person"], role, photo["event"])
            if "embedding" not in variant:
                status = "detection_lost" if "embedding" in clean else "missed_both"
            elif not eligible(variant["quality"]):
                status = "filter_rejected"
            else:
                status = "admitted"
            totals[role + "_" + status] += 1
            events.append(dict(person=face["person"], role=role, status=status, quality=variant.get("quality")))
        rows = baseline[:offset] + variants + baseline[offset + len(faces):]
        offset += len(faces)
        changes = []
        queries = (row for row in rows if row["role"] == "query")
        for query, before, after in zip(queries, proposals(rows, False), proposals(rows, True), strict=True):
            affected = any(face["role"] == "reference" for face in faces) or query["event"] == photo["event"]
            if affected:
                for label, decision in (("without_filter", before), ("with_filter", after)):
                    outcome = "abstain" if decision is None else "correct" if decision == query["person"] else "wrong"
                    totals[label + "_" + outcome] += 1
            if before != after:
                changes.append(dict(person=query["person"], event=query["event"], before=before, after=after))
                if before is not None:
                    totals["lost_correct" if before == query["person"] else "lost_incorrect"] += 1
                if after is not None:
                    totals["gained_correct" if after == query["person"] else "gained_incorrect"] += 1
        cases.append(dict(file=photo["file"], settings=settings, faces=events, changes=changes))
    assert offset == len(baseline)
    return dict(totals=totals, cases=cases)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("ck_copies", "cl_previews", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    report = {}
    for name, partition, copies in (("session_calibration", "calibration", args.ck_copies),
                                    ("deepface_test", "test", args.cl_previews)):
        photos = json.loads(Path(__file__).with_name(name + "_annotations.json").read_text(encoding="utf-8"))
        before = manifest(copies)
        try:
            report[partition] = {mode: experiment(photos, copies, args.yunet, args.sface, partition, mode)
                                 for mode in ("blur", "reduction")}
        finally:
            if manifest(copies) != before:
                raise RuntimeError("Manifeste des copies modifié")
    print(json.dumps(report, indent=2, allow_nan=False))
