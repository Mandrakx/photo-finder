import os
import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).parent))
from encode_texts import (  # noqa: E402
    DIMENSION, SEQUENCE_LENGTH, check_compatible, encode_text, invalidation_key, is_stale,
    load_tokenizer,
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

    with pytest.raises(ValueError):
        encode_text("x", FakeSession(), Short(), "m", "r")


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
