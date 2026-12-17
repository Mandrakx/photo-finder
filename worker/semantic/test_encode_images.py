import os
import sys
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
from encode_images import encode_image, invalidation_key, is_stale  # noqa: E402


class FakeSession:
    """Projection linéaire fixe des pixels : déterministe, sans modèle."""

    def __init__(self):
        self.w = np.random.default_rng(0).standard_normal((3 * 224 * 224, 16)).astype(np.float32)

    def run(self, names, feeds):
        assert names == ["embedding"]
        return [feeds["pixel_values"].reshape(1, -1) @ self.w * 7.0]


def img(color):
    return Image.new("RGB", (64, 48), color)


def test_normalized_and_identified():
    r = encode_image(img((200, 10, 10)), FakeSession(), "siglip2", "r1")
    assert r["vector"].dtype == np.float32 and r["vector"].shape == (16,)
    assert abs(float(np.linalg.norm(r["vector"])) - 1.0) < 1e-6
    assert (r["model_id"], r["revision"]) == ("siglip2", "r1")


def test_unchanged_image_same_vector_and_key():
    a = encode_image(img((5, 6, 7)), FakeSession(), "m", "r")
    b = encode_image(img((5, 6, 7)), FakeSession(), "m", "r")
    assert np.array_equal(a["vector"], b["vector"]) and a["key"] == b["key"]
    assert not is_stale(a["key"], img((5, 6, 7)), "m", "r")


def test_content_change_changes_key():
    k = invalidation_key(img((5, 6, 7)), "m", "r")
    assert k != invalidation_key(img((5, 6, 8)), "m", "r")
    assert is_stale(k, img((5, 6, 8)), "m", "r")


def test_revision_or_model_change_changes_key():
    k = invalidation_key(img((1, 2, 3)), "m", "r1")
    assert k != invalidation_key(img((1, 2, 3)), "m", "r2")
    assert k != invalidation_key(img((1, 2, 3)), "m2", "r1")


def test_zero_embedding_rejected():
    class Zero:
        def run(self, *_):
            return [np.zeros((1, 4), dtype=np.float32)]

    with pytest.raises(ValueError):
        encode_image(img((0, 0, 0)), Zero(), "m", "r")


@pytest.mark.skipif(not os.environ.get("SIGLIP2_VISION_ONNX"), reason="modèle ONNX local absent")
def test_real_onnx_deterministic():
    import onnxruntime as ort

    s = ort.InferenceSession(os.environ["SIGLIP2_VISION_ONNX"], providers=["CPUExecutionProvider"])
    rng = np.random.default_rng(1)
    base = Image.fromarray(rng.integers(0, 256, (48, 64, 3), dtype=np.uint8))
    a = encode_image(base, s, "siglip2", "r")
    b = encode_image(base.copy(), s, "siglip2", "r")
    assert np.array_equal(a["vector"], b["vector"]) and a["key"] == b["key"]
    assert abs(float(np.linalg.norm(a["vector"])) - 1.0) < 1e-5
    assert (a["model_id"], a["revision"]) == ("siglip2", "r")
    edited = base.copy()
    edited.putpixel((0, 0), (255 - edited.getpixel((0, 0))[0], 0, 0))
    c = encode_image(edited, s, "siglip2", "r")
    assert c["key"] != a["key"] and not np.array_equal(c["vector"], a["vector"])
