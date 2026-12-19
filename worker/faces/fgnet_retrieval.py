"""Comparer une et deux références sur le test FG-NET aux seuils CK figés."""

import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from faces.compare_sface_retrieval import MARGIN, THRESHOLDS, describe
from faces.prepare_sface_corpus import prepare
from faces.qualify_sface_retrieval import counts, rank_identities


def evaluate(rows, roles, reference_count):
    gallery = []
    queries = []
    unavailable = []
    for row in rows:
        role = roles[row["event"]]
        if role == "query":
            gallery.append(row)
            queries.append(row)
        elif role == "first" or reference_count == 2:
            if "embedding" in row:
                gallery.append(dict(row, role="reference"))
            else:
                unavailable.append(row["event"])

    decisions = []
    ranked = []
    known_people = {row["person"] for row in rows if roles[row["event"]] == "first"}
    for query, (person, _, scores) in zip(queries, rank_identities(gallery), strict=True):
        result = describe(scores, THRESHOLDS["CK"])
        ranked.append((person in known_people, bool(scores) and scores[0][1] == person,
                       result["score"], result["margin"]))
        decisions.append(dict(event=query["event"], person=person, order=result["order"],
                              proposed=result["proposed"],
                              passes_score=bool(scores and result["score"] >= THRESHOLDS["CK"]),
                              passes_margin=bool(scores and result["margin"] >= MARGIN)))
    return dict(counts=counts(ranked, THRESHOLDS["CK"], MARGIN), decisions=decisions,
                unavailable_references=unavailable)


def measure(copies, yunet, sface):
    photos = json.loads(Path(__file__).with_name("fgnet_test_annotations.json").read_text())
    roles = {photo["event"]: photo["reserved_role"] for photo in photos}

    def compare(profile=None):
        rows = prepare(photos, copies, yunet, sface, cuda_profile=profile)["test"]
        return {key: evaluate(rows, roles, count) for key, count in (("one", 1), ("two", 2))}

    cpu = compare()
    with TemporaryDirectory() as profile:
        cuda = compare(Path(profile))
    if cpu != cuda:
        raise ValueError("Classements ou propositions différents entre CPU et CUDA")
    return dict(threshold=THRESHOLDS["CK"], margin=MARGIN, cpu=cpu, cuda=cuda)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("copies", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    print(json.dumps(measure(**vars(parser.parse_args())), indent=2, allow_nan=False))
