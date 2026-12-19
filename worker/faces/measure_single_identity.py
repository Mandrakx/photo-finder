"""Qualifier le seuil absolu SFace quand une seule personne est confirmée (CK puis CL)."""

import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from faces.prepare_sface_corpus import prepare
from faces.qualify_sface_retrieval import rank_identities


def annotations(name, partition):
    photos = json.loads(Path(__file__).with_name(name).read_text(encoding="utf-8"))
    if any(p["partition"] != partition for p in photos):
        raise ValueError("Partition inattendue")
    events = {role: {p["event"] for p in photos for f in p["faces"] if f["role"] == role}
              for role in ("query", "reference")}
    if events["query"] & events["reference"]:
        raise ValueError("Séance commune aux références et aux requêtes")
    return photos


def trials(rows):
    references = sorted({row["person"] for row in rows if row["role"] == "reference"})
    queries = [row for row in rows if row["role"] == "query"]
    for row, (person, _, scores) in zip(queries, rank_identities(rows), strict=True):
        by_person = {identity: float(score) for score, identity in scores}
        for reference in references:
            yield dict(reference=reference, person=person, event=row["event"], score=by_person.get(reference))


def summary(pairs, threshold):
    known = correct = false = 0
    for pair in pairs:
        match = pair["reference"] == pair["person"]
        accepted = pair["score"] is not None and pair["score"] >= threshold
        known += match
        correct += match and accepted
        false += not match and accepted
    return dict(known=known, unknown=len(pairs) - known, correct=correct, false=false)


def calibrate(pairs):
    candidates = {p["score"] for p in pairs if p["reference"] == p["person"] and p["score"] is not None}
    admissible = []
    for threshold in candidates:
        c = summary(pairs, threshold)
        if 100 * c["correct"] >= 98 * (c["correct"] + c["false"]) and 100 * c["false"] <= c["unknown"]:
            admissible.append((c["correct"], -c["false"], threshold))
    if not admissible:
        raise ValueError("Aucun seuil absolu admissible sur CK")
    return max(admissible)[2]


def measure(ck, cl, yunet, sface):
    photos = annotations("session_calibration_annotations.json", "calibration")
    calibration = list(trials(prepare(photos, ck, yunet, sface)["calibration"]))
    threshold = calibrate(calibration)
    test = annotations("deepface_test_annotations.json", "test")
    for field in ("event", "sha256"):
        if {p[field] for p in photos} & {p[field] for p in test}:
            raise ValueError(f"Partitions en commun : {field}")
    if {f["person"] for p in photos for f in p["faces"]} & {f["person"] for p in test for f in p["faces"]}:
        raise ValueError("Personne commune aux deux partitions")

    cpu = list(trials(prepare(test, cl, yunet, sface)["test"]))
    with TemporaryDirectory() as profile:
        cuda = list(trials(prepare(test, cl, yunet, sface, cuda_profile=Path(profile))["test"]))
    for left, right in zip(cpu, cuda, strict=True):
        for field in ("reference", "person", "event"):
            if left[field] != right[field]:
                raise ValueError("Paires CPU et CUDA différentes")
        if (left["score"] is None) != (right["score"] is None) or summary([left], threshold) != summary([right], threshold):
            raise ValueError("Détection ou décision différente sur CUDA")
    return dict(threshold=threshold, calibration=summary(calibration, threshold),
                cpu=summary(cpu, threshold), cuda=summary(cuda, threshold),
                per_reference={ref: summary([p for p in cpu if p["reference"] == ref], threshold)
                               for ref in sorted({p["reference"] for p in cpu})}, cpu_trials=cpu, cuda_trials=cuda)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("ck", "cl", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    print(json.dumps(measure(**vars(parser.parse_args())), indent=2, allow_nan=False))
