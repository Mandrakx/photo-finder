"""Post-traitement du détecteur sur tenseurs synthétiques, sans modèle ni GPU."""

import unittest

import numpy as np

from detections import detections

LABELS = {"0": "person", "1": "cat", "2": "dog"}


def run(hits, queries=6):
    logits = np.full((queries, 3), -10.0, np.float32)
    boxes = np.tile(np.array([0.5, 0.5, 0.2, 0.2], np.float32), (queries, 1))
    for query, label, logit, box in hits:
        logits[query, label] = logit
        boxes[query] = box
    return detections(logits, boxes, 200, 100, LABELS)


class DetectionsTests(unittest.TestCase):
    def test_zero_object(self):
        self.assertEqual(run([]), [])

    def test_below_threshold_ignored(self):
        self.assertEqual(run([(0, 0, 0.0, [.5, .5, .2, .2])]), [])

    def test_one_object_box_in_pixels(self):
        (d,) = run([(2, 1, 3.0, [0.5, 0.5, 0.5, 0.5])])
        self.assertEqual((d["class"], d["class_id"]), ("cat", 1))
        self.assertAlmostEqual(d["score"], 1 / (1 + np.exp(-3.0)), places=5)
        for got, want in zip(d["xyxy_pixels"], [50, 25, 150, 75]):
            self.assertAlmostEqual(got, want, places=3)

    def test_several_classes(self):
        rows = run([(0, 0, 4.0, [.2, .2, .1, .1]), (3, 2, 2.0, [.7, .7, .1, .1]), (5, 1, 3.0, [.5, .5, .1, .1])])
        self.assertEqual([r["class"] for r in rows], ["person", "cat", "dog"])

    def test_same_class_several_occurrences(self):
        rows = run([(q, 0, 2.0, [.1 + .2 * q, .5, .1, .1]) for q in range(4)])
        self.assertEqual(len(rows), 4)
        self.assertEqual({r["class"] for r in rows}, {"person"})
        # égalité de score : ordre stable par requête
        self.assertEqual([round(r["xyxy_pixels"][0]) for r in rows], [10, 50, 90, 130])

    def test_non_finite_rejected(self):
        with self.assertRaises(ValueError):
            run([(0, 0, float("nan"), [.5, .5, .1, .1])])


if __name__ == "__main__":
    unittest.main()
