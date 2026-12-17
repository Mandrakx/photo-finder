"""Export and check the fixed-shape SigLIP 2 encoders for V1 qualification."""

import argparse
import hashlib
import json
import tempfile
from pathlib import Path

import numpy as np
import onnx
import onnxruntime as ort
import torch
from safetensors.torch import load_file
from transformers import SiglipConfig, SiglipModel


HERE = Path(__file__).resolve().parent


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


class Encoder(torch.nn.Module):
    def __init__(self, encoder):
        super().__init__()
        self.encoder = encoder

    def forward(self, inputs):
        pooled = self.encoder(inputs, return_dict=True).pooler_output
        return torch.nn.functional.normalize(pooled, dim=-1)


def export(encoder, name, example, folder):
    encoder = Encoder(encoder).eval()
    path = folder / (name + ".onnx")
    torch.onnx.export(
        encoder, example, str(path), input_names=[name], output_names=["embedding"],
        opset_version=17, dynamo=False,
    )
    onnx.checker.check_model(str(path))
    options = ort.SessionOptions()
    options.intra_op_num_threads = 2
    session = ort.InferenceSession(str(path), options, providers=["CPUExecutionProvider"])
    # Validate a different input from the one used by the tracer.
    probe = example.flip([-1]).contiguous()
    expected = encoder(probe).numpy()
    (actual,) = session.run(["embedding"], {name: probe.numpy()})
    if actual.shape != (1, 768) or not np.isfinite(actual).all():
        raise ValueError(f"invalid {name} embedding")
    np.testing.assert_allclose(actual, expected, rtol=0, atol=1e-5)
    return {"file": path.name, "sha256": digest(path), "bytes": path.stat().st_size,
            "max_abs_error": float(np.max(np.abs(actual - expected)))}


@torch.no_grad()
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("config", type=Path)
    parser.add_argument("weights", type=Path)
    args = parser.parse_args()
    reference = json.loads((HERE / "results.json").read_bytes())
    for path, key in [(args.config, "config.json"), (args.weights, "model.safetensors")]:
        if digest(path) != reference["model_sha256"][key]:
            raise ValueError(f"unexpected SHA-256 for {key}")

    config = SiglipConfig.from_json_file(str(args.config))
    config._attn_implementation = "eager"
    model = SiglipModel(config).eval()
    model.load_state_dict(load_file(str(args.weights)), strict=True)
    torch.set_num_threads(2)
    torch.backends.mha.set_fastpath_enabled(False)
    target = HERE.parents[1] / "target"
    if target.resolve(strict=True) != target:
        raise ValueError("redirected qualification directory")
    folder = Path(tempfile.mkdtemp(prefix="src001d-onnx-", dir=target))
    print(folder, flush=True)
    pixels = torch.linspace(-1, 1, 3 * 224 * 224).reshape(1, 3, 224, 224)
    tokens = torch.arange(64).reshape(1, 64)
    report = {
        "revision": reference["revision"],
        "opset": 17,
        "encoders": [
            export(model.vision_model, "pixel_values", pixels, folder),
            export(model.text_model, "input_ids", tokens, folder),
        ],
    }
    with (folder / "manifest.json").open("x", encoding="utf-8") as stream:
        json.dump(report, stream, indent=2)
    print(json.dumps(report))


if __name__ == "__main__":
    main()
