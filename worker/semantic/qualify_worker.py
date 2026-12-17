"""Rejoue SRC-001 sur une copie préparée du runtime Python embarqué."""

import hashlib
import json
import os
import subprocess
import sys
from io import BytesIO, StringIO
from pathlib import Path
from uuid import uuid4

import numpy as np
import onnxruntime as ort
from PIL import Image

from core.stdio import encode, serve
from semantic.stdio_encoder import ARTIFACTS, MODEL_ID, PROVIDER, REVISION, SiglipEncoder
from semantic.vector_payload import read_payload_json


MODEL = {"model": MODEL_ID, "model_version": REVISION}


def frame(request_id, method, params):
    return encode({"version": 1, "id": request_id, "method": method, "params": params}) + b"\n"


def infer_frame(request_id, *items):
    return frame(request_id, "infer", {**MODEL, "items": list(items)})


def checked_vector(item):
    record = read_payload_json(json.dumps(item["output"]))
    if (record["model_id"], record["revision"]) != (MODEL_ID, REVISION):
        raise ValueError("Provenance du vecteur inattendue.")
    return record


def corpus_report(runtime, images, reference):
    from windows_full_corpus import compare

    previews = {f"view-{index}": image for index, image in enumerate(images.values())}
    backend = SiglipEncoder(runtime / "siglip2", previews)
    tokens = iter(previews)

    def vector(item):
        output = BytesIO()
        request = infer_frame("corpus", {"item_id": "vector", **item})
        if serve(BytesIO(request), output, StringIO(), backend=backend):
            raise RuntimeError("Échec du protocole du worker.")
        reply = json.loads(output.getvalue())
        return checked_vector(reply["result"]["items"][0])["vector"]

    return compare(images, reference, lambda _: vector({"input_ref": next(tokens)}),
                   lambda phrase: vector({"text": phrase}))


def cli(runtime, args, data):
    bootstrap = "import sys,runpy;sys.path.insert(0,'worker');runpy.run_module('core',run_name='__main__')"
    env = {"SystemRoot": os.environ["SystemRoot"], "PATH": os.path.join(os.environ["SystemRoot"], "System32")}
    reply = subprocess.run(
        [sys.executable, "-I", "-B", "-S", "-u", "-c", bootstrap, "--stdio", *args],
        cwd=runtime, env=env, input=data, capture_output=True, check=True, timeout=90,
    )
    if reply.stderr:
        raise RuntimeError(reply.stderr.decode("utf-8", errors="replace"))
    return [json.loads(line) for line in reply.stdout.splitlines()]


def cli_check(runtime, image):
    text = {"item_id": "text", "text": "une plage de jour sous un ciel bleu"}
    token = str(uuid4())
    image_request = {"item_id": "image", "input_ref": token}
    jpeg = BytesIO()
    image.save(jpeg, format="JPEG")
    payload = jpeg.getvalue()
    hello = frame("hello", "hello", {})
    reply = cli(
        runtime, ["--siglip2-preview", token, str(len(payload))],
        payload + hello
        + infer_frame("mixed", image_request, text,
                      {"item_id": "unknown", "input_ref": str(uuid4())},
                      {"item_id": "long", "text": "une plage " * 100})
        + infer_frame("replay", image_request),
    )
    text_only = cli(runtime, ["--siglip2"], hello + infer_frame("text", text, image_request))
    for greeting in (reply[0], text_only[0]):
        if greeting != {"version": 1, "id": "hello", "result": {
            "versions": [1], "models": [MODEL], "devices": [PROVIDER],
        }}:
            raise ValueError("Négociation SigLIP 2 inattendue.")
    if [row["id"] for row in reply] != ["hello", "mixed", "replay"]:
        raise ValueError("Réponses du worker mal corrélées.")
    img, txt, unknown, long = reply[1]["result"]["items"]
    if [item["item_id"] for item in (img, txt, unknown, long)] != ["image", "text", "unknown", "long"]:
        raise ValueError("Vecteurs ou erreurs mal associés.")
    standalone_text, refused_image = text_only[1]["result"]["items"]
    for item in (unknown, long, refused_image):
        if item["error"]["code"] != "INVALID_REQUEST":
            raise ValueError("Erreur individuelle attendue.")
    image_record, text_record = checked_vector(img), checked_vector(txt)
    if not np.array_equal(text_record["vector"], checked_vector(standalone_text)["vector"]):
        raise ValueError("Le vecteur texte varie selon le mode de lancement.")
    if img != reply[2]["result"]["items"][0]:
        raise ValueError("Le vecteur ou la clé a changé au rejeu du même aperçu.")
    return float(image_record["vector"] @ text_record["vector"])


def sample_manifest(samples):
    files = {}
    for path in sorted(samples.iterdir()):
        info = path.stat()
        with path.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        files[path.name] = (info.st_size, info.st_mtime_ns, digest)
    return files


def main():
    from evaluation_corpus import FILES, corpus

    runtime = Path(sys.executable).resolve().parent
    qualification = Path(__file__).resolve().parent
    samples = qualification / "samples"
    reference = json.loads((qualification / "results.json").read_bytes())
    before = sample_manifest(samples)
    if {name: data[2] for name, data in before.items()} != {
        name: reference["samples_sha256"][name] for name in FILES
    }:
        raise ValueError("Empreintes des copies de qualification inattendues.")
    images = corpus(samples)
    report = corpus_report(runtime, images, reference)
    cosine = cli_check(runtime, images["beach-day/base"])
    if sample_manifest(samples) != before:
        raise ValueError("Le manifeste des copies a changé.")
    if not report["ok"]:
        raise ValueError("Divergence avec les classements de référence.")
    print(json.dumps({**report, "provider": PROVIDER, "onnxruntime": ort.__version__,
                      "python": sys.version.split()[0], "artifacts": ARTIFACTS,
                      "jpeg_text_cosine": cosine, "sample_manifest_unchanged": True}, ensure_ascii=True))


if __name__ == "__main__":
    main()
