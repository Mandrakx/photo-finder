import hashlib
import json
import shutil
import subprocess
import sys
from io import BytesIO
from pathlib import Path
from uuid import uuid4

import pytest

from faces.stdio_arcface import ALIGNMENT, TEMPLATE


def test_arcface_stdio_aligns_and_identifies_the_loaded_graph(tmp_path):
    np = pytest.importorskip("numpy")
    pytest.importorskip("cv2")
    Image = pytest.importorskip("PIL.Image")
    repo = Path(__file__).resolve().parents[2]
    shutil.copytree(repo / "worker/core", tmp_path / "worker/core", ignore=shutil.ignore_patterns("__pycache__"))
    dest = tmp_path / "worker/faces"
    dest.mkdir()
    for module in ("stdio_encoder.py", "stdio_arcface.py"):
        shutil.copyfile(repo / "worker/faces" / module, dest / module)
    codes = Path("contracts/v1/error-codes.json")
    (tmp_path / codes.parent).mkdir(parents=True)
    shutil.copyfile(repo / codes, tmp_path / codes)
    # Graphe synthétique sans poids entraînés : moyenne par blocs 7 × 7 de R puis G.
    weights = Path(__file__).with_name("fixtures").joinpath("arcface_rgb_probe.onnx").read_bytes()
    model = tmp_path / "arcface" / "model.onnx"
    model.parent.mkdir()
    model.write_bytes(weights)
    digest = hashlib.sha256(weights).hexdigest()

    y, x = np.indices((112, 112))
    face = np.uint8(np.stack((2 * x, 2 * y, 255 - x), axis=-1))
    preview = np.zeros((144, 192, 3), dtype=np.uint8)
    preview[8:120, 32:144] = np.rot90(face)
    jpeg = BytesIO()
    Image.fromarray(preview).save(jpeg, format="JPEG", quality=97)
    jpeg.seek(0)
    with Image.open(jpeg) as decoded:
        aligned = np.rot90(np.asarray(decoded)[8:120, 32:144], -1)
        expected = aligned[:, :, :2].reshape(16, 7, 16, 7, 2).mean(axis=(1, 3))
    expected = expected.transpose(2, 0, 1).ravel() / 127.5 - 1

    token = str(uuid4())
    regions = {"face": [[(32 + y) / 192, (119 - x) / 144] for x, y in TEMPLATE],
               "invalid": [[0, 0]] * 5}
    items = [{"item_id": name, "input_ref": token} for name in regions]

    def request(version):
        return {"version": 1, "id": "encode", "method": "infer", "params": {
            "model": "arcface", "model_version": version, "items": items}}

    messages = [regions, {"version": 1, "id": "hello", "method": "hello", "params": {}},
                request("stale"), request(digest)]
    frames = "".join(json.dumps(message) + "\n" for message in messages).encode()
    command = [sys.executable, "-B", "-m", "core", "--stdio", "--arcface-preview",
               token, str(len(jpeg.getvalue()))]
    result = subprocess.run(command, cwd=tmp_path / "worker", input=jpeg.getvalue() + frames,
                            capture_output=True, check=True, timeout=30)
    hello, stale, encoded = map(json.loads, result.stdout.splitlines())
    assert hello["result"]["models"] == [{"model": "arcface", "model_version": digest}]
    assert "error" in stale
    valid, invalid = encoded["result"]["items"]
    assert invalid["error"]["code"] == "INVALID_REQUEST"
    assert valid["item_id"] == "face"
    output = valid["output"]
    assert output["weights_sha256"] == digest
    assert output["alignment_version"] == ALIGNMENT
    np.testing.assert_allclose(output["embedding"], expected, atol=2e-6)
