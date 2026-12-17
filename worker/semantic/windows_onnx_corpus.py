"""SRC-001-E. Qualify the pinned ONNX encoders on the Windows LPAC corpus."""

import hashlib
import json
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parent
GRAPHS = {
    "pixel_values.onnx": "37ec3aebbc791f1d65022796719a1202a5d87a09f5f96b015079894947bc0615",
    "input_ids.onnx": "7a12dde4eec97824d3063625fce30bbafd3479eddc28e6196fdbe8c2111a06b1",
}


def run(*, optimize=True):
    import numpy as np
    import onnxruntime as ort
    from PIL import Image
    from tokenizers import Tokenizer
    from evaluation_corpus import FILES, corpus
    from windows_full_corpus import compare

    reference = json.loads((ROOT / "results.json").read_bytes())
    inputs = {**GRAPHS, "tokenizer.json": reference["model_sha256"]["tokenizer.json"]}
    inputs.update({f"samples/{name}": reference["samples_sha256"][name] for name in FILES})
    for name, expected in inputs.items():
        with (ROOT / name).open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
                raise ValueError(f"unexpected SHA-256 for {name}")

    ort.disable_telemetry_events()
    options = ort.SessionOptions()
    options.intra_op_num_threads = 2
    options.graph_optimization_level = (
        ort.GraphOptimizationLevel.ORT_ENABLE_ALL if optimize
        else ort.GraphOptimizationLevel.ORT_DISABLE_ALL
    )
    provider = "CPUExecutionProvider"

    def session(name):
        encoder = ort.InferenceSession(str(ROOT / name), options, providers=[provider])
        encoder.disable_fallback()
        if encoder.get_providers() != [provider]:
            raise RuntimeError("unexpected execution provider")
        return encoder

    vision = session("pixel_values.onnx")
    text = session("input_ids.onnx")
    tokenizer = Tokenizer.from_file(str(ROOT / "tokenizer.json"))
    tokenizer.enable_padding(length=64, pad_id=tokenizer.token_to_id("<pad>"), pad_token="<pad>")

    def image_vector(image):
        rgb = image.convert("RGB").resize((224, 224), Image.Resampling.BILINEAR)
        pixels = (np.asarray(rgb, dtype=np.float32) / 255.0 - 0.5) / 0.5
        tensor = np.ascontiguousarray(pixels.transpose(2, 0, 1)[None])
        return vision.run(["embedding"], {"pixel_values": tensor})[0][0]

    def text_vector(phrase):
        ids = np.asarray([tokenizer.encode(phrase).ids], dtype=np.int64)
        return text.run(["embedding"], {"input_ids": ids})[0][0]

    report = compare(corpus(ROOT / "samples"), reference, image_vector, text_vector)
    return {**report, "onnxruntime": ort.__version__, "provider": provider,
            "graph_optimizations": optimize}


if __name__ == "__main__":
    sys.path.insert(0, str(ROOT))
    try:
        print(json.dumps(run()))
    except Exception as error:
        print(json.dumps({"ok": False, "error": str(error)}))
