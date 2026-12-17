"""OBJ-001-J. Avion en vol et occultation centrale sous Windows LPAC."""

import json
import sys
from pathlib import Path

SAMPLES = {
    "airplane.png": "e03135aac30312f26fa878690b9a9017d741f91e7e713a0629e74b9cba068371",
    "grass.png": "b6b6022426b38936c43a4ac09635cd78af074e90f42ffa8227ac8b7452d39f89",
}

# Annotation de l'avion entier avant inférence, xyxy dans l'image de 512 × 512.
AIRPLANE = [("aeroplane", (26, 128, 484, 293))]
TRUTH = {"airplane.png": AIRPLANE, "masked-airplane": AIRPLANE, "grass.png": []}


def airplane_cases(root, Image, reference):
    directory = root / "airplane-samples"
    reference.verify_files(directory, SAMPLES)
    images = {}
    for name in SAMPLES:
        with Image.open(directory / name) as image:
            images[name] = image.convert("RGB")
    masked = images["airplane.png"].copy()
    masked.paste((86, 89, 92), (194, 0, 324, masked.height))
    images["masked-airplane"] = masked
    return images, TRUTH


if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from evaluation_native import evaluate

    print(json.dumps(evaluate(airplane_cases, classes={"aeroplane"}), allow_nan=False))
