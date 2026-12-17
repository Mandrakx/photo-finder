"""OBJ-001-L. Deux F/A-18 en formation, occultation et ciel sans avion."""

import json
import sys
from pathlib import Path

FILENAME = "formation.jpg"
SHA256 = "a4282818b36f9f3eb8389a83bddfbe0a419c9bf5b8cde162cc23ae78c0e224b7"
# Boîtes xyxy des deux avions entiers dans NASA ED07-0294-03 (1280 × 1024).
PLANES = [("aeroplane", (278, 271, 909, 506)), ("aeroplane", (295, 631, 875, 828))]
TRUTH = {"formation": PLANES, "masked-lower": PLANES, "empty-sky": []}


def formation_cases(root, Image, reference):
    directory = root / "formation-samples"
    reference.verify_files(directory, {FILENAME: SHA256})
    with Image.open(directory / FILENAME) as source:
        image = source.convert("RGB")
    masked = image.copy()
    masked.paste((86, 89, 92), (580, 600, 685, 850))
    return {
        "formation": image,
        "masked-lower": masked,
        "empty-sky": image.crop((0, 0, 1280, 235)),
    }, TRUTH


if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from evaluation_native import evaluate

    print(json.dumps(evaluate(formation_cases, classes={"aeroplane"}), allow_nan=False))
