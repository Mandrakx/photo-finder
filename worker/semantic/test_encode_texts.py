import hashlib
import json
import os
import sys
from io import BytesIO, StringIO
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from semantic.encode_texts import (  # noqa: E402
    DIMENSION, SEQUENCE_LENGTH, TextLengthError, check_compatible, encode_text, invalidation_key,
    is_stale, load_tokenizer,
)



class FakeTokenizer:
    class _Enc:
        def __init__(self, ids):
            self.ids = ids

    def encode(self, phrase):
        ids = [ord(c) % 997 for c in phrase][:SEQUENCE_LENGTH]
        return self._Enc(ids + [0] * (SEQUENCE_LENGTH - len(ids)))


class FakeSession:
    def __init__(self, dim=DIMENSION):
        self.w = np.random.default_rng(0).standard_normal((SEQUENCE_LENGTH, dim)).astype(np.float32)

    def run(self, names, feeds):
        assert names == ["embedding"]
        ids = feeds["input_ids"]
        assert ids.dtype == np.int64 and ids.shape == (1, SEQUENCE_LENGTH)
        return [ids.astype(np.float32) @ self.w * 3.0]


def enc(phrase, model_id="siglip2", revision="r1"):
    return encode_text(phrase, FakeSession(), FakeTokenizer(), model_id, revision)


def image_record(model_id="siglip2", revision="r1", dim=DIMENSION):
    return {"vector": np.ones(dim, dtype=np.float32), "model_id": model_id, "revision": revision}


def test_normalized_and_identified():
    r = enc("un chat sur un canapé")
    assert r["vector"].dtype == np.float32 and r["vector"].shape == (DIMENSION,)
    assert abs(float(np.linalg.norm(r["vector"])) - 1.0) < 1e-6
    assert (r["model_id"], r["revision"]) == ("siglip2", "r1")


def test_unchanged_phrase_same_vector_and_key():
    a, b = enc("à la plage"), enc("à la plage")
    assert np.array_equal(a["vector"], b["vector"]) and a["key"] == b["key"]
    assert not is_stale(a["key"], "à la plage", "siglip2", "r1")


def test_changes_invalidate_key():
    k = invalidation_key("plage", "m", "r1")
    assert is_stale(k, "plages", "m", "r1")
    assert is_stale(k, "plage", "m", "r2")
    assert is_stale(k, "plage", "m2", "r1")


def test_zero_embedding_rejected():
    class Zero:
        def run(self, *_):
            return [np.zeros((1, 4), dtype=np.float32)]

    with pytest.raises(ValueError):
        encode_text("x", Zero(), FakeTokenizer(), "m", "r")


def test_bad_token_length_rejected():
    class Short:
        def encode(self, phrase):
            return FakeTokenizer._Enc([1, 2, 3])

    with pytest.raises(TextLengthError):
        encode_text("x", FakeSession(), Short(), "m", "r")


def test_loaded_tokenizer_does_not_truncate(tmp_path):
    tokenizers = pytest.importorskip("tokenizers")

    tokenizer = tokenizers.Tokenizer(tokenizers.models.WordLevel({"<pad>": 0, "plage": 1, "</s>": 2}))
    tokenizer.pre_tokenizer = tokenizers.pre_tokenizers.Whitespace()
    tokenizer.post_processor = tokenizers.processors.TemplateProcessing(
        single="$A </s>", special_tokens=[("</s>", 2)],
    )
    tokenizer.enable_truncation(max_length=SEQUENCE_LENGTH)
    path = tmp_path / "tokenizer.json"
    tokenizer.save(str(path))

    loaded = load_tokenizer(path)
    assert loaded.encode("plage").ids == [1, 2] + [0] * (SEQUENCE_LENGTH - 2)
    boundary = " ".join(["plage"] * (SEQUENCE_LENGTH - 1))
    assert encode_text(boundary, FakeSession(), loaded, "m", "r")["vector"].shape == (DIMENSION,)
    with pytest.raises(TextLengthError, match="65 jetons"):
        encode_text(boundary + " plage", None, loaded, "m", "r")


def test_check_compatible():
    t = enc("x")
    check_compatible(t, image_record())
    with pytest.raises(ValueError):
        check_compatible(t, image_record(revision="r2"))
    with pytest.raises(ValueError):
        check_compatible(t, image_record(model_id="autre"))
    with pytest.raises(ValueError):
        check_compatible(t, image_record(dim=512))
    small = encode_text("x", FakeSession(512), FakeTokenizer(), "siglip2", "r1")
    with pytest.raises(ValueError):
        check_compatible(small, image_record())


@pytest.mark.skipif(not os.environ.get("SIGLIP2_TEXT_ONNX"), reason="modèle ONNX local absent")
def test_real_onnx_deterministic():
    import onnxruntime as ort

    onnx = Path(os.environ["SIGLIP2_TEXT_ONNX"])
    tokenizer = load_tokenizer(onnx.with_name("tokenizer.json"))
    s = ort.InferenceSession(str(onnx), providers=["CPUExecutionProvider"])
    a = encode_text("un chat sur un canapé", s, tokenizer, "siglip2", "r")
    b = encode_text("un chat sur un canapé", s, tokenizer, "siglip2", "r")
    c = encode_text("une plage au coucher du soleil", s, tokenizer, "siglip2", "r")
    assert a["vector"].shape == (DIMENSION,)
    assert np.array_equal(a["vector"], b["vector"]) and a["key"] == b["key"]
    assert abs(float(np.linalg.norm(a["vector"])) - 1.0) < 1e-5
    assert c["key"] != a["key"] and not np.array_equal(c["vector"], a["vector"])
    check_compatible(a, image_record("siglip2", "r"))


def pytorch_reference(reference_dir, ids):
    import torch
    from safetensors.torch import load_file
    from transformers import SiglipConfig, SiglipModel

    reference = json.loads(Path(__file__).with_name("results.json").read_bytes())
    for name in ("config.json", "model.safetensors"):
        with (reference_dir / name).open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == reference["model_sha256"][name]

    config = SiglipConfig.from_json_file(str(reference_dir / "config.json"))
    config._attn_implementation = "eager"
    model = SiglipModel(config).to(device="cpu", dtype=torch.float32).eval()
    model.load_state_dict(load_file(str(reference_dir / "model.safetensors"), device="cpu"))
    with torch.inference_mode():
        pooled = model.text_model(input_ids=torch.tensor([ids]), return_dict=True).pooler_output
        vector = torch.nn.functional.normalize(pooled, dim=-1)[0].numpy()
    return reference["revision"], vector


@pytest.mark.skipif(not os.environ.get("SIGLIP2_REFERENCE_DIR"), reason="référence PyTorch locale absente")
def test_worker_cpu_matches_reference_and_enforces_token_limit():
    """Rejouer avec SIGLIP2_TEXT_ONNX et SIGLIP2_REFERENCE_DIR, sur artefacts locaux épinglés."""
    from PIL import Image
    from tokenizers import Tokenizer

    from core.stdio import serve
    from semantic.qualify_worker import checked_vector, infer_frame
    from semantic.stdio_encoder import MODEL_ID, PROVIDER, REVISION, SiglipEncoder

    model_dir = Path(os.environ["SIGLIP2_TEXT_ONNX"]).parent
    phrase = "plage au coucher du soleil"
    boundary = " ".join(["plage"] * 63)
    over_limit = boundary + " plage"
    tokenizer = Tokenizer.from_file(str(model_dir / "tokenizer.json"))
    tokenizer.no_padding()
    tokenizer.no_truncation()
    assert len(tokenizer.encode(boundary).ids) == 64
    assert len(tokenizer.encode(over_limit).ids) == 65
    ids = tokenizer.encode(phrase).ids
    assert ids == tokenizer.encode(phrase, add_special_tokens=False).ids + [
        tokenizer.token_to_id("<eos>"),
    ]
    padded = ids + [tokenizer.token_to_id("<pad>")] * (64 - len(ids))
    revision, expected = pytorch_reference(Path(os.environ["SIGLIP2_REFERENCE_DIR"]), padded)
    assert revision == REVISION

    preview = Image.new("RGB", (32, 24), (25, 100, 200))
    backend = SiglipEncoder(model_dir, {"preview": preview})
    assert backend.text.get_providers() == backend.vision.get_providers() == [PROVIDER]
    request = infer_frame(
        "u07-1",
        {"item_id": "over_limit", "text": over_limit},
        {"item_id": "boundary", "text": boundary},
        {"item_id": "text", "text": phrase},
        {"item_id": "image", "input_ref": "preview"},
    )
    output, errors = BytesIO(), StringIO()
    assert serve(BytesIO(request), output, errors, backend=backend) == 0
    assert errors.getvalue() == ""
    reply = json.loads(output.getvalue())
    assert reply["id"] == "u07-1"
    refused, at_limit, text, image = reply["result"]["items"]
    assert [item["item_id"] for item in (refused, at_limit, text, image)] == [
        "over_limit", "boundary", "text", "image",
    ]
    assert refused["error"]["code"] == "INVALID_REQUEST"
    text_record, image_record = checked_vector(text), checked_vector(image)
    check_compatible(text_record, image_record)
    check_compatible(checked_vector(at_limit), image_record)
    actual = text_record["vector"]
    assert (text_record["model_id"], text_record["revision"]) == (MODEL_ID, revision)
    assert actual.shape == expected.shape == (768,)
    assert actual.dtype == expected.dtype == np.float32
    assert np.linalg.norm(actual) == pytest.approx(1.0, abs=1e-6)
    np.testing.assert_allclose(actual, expected, rtol=0, atol=1e-5)
    print(f"U07.1 {PROVIDER}: {actual.size} composantes, {len(ids)} jetons, "
          f"erreur absolue maximale {np.max(np.abs(actual - expected)):.3g}, "
          "64 jetons acceptés, 65 refusés")
