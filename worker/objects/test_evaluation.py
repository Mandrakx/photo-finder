"""Contrôle du jeu difficile et des mesures archivées, sans modèle ni GPU."""

import json
import unittest
from collections import Counter
from pathlib import Path

from PIL import Image

from evaluation import difficult_cases, score_image, summarize


class DifficultCasesTests(unittest.TestCase):
    def setUp(self):
        # Images unies aux dimensions des copies vérifiées par le point d'entrée.
        sizes = {
            "astronaut.png": (512, 512), "camera.png": (512, 512),
            "chelsea.png": (451, 300), "coffee.png": (600, 400),
            "coins.png": (384, 303), "horse.png": (400, 328), "rocket.jpg": (640, 427),
        }
        self.samples = {name: Image.new("RGB", size, "red") for name, size in sizes.items()}
        self.images, self.truth, self.groups = difficult_cases(self.samples)

    def test_sizes_and_reference_boxes(self):
        self.assertEqual(Counter(self.groups.values()),
                         {"small": 3, "occluded": 3, "composite": 3, "negative": 3})
        self.assertEqual(set(self.images), set(self.truth))
        self.assertEqual(set(self.images), set(self.groups))
        self.assertEqual(self.truth["small-cat"], [("cat", (144, 196, 176, 217))])
        for name, annotations in self.truth.items():
            group = self.groups[name]
            self.assertEqual(not annotations, group == "negative")
            width, height = self.images[name].size
            for _, (left, top, right, bottom) in annotations:
                self.assertTrue(0 <= left < right <= width and 0 <= top < bottom <= height)
                if group == "small":
                    self.assertLess((right - left) * (bottom - top), 32 ** 2)
        strip = self.images["occluded-cat"]
        self.assertEqual(strip.getpixel((226, 150)), (86, 89, 92))
        for x in (0, 450):
            self.assertEqual(strip.getpixel((x, 150)), (255, 0, 0))
        for image in self.samples.values():
            self.assertEqual(image.getextrema(), ((255, 255), (0, 0), (0, 0)))

    def test_archived_scores_match_the_detections_and_annotations(self):
        archive = Path(__file__).with_name("resultats-rt-detr-difficiles.json")
        report = json.loads(archive.read_text(encoding="utf-8"))
        self.assertEqual(report["truth"], json.loads(json.dumps(self.truth)))
        self.assertEqual(report["groups"], self.groups)
        scores = {name: score_image(report["detections"][name], boxes)
                  for name, boxes in self.truth.items()}
        self.assertEqual(scores, report["per_image"])
        self.assertEqual(summarize(scores.values()), report["totals"])
        for group in set(self.groups.values()):
            rows = [scores[name] for name, label in self.groups.items() if label == group]
            self.assertEqual(summarize(rows), report["per_group"][group])
        self.assertEqual(sum(len(boxes) for boxes in self.truth.values()), 19)


if __name__ == "__main__":
    unittest.main()
