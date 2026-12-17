"""OBJ-001-B. Entrée LPAC pour les copies indépendantes, annotations figées avant inférence."""

import json
import sys
from pathlib import Path

SAMPLES = {
    "bus.jpg": "c02019c4979c191eb739ddd944445ef408dad5679acab6fd520ef9d434bfbc63",
    "zidane.jpg": "16d73869e3267a7d4ed00de8e860833bd1657c1b252e94c0c348277adc7b6edb",
    "grace_hopper.jpg": "a8ca6d734765703b09728ab47fe59f473d93ae3967fc24c7c0288c3c7adb7130",
    "flower.jpg": "a77f6ec41e353afdf8bdff2ea981b2955535d8d83294f8cfa49cf4e423dd5638",
    "brick.png": "7966caf324f6ba843118d98f7a07746d22f6a343430add0233eca5f6eaaa8fcf",
}

# Boîtes visibles xyxy en pixels, dans les cinq catégories du témoin historique.
TRUTH = {
    "bus.jpg": [("person", (49, 390, 247, 904)), ("person", (220, 395, 348, 855)),
                ("person", (666, 385, 810, 877)), ("person", (0, 545, 65, 875))],
    "zidane.jpg": [("person", (125, 195, 1150, 720)), ("person", (737, 38, 1146, 720))],
    "grace_hopper.jpg": [("person", (11, 20, 512, 600))],
    "flower.jpg": [],
    "brick.png": [],
}

# Masques intérieurs à la boîte de référence, appliqués aux pixels en mémoire.
MASKS = {
    "bus.jpg": (52, 524, 196, 666),
    "zidane.jpg": (865, 82, 1028, 245),
    "grace_hopper.jpg": (150, 110, 371, 274),
}


def independent_cases(root, image_module, reference):
    samples = root / "independent-samples"
    reference.verify_files(samples, SAMPLES)
    images = {}
    truth = dict(TRUTH)
    for name in SAMPLES:
        with image_module.open(samples / name) as image:
            images[name] = image.convert("RGB")
    for name, box in MASKS.items():
        masked = images[name].copy()
        masked.paste((86, 89, 92), box)
        images["masked-" + name] = masked
        truth["masked-" + name] = TRUTH[name]
    return images, truth


if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import evaluation_native

    print(json.dumps(evaluation_native.evaluate(independent_cases), allow_nan=False))
