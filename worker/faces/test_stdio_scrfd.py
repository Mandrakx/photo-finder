import hashlib
import json
import shutil
import subprocess
import sys
from io import BytesIO
from pathlib import Path
from uuid import uuid4

import pytest


@pytest.mark.parametrize("red_cell", [True, False])
def test_scrfd_stdio_maps_the_five_points_and_suppresses_duplicate_anchors(tmp_path, red_cell):
    Image = pytest.importorskip("PIL.Image")
    pytest.importorskip("cv2")
    repo = Path(__file__).resolve().parents[2]
    worker = tmp_path / "worker"
    shutil.copytree(repo / "worker/core", worker / "core", ignore=shutil.ignore_patterns("__pycache__"))
    (worker / "faces").mkdir()
    for module in ("stdio_detector.py", "stdio_scrfd.py"):
        shutil.copyfile(repo / "worker/faces" / module, worker / "faces" / module)
    codes = Path("contracts/v1/error-codes.json")
    (tmp_path / codes.parent).mkdir(parents=True)
    shutil.copyfile(repo / codes, tmp_path / codes)
    model = tmp_path / "scrfd/model.onnx"
    model.parent.mkdir()
    shutil.copyfile(Path(__file__).with_name("fixtures") / "scrfd_rgb_probe.onnx", model)
    digest = hashlib.sha256(model.read_bytes()).hexdigest()

    # Le graphe sonde le rouge moyen à un pas de 32 et émet deux ancres identiques.
    preview = Image.new("RGB", (320, 160))
    if red_cell:
        preview.paste((255, 0, 0), (80, 48, 96, 64))
        preview.paste((255, 0, 0), (208, 48, 224, 64))
    jpeg = BytesIO()
    preview.save(jpeg, format="JPEG", quality=100, subsampling=0)
    token = str(uuid4())

    def request(version):
        return {"version": 1, "id": "detect", "method": "infer", "params": {
            "model": "scrfd", "model_version": version, "items": [{"item_id": "probe", "input_ref": token}]}}

    messages = [{"version": 1, "id": "hello", "method": "hello", "params": {}}, request("stale"), request(digest)]
    frames = "".join(json.dumps(message) + "\n" for message in messages).encode()
    result = subprocess.run([sys.executable, "-B", "-m", "core", "--stdio", "--scrfd-preview",
                             token, str(len(jpeg.getvalue()))], cwd=worker, input=jpeg.getvalue() + frames,
                            capture_output=True, check=True, timeout=30)
    hello, stale, detections = map(json.loads, result.stdout.splitlines())
    assert hello["result"]["models"] == [{"model": "scrfd", "model_version": digest}]
    assert "error" in stale
    faces = detections["result"]["items"][0]["output"]["faces"]
    if not red_cell:
        assert faces == []
        return
    face, neighbor = sorted(faces, key=lambda detected: detected["x"])
    assert neighbor["x"] == pytest.approx(192 / 320)
    assert [face[k] for k in ("x", "y", "width", "height")] == pytest.approx([64 / 320, 32 / 160, 32 / 320, 32 / 160])
    assert face["score"] > 0.9
    assert face["quality"]["min_side_px"] == pytest.approx(51.2)
    for name, x, y in (("right_eye", 72, 40), ("left_eye", 88, 40), ("nose", 80, 48),
                       ("right_mouth", 72, 56), ("left_mouth", 88, 56)):
        assert face["landmarks"][name] == pytest.approx({"x": x / 320, "y": y / 160})
