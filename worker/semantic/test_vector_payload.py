import json
import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).parent))
from vector_payload import read_payload_json, to_payload_json  # noqa: E402


def encoded(dim=768, seed=0):
    # Même construction que unit_vector de crates/catalog/tests/image_vectors.rs.
    raw = (np.sin(np.arange(dim, dtype=np.float32) + np.float32(seed)) + 1.5).astype(np.float32)
    return {
        "vector": raw / np.linalg.norm(raw),
        "model_id": "synthetic-siglip2",
        "revision": "r1",
        "key": "abc123",
    }


def test_round_trip_is_lossless():
    source = encoded()
    back = read_payload_json(to_payload_json(source))
    assert back["vector"].dtype == np.float32
    assert np.array_equal(back["vector"], source["vector"])
    assert (back["key"], back["model_id"], back["revision"]) == ("abc123", "synthetic-siglip2", "r1")


def test_matches_rust_shape():
    payload = json.loads(to_payload_json(encoded()))
    assert isinstance(payload["vector"], list) and len(payload["vector"]) == 768
    assert isinstance(payload["key"], str)


def test_custom_dimension():
    assert len(read_payload_json(to_payload_json(encoded(16), 16), 16)["vector"]) == 16
    with pytest.raises(ValueError, match="dimension"):
        read_payload_json(to_payload_json(encoded(16), 16))


def test_wrong_dimension_on_write():
    with pytest.raises(ValueError, match="dimension"):
        to_payload_json(encoded(10))


def test_nan_rejected():
    bad = encoded()
    bad["vector"][3] = np.nan
    with pytest.raises(ValueError, match="non fini"):
        to_payload_json(bad)
    with pytest.raises(ValueError, match="non fini"):
        read_payload_json('{"vector": [NaN], "key": "k", "model_id": "m", "revision": "r"}', 1)


def test_norm_out_of_tolerance():
    bad = encoded()
    bad["vector"] = bad["vector"] * 1.01
    with pytest.raises(ValueError, match="norme"):
        to_payload_json(bad)


@pytest.mark.parametrize("field", ["key", "model_id", "revision"])
def test_missing_field(field):
    source = encoded()
    del source[field]
    with pytest.raises(ValueError, match=field):
        to_payload_json(source)
    payload = json.loads(to_payload_json(encoded()))
    del payload[field]
    with pytest.raises(ValueError, match=field):
        read_payload_json(json.dumps(payload))


def test_stale_key_and_garbage():
    payload = to_payload_json(encoded())
    assert read_payload_json(payload, expected_key="abc123")["key"] == "abc123"
    with pytest.raises(ValueError, match="périmée"):
        read_payload_json(payload, expected_key="autre")
    with pytest.raises(ValueError, match="illisible"):
        read_payload_json("pas du json")
