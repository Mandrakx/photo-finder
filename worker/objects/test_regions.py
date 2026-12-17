"""Zones normalisées : conversion, bornage, superposition sur aperçus de tailles différentes."""

import unittest

from regions import regions, to_pixels

P = ("rt-detr", "r1", "content-1")


def det(box, class_id=0, score=0.9):
    return {"class_id": class_id, "class": "x", "score": score, "xyxy_pixels": box}


class RegionsTest(unittest.TestCase):
    def test_zero_detection(self):
        self.assertEqual(regions([], 640, 480, *P), [])

    def test_several_with_provenance_and_french_label(self):
        out = regions([det([64, 48, 320, 240], 0, 0.9), det([0, 0, 64, 48], 15, 0.6)], 640, 480, *P)
        self.assertEqual([r["label_fr"] for r in out], ["personne", "chat"])
        self.assertEqual([r["class_id"] for r in out], [0, 15])
        self.assertAlmostEqual(out[0]["x"], 0.1)
        self.assertAlmostEqual(out[0]["width"], 0.4)
        self.assertAlmostEqual(out[0]["height"], 0.4)
        self.assertEqual((out[0]["model_id"], out[0]["model_version"], out[0]["content_id"]), P)
        self.assertEqual(out[1]["score"], 0.6)

    def test_box_beyond_image_is_clipped(self):
        r = regions([det([-50, -10, 700, 500])], 640, 480, *P)[0]
        self.assertEqual((r["x"], r["y"], r["width"], r["height"]), (0.0, 0.0, 1.0, 1.0))

    def test_box_fully_outside_is_dropped(self):
        self.assertEqual(regions([det([700, 10, 800, 50])], 640, 480, *P), [])

    def test_invalid_size(self):
        with self.assertRaises(ValueError):
            regions([], 0, 480, *P)

    def test_landscape_and_portrait_round_trip(self):
        for w, h in ((1024, 683), (683, 1024)):
            box = [w * 0.13, h * 0.21, w * 0.77, h * 0.88]
            r = regions([det(box)], w, h, *P)[0]
            for a, b in zip(to_pixels(r, w, h), box):
                self.assertLess(abs(a - b) / max(w, h), 1e-6)

    def test_overlay_on_other_preview_size(self):
        r = regions([det([100, 50, 300, 250])], 400, 300, *P)[0]
        self.assertEqual([round(v, 6) for v in to_pixels(r, 800, 600)], [200, 100, 600, 500])


if __name__ == "__main__":
    unittest.main()
