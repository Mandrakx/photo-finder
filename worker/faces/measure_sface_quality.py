"""Comparer le filtre FAC-012 sur CK et CL aux seuils SFace figés."""

import argparse
import json
import sys
from pathlib import Path

import cv2
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.compare_sface_retrieval import MARGIN, THRESHOLDS
from faces.measure_face_quality import normalized_gray, sharpness
from faces.prepare_sface_corpus import prepare
from faces.qualify_sface_retrieval import counts, rank


def quality(pixels, detection):
    # Projeter la détection CK/CL sur la même échelle que la mesure AA.
    source = Image.fromarray(cv2.cvtColor(pixels, cv2.COLOR_BGR2RGB))
    preview = source.resize((512, round(512 * source.height / source.width)), Image.Resampling.LANCZOS)
    sx, sy = preview.width / source.width, preview.height / source.height
    x, y, width, height = map(float, detection[:4])
    gray = normalized_gray(preview, x * sx, y * sy, width * sx, height * sy)
    return dict(min_side_px=min(width * sx, height * sy), variance=sharpness(gray),
                confidence=float(detection[-1]))


def eligible(metrics):
    return metrics["min_side_px"] >= 32 and metrics["variance"] >= 20 and metrics["confidence"] >= 0.90


def compare(rows):
    references = {row["person"] for row in rows if row["role"] == "reference"}
    filtered = []
    rejected = []
    for row in rows:
        if "quality" not in row or eligible(row["quality"]):
            filtered.append(row)
        else:
            rejected.append({k: row[k] for k in ("person", "role", "event", "quality")})
            if row["role"] == "query":
                filtered.append(dict(person=row["person"], role="query", detection="missed"))

    def decisions(group):
        queries = (row for row in group if row["role"] == "query")
        # Une référence écartée ne transforme pas une requête connue en témoin inconnu.
        ranks = [(row["person"] in references, match, score, gap)
                 for row, (_, match, score, gap) in zip(queries, rank(group), strict=True)]
        summary = counts(ranks, THRESHOLDS["CK"], MARGIN)
        for key in ("known", "unknown"):
            summary["without_score_" + key] = summary.pop("undetected_" + key)
        return summary

    metrics = [row["quality"] for row in rows if "quality" in row]
    minima = {key: min(item[key] for item in metrics) for key in metrics[0]}
    return dict(minima=minima, detected=len(metrics), references=sum(row["role"] == "reference" for row in rows),
                lost_references=sum(row["role"] == "reference" for row in rejected),
                rejected=rejected, baseline=decisions(rows), filtered=decisions(filtered))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("ck_copies", "cl_previews", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    report = dict(cosine=THRESHOLDS["CK"], margin=MARGIN)
    for name, partition, copies in (("session_calibration", "calibration", args.ck_copies),
                                    ("deepface_test", "test", args.cl_previews)):
        annotations = Path(__file__).with_name(name + "_annotations.json")
        photos = json.loads(annotations.read_text(encoding="utf-8"))
        rows = prepare(photos, copies, args.yunet, args.sface, quality=quality)[partition]
        report[partition] = compare(rows)
    print(json.dumps(report, indent=2, allow_nan=False))
