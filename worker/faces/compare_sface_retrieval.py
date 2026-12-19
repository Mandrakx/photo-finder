"""Comparer OpenCV CPU et CUDA sur un test annoté, à un point de fonctionnement figé."""

import argparse
import json
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.prepare_sface_corpus import prepare
from faces.qualify_sface_retrieval import counts, rank, rank_identities

THRESHOLDS = {"CD": 0.7436547226662471, "CK": 0.6926433019820208}
MARGIN = 0.509485483506866


def describe(scores, threshold):
    order = [identity for _, identity in scores]
    if not order:
        return dict(order=[], proposed=None, score=None, margin=None)
    score, identity = scores[0]
    gap = score - scores[1][0]
    proposed = identity if score >= threshold and gap >= MARGIN else None
    return dict(order=order, proposed=proposed, score=score, margin=gap)


def compare(copies, yunet, sface, annotations=None, *, operating_point="CD"):
    threshold = THRESHOLDS[operating_point]
    photos = []
    if annotations is None:
        annotations = [Path(__file__).with_name(f"{name}_test_annotations.json")
                       for name in ("apollo", "astronaut", "navy", "kelly", "gemini")]
    for path in annotations:
        photos.extend(json.loads(path.read_text(encoding="utf-8")))
    cpu = prepare(photos, copies, yunet, sface)["test"]
    with TemporaryDirectory() as profile:
        cuda = prepare(photos, copies, yunet, sface, cuda_profile=Path(profile))["test"]
    queries = []
    for left, right in zip(rank_identities(cpu), rank_identities(cuda), strict=True):
        if left[:2] != right[:2]:
            raise ValueError("Requêtes différentes entre moteurs")
        queries.append(dict(person=left[0], cpu=describe(left[2], threshold), cuda=describe(right[2], threshold)))
    return dict(threshold=threshold, margin=MARGIN, queries=queries,
                cpu=counts(rank(cpu), threshold, MARGIN), cuda=counts(rank(cuda), threshold, MARGIN))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("copies", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--annotations", type=Path, nargs="+", help="Fichiers du test à comparer")
    parser.add_argument("--operating-point", choices=THRESHOLDS, default="CD")
    args = parser.parse_args()
    report = compare(args.copies, args.yunet, args.sface, args.annotations, operating_point=args.operating_point)
    print(json.dumps(report, indent=2))
    if any(q["cpu"][key] != q["cuda"][key] for q in report["queries"] for key in ("order", "proposed")):
        raise SystemExit("Divergence de classement ou de proposition")
