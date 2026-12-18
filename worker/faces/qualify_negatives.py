"""Compter les fausses détections YuNet sur six témoins sans visage (FAC-001)."""

import argparse
import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.qualify_profile import detections
from faces.qualify_resolution import manifest


# Copies OBJ-005-B inspectées à vue et fixées avant comparaison des seuils.
SCENES = (
    ("fleurs", "da392c5472279e42.jpg", "fe35ed8a52687c8fd2cf045a888ecbd26714af3f1d496ac8ff6a87d922b801f7"),
    ("orgue", "03f788657b8d305f.jpg", "0d42673562f17d14a2367d7118b6fe38b8ad089a0fcdc3c5ecfc47e544d2e8a6"),
    ("falafels", "f9a75d05d5c1296b.jpg", "2140b24d0fb370d1bc380be97bf579dde127a2e56414a0935c6766902475f990"),
    ("voiture miniature", "e99e8ade01c6eb1a.jpg", "67c0822cfff8f6d8ade8be6fe5d8947ec6563a1e43f2a96ec229b7b1c47cfbcd"),
    ("sol rocheux", "213a43d222c13926.jpg", "f37e725651e6709565e7b4e71ec8b78e1d5c0a7148f2e5270ab23a60ffe6408e"),
    ("pare-brise", "0cf265147fdbc7aa.jpg", "e70589ffd4fa6bd950acd8cb18bf29f405bbabac0b893276a6b29efabf07c49d"),
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("model", type=Path)
    args = parser.parse_args()
    before = manifest(args.samples)
    for _, name, digest in SCENES:
        if before[name][2] != digest:
            raise ValueError(f"Copie différente de celle annotée : {name}")
    for scene, name, _ in SCENES:
        with Image.open(args.samples / name) as image:
            source = image.convert("RGB")
        for width in (384, 512, source.width):
            for threshold in (0.90, 0.75):
                count = sum(1 for _ in detections(source, width, args.model, threshold))
                if manifest(args.samples) != before:
                    raise RuntimeError(f"Manifeste modifié après {scene} à {width} px")
                print(json.dumps(dict(scene=scene, width=width, score_threshold=threshold, false_positives=count)))


if __name__ == "__main__":
    main()
