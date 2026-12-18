"""Recette CPU FAC-001 sur deux scènes réelles du jeu de copies OBJ-005-A."""

import argparse
import hashlib
import json
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.qualify_resolution import manifest, measure


# Annotations manuelles en pixels source (gauche, haut, droite, bas).
# Seuls les visages discernables sont annotés. À droite du bus, la tête
# coupée par le bord est vue de dos. Les spectateurs du stade sont flous.
SCENES = {
    "zidane.jpg": (
        "calibration",
        "16d73869e3267a7d4ed00de8e860833bd1657c1b252e94c0c348277adc7b6edb",
        [(504, 247, 665, 451), (896, 96, 1057, 292)],
    ),
    "bus.jpg": (
        "test",
        "c02019c4979c191eb739ddd944445ef408dad5679acab6fd520ef9d434bfbc63",
        [(104, 418, 155, 475), (264, 422, 308, 481)],
    ),
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path, help="Dossier de copies OBJ-005-A")
    parser.add_argument("model", type=Path)
    args = parser.parse_args()
    with TemporaryDirectory(prefix="photo-finder-u03-groupes-") as directory:
        copies = Path(directory)
        annotations = {}
        for name, (split, digest, boxes) in SCENES.items():
            contents = (args.samples / name).read_bytes()
            if hashlib.sha256(contents).hexdigest() != digest:
                raise ValueError(f"Copie de recette inattendue : {name}")
            (copies / name).write_bytes(contents)
            annotations[name] = (split, boxes)

        # Variante de la même scène de test, comptée séparément. La réduction
        # uniforme conserve les voisinages et donne deux cadres de moins de 32 px.
        with Image.open(copies / "bus.jpg") as bus:
            canvas = Image.new("RGB", (1024, 540), "#686868")
            canvas.paste(bus.resize((405, 540), Image.Resampling.LANCZOS))
            canvas.save(copies / "bus-reduit.png")
        annotations["bus-reduit.png"] = (
            "test-reduit", [tuple(v / 2 for v in box) for box in SCENES["bus.jpg"][2]]
        )

        before = manifest(copies)
        for width in (512, 1024):
            for name, (split, boxes) in annotations.items():
                result = measure(copies / name, boxes, width, args.model)
                print(json.dumps({"image": name, "lot": split, **result}))
            if manifest(copies) != before:
                raise RuntimeError(f"Manifeste modifié après la passe à {width} px")
        print("Manifestes des trois copies identiques après chaque passe.")


if __name__ == "__main__":
    main()
