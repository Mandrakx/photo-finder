import json
import subprocess
import sys
from io import BytesIO, StringIO

import pytest

from core.stdio import MAX_LINE_BYTES, serve
from faces.stdio_detector import LANDMARKS, MODEL_ID, MODEL_VERSION, PreviewDetector, add_face_quality, normalized_faces


FACE = (-5, 25, 30, 25, -2, 30, 19, 30, 10, 37, 1, 44, 19, 44, 0.95)
TOKEN = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"


def test_normalizes_boxes_and_five_landmarks_in_the_oriented_frame():
    face, = normalized_faces([FACE, (103, *FACE[1:])], 100, 50)
    assert face == {
        "x": 0, "y": 0.5, "width": 0.25, "height": 0.5, "score": 0.95,
        "landmarks": dict(zip(LANDMARKS, (
            {"x": -0.02, "y": 0.6}, {"x": 0.19, "y": 0.6}, {"x": 0.1, "y": 0.74},
            {"x": 0.01, "y": 0.88}, {"x": 0.19, "y": 0.88},
        ), strict=True)),
    }


@pytest.mark.parametrize("row", [FACE[:-2], (*FACE[:-1], float("nan")), (*FACE[:-1], 1.01)])
def test_rejects_malformed_detections(row):
    with pytest.raises(ValueError):
        normalized_faces([row], 100, 50)


def test_distinguishes_empty_detection_from_an_unreadable_preview():
    assert normalized_faces(None, 100, 50) == []
    response = subprocess.run(
        [sys.executable, "-B", "-m", "core", "--stdio", "--yunet-preview", TOKEN, "3"],
        input=b"bad", capture_output=True, timeout=15,
    )
    assert response.returncode == 2
    assert response.stdout == b""
    assert b"YuNet" in response.stderr


def test_quality_uses_the_oriented_patch_and_keeps_low_quality_faces():
    np = pytest.importorskip("numpy")
    pytest.importorskip("cv2")
    pytest.importorskip("PIL")
    pixels = np.zeros((128, 512, 3), dtype=np.uint8)
    pixels[:, 256::4] = 255
    faces = normalized_faces([FACE, (260, *FACE[1:])], 512, 128)
    add_face_quality(faces, pixels)
    assert faces[0]["quality"] == {"min_side_px": 25, "laplacian_variance": 0}
    assert faces[1]["quality"]["min_side_px"] == 25
    assert faces[1]["quality"]["laplacian_variance"] > 20


def test_backend_reports_an_oversized_result_without_dropping_faces(monkeypatch):
    monkeypatch.setattr("faces.stdio_detector.add_face_quality", lambda faces, pixels: None)
    class DenseDetector:
        def detect(self, pixels):
            return 1, [FACE] * 600

    class DensePreview(PreviewDetector):
        def __init__(self):
            self.token = TOKEN
            self.size = (100, 50)
            self.pixels = None
            self.detector = DenseDetector()

    request = {
        "version": 1, "id": "faces", "method": "infer",
        "params": {"model": MODEL_ID, "model_version": MODEL_VERSION, "items": [
            {"item_id": "dense", "input_ref": TOKEN}, {"item_id": "other", "input_ref": "unknown"},
        ]},
    }
    output = BytesIO()
    assert serve(BytesIO(json.dumps(request).encode() + b"\n"), output, StringIO(), backend=DensePreview()) == 0
    assert len(output.getvalue()) <= MAX_LINE_BYTES
    items = json.loads(output.getvalue())["result"]["items"]
    assert [(item["item_id"], item["error"]["code"]) for item in items] == [
        ("dense", "INTERNAL_ERROR"), ("other", "INVALID_REQUEST"),
    ]
