"""Chemin d'inférence d'evaluation_native sur tenseurs synthétiques (session ONNX simulée)."""

import sys
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock

import numpy as np
from PIL import Image

import evaluation
import evaluation_native
from detections import SCORE

LABELS = {"0": "person", "1": "cat", "2": "dog"}


def tensors(hits, queries=6):
    logits = np.full((1, queries, 3), -10.0, np.float32)
    boxes = np.tile(np.array([0.5, 0.5, 0.2, 0.2], np.float32), (1, queries, 1))
    for query, label, logit, box in hits:
        logits[0, query, label] = logit
        boxes[0, query] = box
    return logits, boxes


def infer_with(hits):
    logits, boxes = tensors(hits)
    session = mock.Mock()
    session.run.return_value = [logits, boxes]
    session.get_providers.return_value = ["CPUExecutionProvider"]
    ort = types.SimpleNamespace(
        __version__="0", get_available_providers=lambda: ["CPUExecutionProvider"],
        disable_telemetry_events=lambda: None, SessionOptions=lambda: types.SimpleNamespace(),
        ExecutionMode=types.SimpleNamespace(ORT_SEQUENTIAL=1), InferenceSession=lambda *a, **k: session)
    reference = types.SimpleNamespace(verify_files=lambda *a: None, MODEL_FILES={"config.json": "", "preprocessor_config.json": ""},
                                      SCORE=SCORE)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "eval-packages" / "onnxruntime" / "capi").mkdir(parents=True)
        (root / "provider.txt").write_text("CPUExecutionProvider", encoding="ascii")
        (root / "config.json").write_text('{"id2label": {"0": "person", "1": "cat", "2": "dog"}}')
        with mock.patch.dict(sys.modules, {"onnxruntime": ort, "reference": reference}), \
                mock.patch.object(sys, "path", list(sys.path)):
            with evaluation_native.open_detector(root) as (infer, _):
                return infer(Image.new("RGB", (200, 100)))


class InferTests(unittest.TestCase):
    def test_score_matches_evaluation(self):
        self.assertEqual(SCORE, evaluation.SCORE)

    def test_zero_detection(self):
        self.assertEqual(infer_with([]), [])

    def test_one_detection(self):
        (d,) = infer_with([(2, 1, 3.0, [0.5, 0.5, 0.5, 0.5])])
        self.assertEqual((d["class"], d["class_id"]), ("cat", 1))
        for got, want in zip(d["xyxy_pixels"], [50, 25, 150, 75]):
            self.assertAlmostEqual(got, want, places=3)

    def test_several_detections_ordered_by_score(self):
        rows = infer_with([(0, 0, 2.0, [.2, .2, .1, .1]), (3, 2, 4.0, [.7, .7, .1, .1]), (5, 1, 3.0, [.5, .5, .1, .1])])
        self.assertEqual([r["class"] for r in rows], ["dog", "cat", "person"])


if __name__ == "__main__":
    unittest.main()
