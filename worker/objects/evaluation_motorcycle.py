"""OBJ-001-F. Paire stéréo, occultation et témoin négatif sous Windows LPAC."""

import json
import sys
from pathlib import Path

SAMPLES = {
    "motorcycle_left.png": "db18e9c4157617403c3537a6ba355dfeafe9a7eabb6b9b94cb33f6525dd49179",
    "motorcycle_right.png": "5fc913ae870e42a4b662314bc904d1786bcad8e2f0b9b67dba5a229406357797",
    "grass.png": "b6b6022426b38936c43a4ac09635cd78af074e90f42ffa8227ac8b7452d39f89",
}

# Inspection des copies avant inférence. Coordonnées xyxy, bords droit et inférieur exclus.
TRUTH = {
    "motorcycle_left.png": [("motorbike", (88, 30, 686, 453))],
    "motorcycle_right.png": [("motorbike", (44, 30, 630, 453))],
    "grass.png": [],
}


def motorcycle_cases(root, Image, reference):
    directory = root / "motorcycle-samples"
    reference.verify_files(directory, SAMPLES)
    images = {}
    truth = dict(TRUTH)
    for name in SAMPLES:
        with Image.open(directory / name) as image:
            images[name] = image.convert("RGB")
    masked = images["motorcycle_left.png"].copy()
    masked.paste((86, 89, 92), (250, 0, 495, masked.height))
    images["masked-left"] = masked
    truth["masked-left"] = truth["motorcycle_left.png"]
    return images, truth


if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from evaluation_native import evaluate

    print(json.dumps(evaluate(motorcycle_cases, classes={"motorbike"}), allow_nan=False))
