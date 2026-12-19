"""Comparer le témoin CD et un réglage ajusté exclusivement sur la calibration CK."""

import argparse
import json
from pathlib import Path

from faces.prepare_sface_corpus import prepare
from faces.qualify_sface_retrieval import calibrate, counts, rank


def measure(copies, yunet, sface):
    annotations = Path(__file__).with_name("session_calibration_annotations.json")
    photos = json.loads(annotations.read_text(encoding="utf-8"))
    if any(photo["partition"] != "calibration" for photo in photos):
        raise ValueError("La mesure CK accepte uniquement la calibration")
    events = {"reference": set(), "query": set()}
    for photo in photos:
        for face in photo["faces"]:
            events[face["role"]].add(photo["event"])
    if events["reference"] & events["query"]:
        raise ValueError("Référence et requête issues de la même séance")
    rows = prepare(photos, copies, yunet, sface)["calibration"]
    ranked = rank(rows)
    baseline = (0.7436547226662471, 0.509485483506866)
    candidate = calibrate(ranked)
    queries = [row for row in rows if row["role"] == "query"]
    return {
        "baseline": {"limits": baseline, **counts(ranked, *baseline)},
        "candidate": {"limits": candidate, **counts(ranked, *candidate)},
        "queries": [
            dict(person=row["person"], event=row["event"], known=known, correct_top1=match,
                 cosine=score, margin=gap)
            for row, (known, match, score, gap) in zip(queries, ranked, strict=True)
        ],
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("copies", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    print(json.dumps(measure(args.copies, args.yunet, args.sface), indent=2, allow_nan=False))
