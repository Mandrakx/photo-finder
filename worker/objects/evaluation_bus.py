"""Cas OBJ-001-E. Coordonnées xyxy dans les pixels des copies décodées."""

import json
import sys
from pathlib import Path

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))

from evaluation_independent import independent_cases
from evaluation_native import open_detector


def bus_cases(root, Image, reference):
    images, _ = independent_cases(root, Image, reference)
    # Boîte visible annotée sur la copie 810 × 1080, avant lecture des sorties.
    bus_box = (0, 228, 809, 755)
    truth = {name: [] for name in images}
    for name in ("bus.jpg", "masked-bus.jpg"):
        truth[name] = [("bus", bus_box)]

    covered = images["bus.jpg"].copy()
    covered.paste((86, 89, 92), (250, 225, 550, 755))
    images["bus-central-mask"] = covered
    truth["bus-central-mask"] = [("bus", bus_box)]

    # Réduction exacte au cinquième. Le canevas vide est le témoin apparié.
    canvas = Image.new("RGB", (810, 1080), (86, 89, 92))
    images["empty-canvas"] = canvas
    truth["empty-canvas"] = []
    small = canvas.copy()
    small.paste(images["bus.jpg"].resize((162, 216), Image.Resampling.BILINEAR), (324, 432))
    images["bus-one-fifth"] = small
    truth["bus-one-fifth"] = [("bus", (324, 478, 486, 583))]
    return images, truth


def evaluate(root):
    with open_detector(root) as (infer, metadata):
        from PIL import Image
        import reference

        images, truth = bus_cases(root, Image, reference)
        views = {}
        for name, image in images.items():
            buses = [row for row in infer(image) if row["class"] == "bus"]
            views[name] = {
                "truth": truth[name],
                "detections": buses,
                "counts": reference.score_image(buses, truth[name], classes={"bus"}),
            }
    return dict(ok=True, **metadata, images=views)


if __name__ == "__main__":
    print(json.dumps(evaluate(Path(__file__).resolve().parent), allow_nan=False))
