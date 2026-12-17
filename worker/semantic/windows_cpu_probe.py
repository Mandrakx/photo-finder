"""SRC-001 reference forward pass for fixed SigLIP 2 Base/16-224 weights, under Windows LPAC."""

import hashlib
import json
import os
import struct
from pathlib import Path

os.environ["OPENBLAS_NUM_THREADS"] = "2"
CASES = {
    "astronaut": "portrait d’une astronaute",
    "chelsea": "le visage d’un chat",
    "coffee": "une tasse de café",
}


def run(compare_corpus=None):
    import numpy as np
    from PIL import Image
    from tokenizers import Tokenizer

    reference = json.loads(Path("results.json").read_bytes())
    weights = Path("model.safetensors")
    expected = {
        "model.safetensors": reference["model_sha256"]["model.safetensors"],
        "tokenizer.json": reference["model_sha256"]["tokenizer.json"],
    }
    if compare_corpus is not None:
        from evaluation_corpus import FILES, corpus

        for name in FILES:
            expected[Path("samples") / name] = reference["samples_sha256"][name]
    else:
        for case in CASES:
            name = case + ".png"
            expected[name] = reference["samples_sha256"][name]
    for name, checksum in expected.items():
        with open(name, "rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != checksum:
                raise ValueError("input digest")
    with weights.open("rb") as stream:
        (length,) = struct.unpack("<Q", stream.read(8))
        layout = json.loads(stream.read(length))
    mapped = np.memmap(weights, mode="r", dtype=np.uint8)

    def w(name):
        tensor = layout[name]
        if tensor["dtype"] != "F32":
            raise ValueError("tensor type")
        return np.ndarray(
            tensor["shape"],
            dtype="<f4",
            buffer=mapped,
            offset=8 + length + tensor["data_offsets"][0],
        )

    def linear(x, layer):
        return x @ w(layer + ".weight").T + w(layer + ".bias")

    def norm(x, layer):
        centered = x - x.mean(axis=-1, keepdims=True)
        return centered / np.sqrt(
            (centered**2).mean(axis=-1, keepdims=True) + 1e-6
        ) * w(layer + ".weight") + w(layer + ".bias")

    def mlp(x, layer):
        x = linear(x, layer + ".fc1")
        x = (
            0.5
            * x
            * (1 + np.tanh(np.float32(0.7978845608028654) * (x + 0.044715 * x**3)))
        )
        return linear(x, layer + ".fc2")

    def attend(q, k, v):
        def heads(x):
            return x.reshape(-1, 12, 64).transpose(1, 0, 2)

        scores = (heads(q) * 0.125) @ heads(k).transpose(0, 2, 1)
        probs = np.exp(scores - scores.max(axis=-1, keepdims=True))
        return (
            ((probs / probs.sum(axis=-1, keepdims=True)) @ heads(v))
            .transpose(1, 0, 2)
            .reshape(-1, 768)
        )

    def encode(x, branch):
        for index in range(12):
            layer = f"{branch}.encoder.layers.{index}"
            hidden = norm(x, layer + ".layer_norm1")
            prefix = layer + ".self_attn."
            q, k, v = (
                linear(hidden, prefix + part + "_proj") for part in ("q", "k", "v")
            )
            x = x + linear(attend(q, k, v), prefix + "out_proj")
            x = x + mlp(norm(x, layer + ".layer_norm2"), layer + ".mlp")
        return x

    def image_vector(image):
        rgb = np.asarray(
            image.convert("RGB").resize((224, 224), Image.Resampling.BILINEAR),
            dtype=np.float32,
        )
        normalized = (rgb / 255.0 - 0.5) / 0.5
        patches = (
            normalized.reshape(14, 16, 14, 16, 3)
            .transpose(0, 2, 4, 1, 3)
            .reshape(196, -1)
        )
        emb = "vision_model.embeddings."
        x = patches @ w(emb + "patch_embedding.weight").reshape(768, -1).T
        x += w(emb + "patch_embedding.bias") + w(emb + "position_embedding.weight")
        x = norm(encode(x, "vision_model"), "vision_model.post_layernorm")
        head = "vision_model.head."
        qw, kw, vw = np.split(w(head + "attention.in_proj_weight"), 3)
        qb, kb, vb = np.split(w(head + "attention.in_proj_bias"), 3)
        q = w(head + "probe").reshape(1, 768) @ qw.T + qb
        x = linear(attend(q, x @ kw.T + kb, x @ vw.T + vb), head + "attention.out_proj")
        pooled = x + mlp(norm(x, head + "layernorm"), head + "mlp")
        return pooled.ravel() / np.linalg.norm(pooled)

    tokenizer = Tokenizer.from_file("tokenizer.json")
    tokenizer.enable_padding(
        length=64, pad_id=tokenizer.token_to_id("<pad>"), pad_token="<pad>"
    )

    def text_vector(phrase):
        ids = tokenizer.encode(phrase).ids
        x = w("text_model.embeddings.token_embedding.weight")[ids] + w(
            "text_model.embeddings.position_embedding.weight"
        )
        x = norm(encode(x, "text_model"), "text_model.final_layer_norm")
        pooled = linear(x[-1], "text_model.head")
        return pooled / np.linalg.norm(pooled)

    if compare_corpus is not None:
        return compare_corpus(corpus(Path("samples")), reference, image_vector, text_vector)

    images = []
    for case in CASES:
        with Image.open(case + ".png") as image:
            images.append(image_vector(image))
    vectors = np.stack(images)
    results = []
    for case, phrase in CASES.items():
        scores = vectors @ text_vector(phrase)
        row = next(r for r in reference["rankings"] if r["query"] == phrase)
        expected_score = dict(row["cosine_top10"])[case + "/base"]
        results.append(
            {
                "target": case,
                "top": list(CASES)[int(scores.argmax())],
                "cosine": float(scores[list(CASES).index(case)]),
                "reference": expected_score,
            }
        )
    return {
        "ok": all(
            r["top"] == r["target"] and abs(r["cosine"] - r["reference"]) < 0.0001
            for r in results
        ),
        "numpy": np.__version__,
        "results": results,
    }


if __name__ == "__main__":
    try:
        print(json.dumps(run()))
    except Exception as error:
        print(json.dumps({"ok": False, "error": type(error).__name__}))
