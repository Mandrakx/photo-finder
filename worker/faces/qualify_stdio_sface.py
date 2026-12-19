"""Qualifier le worker SFace sur les JPEG en mémoire de l'album isolé U04-A.

Arguments : racine du worker préparé (worker/, contracts/, yunet/, sface/),
album.json et dossier des copies. Émet le corpus pour la recette du catalogue.
Exécuter avec le Python du runtime facial.
"""

import argparse
import json
import subprocess
import sys
from io import BytesIO
from pathlib import Path
from uuid import uuid4

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.qualify_resolution import iou, manifest
from faces.stdio_detector import LANDMARKS


def infer(runtime, jpeg, model, version, token, regions=None):
    item_id = "detected" if regions is None else next(iter(regions))
    request = dict(version=1, id="qualify", method="infer", params=dict(
        model=model, model_version=version, items=[dict(item_id=item_id, input_ref=token)],
    ))

    def frame(value):
        return json.dumps(value).encode() + b"\n"

    prelude = b"" if regions is None else frame(regions)
    command = [str(runtime.resolve() / "python.exe"), "-I", "-B", "-S", "-c",
               "import sys,runpy;sys.path.insert(0,'worker');runpy.run_module('core',run_name='__main__')",
               "--stdio", f"--{model}-preview", token, str(len(jpeg))]
    result = subprocess.run(command, cwd=runtime, input=jpeg + prelude + frame(request),
                            stdout=subprocess.PIPE, check=True, timeout=60)
    reply = json.loads(result.stdout)["result"]
    item, = reply["items"]
    if reply["model_version"] != version or item["item_id"] != item_id:
        raise ValueError("Réponse du worker pour un autre cadre ou une autre version.")
    return item["output"]


def encode_album(runtime, annotations, copies):
    rows = []
    before = manifest(copies)
    try:
        for photo in annotations:
            name = photo["file"]
            if before[name][2] != photo["sha256"]:
                raise ValueError(f"Copie inattendue : {name}")
            with Image.open(copies / name) as image:
                width, height = image.size
                preview = BytesIO()
                image.convert("RGB").save(preview, format="JPEG", quality=90)
            token = str(uuid4())
            jpeg = preview.getvalue()
            faces = infer(runtime, jpeg, "yunet", "2023mar", token)["faces"]
            annotation, = photo["faces"]

            def matches(face):
                x, y = face["x"] * width, face["y"] * height
                box = (x, y, x + face["width"] * width, y + face["height"] * height)
                return iou(annotation["box"], box) >= 0.5

            face, = filter(matches, faces)
            points = [face["landmarks"][key] for key in LANDMARKS]
            regions = {str(uuid4()): [[p["x"], p["y"]] for p in points]}
            output = infer(runtime, jpeg, "sface", "2021dec", token, regions)
            rows.append(dict(person=annotation["person"], role=annotation["role"],
                             event=photo["event"], embedding=output["embedding"]))
    finally:
        if manifest(copies) != before:
            raise RuntimeError("Manifeste des copies modifié.")
    return dict(calibration=[], test=rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("runtime", "annotations", "copies"):
        parser.add_argument(argument, type=Path)
    args = parser.parse_args()
    annotations = json.loads(args.annotations.read_text(encoding="utf-8"))
    print(json.dumps(encode_album(args.runtime, annotations, args.copies), allow_nan=False))
