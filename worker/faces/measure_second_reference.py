"""Mesurer sur CL l'apport du portrait img2 aux références, au point CK figé."""

import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from faces.compare_sface_retrieval import MARGIN, THRESHOLDS, describe
from faces.measure_single_identity import annotations, summary
from faces.prepare_sface_corpus import prepare
from faces.qualify_sface_retrieval import counts, rank, rank_identities

PERSON = "df-group-1"
SECOND_EVENT = "df-1-netflix"
THRESHOLD = THRESHOLDS["CK"]


def evaluate(rows):
    queries = [r for r in rows if r["role"] == "query"]
    decisions = []
    pairs = []
    for query, (person, _, scores) in zip(queries, rank_identities(rows), strict=True):
        gallery = describe(scores, THRESHOLD)
        score = next((float(s) for s, identity in scores if identity == PERSON), None)
        pairs.append(dict(reference=PERSON, person=person, score=score))
        decisions.append(dict(event=query["event"], person=person, order=gallery["order"],
                              gallery=gallery["proposed"], single=score is not None and score >= THRESHOLD))
    return dict(gallery=counts(rank(rows), THRESHOLD, MARGIN), single=summary(pairs, THRESHOLD),
                decisions=decisions)


def compare(rows):
    extra = [r for r in rows if r["event"] == SECOND_EVENT]
    if len(extra) != 1 or extra[0]["person"] != PERSON or extra[0]["role"] != "query" or "embedding" not in extra[0]:
        raise ValueError("Le deuxième portrait réservé est absent ou inexploitable")
    remaining = [r for r in rows if r["event"] != SECOND_EVENT]
    return dict(one=evaluate(remaining), two=evaluate([*remaining, dict(extra[0], role="reference")]))


def measure(copies, yunet, sface):
    photos = annotations("deepface_test_annotations.json", "test")
    cpu = compare(prepare(photos, copies, yunet, sface)["test"])
    with TemporaryDirectory() as profile:
        cuda = compare(prepare(photos, copies, yunet, sface, cuda_profile=Path(profile))["test"])
    if cpu != cuda:
        raise ValueError("Classements ou décisions différents entre OpenCV et CUDA")
    return dict(threshold=THRESHOLD, margin=MARGIN, second_event=SECOND_EVENT, cpu=cpu, cuda=cuda)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("copies", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    print(json.dumps(measure(**vars(parser.parse_args())), indent=2, allow_nan=False))
