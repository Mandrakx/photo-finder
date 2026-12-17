"""Contrôle du jeu difficile et des mesures archivées, sans modèle ni GPU."""

import json
import unittest
from collections import Counter
from pathlib import Path

from PIL import Image

from evaluation import difficult_cases, iou, score_image, summarize
from evaluation_airplane import TRUTH as AIRPLANE_TRUTH
from evaluation_formation import TRUTH as FORMATION_TRUTH
from evaluation_independent import MASKS, SAMPLES, TRUTH as INDEPENDENT_TRUTH
from evaluation_motorcycle import TRUTH as MOTORCYCLE_TRUTH
from evaluation_native import MODEL_SHA256, compare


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


    def test_native_archives_reproduce_reference_regions_and_counts(self):
        directory = Path(__file__).parent
        references = {}
        counts = {}
        for filename in ["resultats-rt-detr.json", "resultats-rt-detr-difficiles.json"]:
            data = json.loads((directory / filename).read_text(encoding="utf-8"))
            references.update(data["detections"])
            counts.update(data["per_image"])
        for provider in ["cpu", "dml"]:
            report = json.loads((directory / f"resultats-rt-detr-lpac-{provider}.json").read_text(encoding="utf-8"))
            self.assertTrue(report["ok"])
            self.assertEqual(report["requested"], report["providers"][0])
            self.assertEqual(set(report["images"]), set(references))
            for name, row in report["images"].items():
                actual = compare(row["detections"], references[name], iou)
                self.assertEqual(actual["matched"], len(references[name]))
                self.assertEqual(actual["extra"], 0)
                self.assertEqual(actual["missing"], 0)
                for key in ["matched", "extra", "missing"]:
                    self.assertEqual(actual[key], row["comparison"][key])
                for key in ["min_iou", "max_score_delta"]:
                    if actual[key] is None:
                        self.assertIsNone(row["comparison"][key])
                    else:
                        self.assertAlmostEqual(actual[key], row["comparison"][key], places=12)
                self.assertEqual(row["counts"], counts[name])


class IndependentCorpusTests(unittest.TestCase):
    def test_formation_previews_match_directml_and_annotations(self):
        directory = Path(__file__).parent
        batches = json.loads((directory / "resultats-rt-detr-formation-apercus-dml.json").read_text("utf-8"))
        runs = json.loads((directory / "resultats-rt-detr-formation.json").read_text("utf-8"))
        direct = next(run["inference"] for run in runs if run["inference"]["requested"] == "DmlExecutionProvider")
        self.assertEqual([set(batch["views"]) for batch in batches], [{"formation", "masked-lower"}, {"empty-sky"}])
        for batch in batches:
            self.assertEqual(batch["model"], "rt-detr-r50vd")
            self.assertEqual(batch["revision"], direct["revision"])
            self.assertEqual(batch["provider"], direct["requested"])
            for name, view in batch["views"].items():
                with self.subTest(view=name):
                    reference = direct["images"][name]
                    rows = view["detections"]
                    parity = compare(rows, reference["detections"], iou)
                    self.assertEqual((parity["extra"], parity["missing"]), (0, 0))
                    if reference["detections"]:
                        self.assertGreaterEqual(parity["min_iou"], 0.99)
                        self.assertLessEqual(parity["max_score_delta"], 0.01)
                    self.assertEqual(score_image(rows, FORMATION_TRUTH[name], classes={"aeroplane"}),
                                     reference["counts"])

    def test_formation_counts_and_provider_parity(self):
        archive = Path(__file__).with_name("resultats-rt-detr-formation.json")
        runs = json.loads(archive.read_text(encoding="utf-8"))
        providers = ["CPUExecutionProvider", "DmlExecutionProvider"]
        self.assertEqual([run["inference"]["requested"] for run in runs], providers)
        expected = {"formation": (2, 0, 0), "masked-lower": (1, 2, 1), "empty-sky": (0, 0, 0)}
        for run in runs:
            report = run["inference"]
            self.assertTrue(report["ok"])
            self.assertEqual(report["requested"], report["providers"][0])
            self.assertEqual(report["sha256"], MODEL_SHA256)
            for key in ("process_samples", "peak_working_set_bytes", "peak_paged_memory_bytes"):
                self.assertGreater(run[key], 0)
            images = report["images"]
            self.assertEqual(images.keys(), FORMATION_TRUTH.keys())
            seconds = sum(row["seconds"] for row in images.values())
            self.assertAlmostEqual(report["images_per_second"], len(images) / seconds)
            for name, row in images.items():
                with self.subTest(provider=report["requested"], view=name):
                    rows = row["detections"]
                    self.assertTrue(all(d["class_id"] == 4 and d["score"] > 0.5 for d in rows))
                    counts = score_image(rows, FORMATION_TRUTH[name], classes={"aeroplane"})
                    self.assertEqual(row["counts"], counts)
                    self.assertEqual(tuple(counts[k] for k in ("tp", "fp", "fn")), expected[name])
                    cpu = runs[0]["inference"]["images"][name]["detections"]
                    parity = compare(rows, cpu, iou)
                    self.assertEqual((parity["extra"], parity["missing"]), (0, 0))
                    if cpu:
                        self.assertGreaterEqual(parity["min_iou"], 0.999)
                        self.assertLessEqual(parity["max_score_delta"], 0.0001)

    def test_airplane_counts_and_resource_measurements(self):
        archive = Path(__file__).with_name("resultats-rt-detr-avion.json")
        measurements = json.loads(archive.read_text(encoding="utf-8"))
        providers = ["CPUExecutionProvider", "DmlExecutionProvider"]
        self.assertEqual([m["inference"]["requested"] for m in measurements], providers)
        expected = {"airplane.png": (1, 0, 0), "masked-airplane": (0, 2, 1), "grass.png": (0, 0, 0)}
        for measurement in measurements:
            report = measurement["inference"]
            self.assertTrue(report["ok"])
            self.assertEqual(report["requested"], report["providers"][0])
            self.assertEqual(report["sha256"], MODEL_SHA256)
            for key in ("process_samples", "peak_working_set_bytes", "peak_paged_memory_bytes"):
                self.assertGreater(measurement[key], 0)
            images = report["images"]
            self.assertEqual(images.keys(), AIRPLANE_TRUTH.keys())
            seconds = sum(row["seconds"] for row in images.values())
            self.assertAlmostEqual(report["images_per_second"], len(images) / seconds)
            self.assertEqual(images["grass.png"]["detections"], [])
            for name, row in images.items():
                with self.subTest(provider=report["requested"], view=name):
                    counts = score_image(row["detections"], AIRPLANE_TRUTH[name], classes={"aeroplane"})
                    self.assertEqual(row["counts"], counts)
                    self.assertEqual(tuple(counts[k] for k in ("tp", "fp", "fn")), expected[name])

    def test_airplane_previews_match_directml_and_frozen_annotations(self):
        directory = Path(__file__).parent
        batch = json.loads((directory / "resultats-rt-detr-avion-apercus-dml.json").read_text("utf-8"))
        runs = json.loads((directory / "resultats-rt-detr-avion.json").read_text("utf-8"))
        reference, = (run["inference"] for run in runs if run["inference"]["requested"] == "DmlExecutionProvider")
        self.assertEqual(batch["provider"], reference["requested"])
        self.assertEqual(batch["revision"], reference["revision"])
        self.assertEqual(batch["model"], "rt-detr-r50vd")
        self.assertEqual(set(batch["views"]), {"airplane", "masked-airplane"})
        for name, view in batch["views"].items():
            with self.subTest(view=name):
                key = "airplane.png" if name == "airplane" else name
                direct = reference["images"][key]
                detections = view["detections"]
                parity = compare(detections, direct["detections"], iou)
                self.assertEqual((parity["extra"], parity["missing"]), (0, 0))
                self.assertGreaterEqual(parity["min_iou"], 0.95)
                self.assertLessEqual(parity["max_score_delta"], 0.035)
                counts = score_image(detections, AIRPLANE_TRUTH[key], classes={"aeroplane"})
                self.assertEqual(counts, direct["counts"])

    def test_prepared_preview_matches_dml_reference(self):
        directory = Path(__file__).parent
        prepared = json.loads((directory / "resultats-rt-detr-apercu-dml.json").read_text())
        reference = json.loads((directory / "resultats-rt-detr-independants-dml.json").read_text())
        self.assertEqual(prepared["revision"], reference["revision"])
        self.assertEqual(prepared["provider"], reference["requested"])
        self.assertEqual(prepared["unknown"], "INVALID_REQUEST")
        self.assertEqual(prepared["preview_blake3"], "04ff243d3b722b5d2cc1f86fc5494cf679f60e9b475ae3d970de61bdc1984f61")
        view = reference["images"]["bus.jpg"]["detections"]
        comparison = compare(prepared["detections"], view, iou)
        self.assertEqual((comparison["matched"], comparison["extra"], comparison["missing"]), (5, 0, 0))
        self.assertGreater(comparison["min_iou"], 0.99)
        self.assertLess(comparison["max_score_delta"], 0.01)

    def test_motorcycle_counts_and_resource_measurements(self):
        measurements = json.loads(Path(__file__).with_name("resultats-rt-detr-moto.json").read_text(encoding="utf-8"))
        providers = ["CPUExecutionProvider", "DmlExecutionProvider"]
        self.assertEqual([m["inference"]["requested"] for m in measurements], providers)
        truth = {**MOTORCYCLE_TRUTH, "masked-left": MOTORCYCLE_TRUTH["motorcycle_left.png"]}
        for measurement in measurements:
            report = measurement["inference"]
            self.assertTrue(report["ok"])
            self.assertEqual(report["providers"][0], report["requested"])
            self.assertEqual(report["sha256"], MODEL_SHA256)
            for key in ("process_samples", "peak_working_set_bytes", "peak_paged_memory_bytes"):
                self.assertGreater(measurement[key], 0)
            images = report["images"]
            self.assertEqual(images.keys(), truth.keys())
            seconds = sum(row["seconds"] for row in images.values())
            self.assertAlmostEqual(report["images_per_second"], len(images) / seconds)
            for name, row in images.items():
                with self.subTest(provider=report["requested"], view=name):
                    detections = row["detections"]
                    self.assertTrue(all(d["class_id"] == 3 and d["class"] == "motorbike"
                                        and d["score"] > 0.5 for d in detections))
                    counts = score_image(detections, truth[name], classes={"motorbike"})
                    self.assertEqual(row["counts"], counts)
                    expected = (0, 2, 1) if name == "masked-left" else (len(truth[name]), 0, 0)
                    self.assertEqual(tuple(counts[k] for k in ("tp", "fp", "fn")), expected)

    def test_bus_scores_and_transport(self):
        directory = Path(__file__).parent
        transport = json.loads((directory / "resultats-rt-detr-transport-dml.json").read_text(encoding="utf-8"))
        archives = json.loads((directory / "resultats-rt-detr-bus.json").read_text(encoding="utf-8"))
        original_views = set(SAMPLES) | {"masked-" + name for name in MASKS}
        views = original_views | {"bus-central-mask", "bus-one-fifth", "empty-canvas"}
        positive = {"bus.jpg", "masked-bus.jpg", "bus-central-mask", "bus-one-fifth"}
        for provider in ("CPUExecutionProvider", "DmlExecutionProvider"):
            report = archives[provider]
            self.assertTrue(report["ok"])
            self.assertEqual(report["requested"], report["providers"][0])
            self.assertEqual(report["requested"], provider)
            self.assertEqual(report["sha256"], MODEL_SHA256)
            self.assertEqual(report["revision"], transport["revision"])
            self.assertEqual(set(report["images"]), views)
            for name, row in report["images"].items():
                with self.subTest(provider=provider, view=name):
                    self.assertEqual([box[0] for box in row["truth"]], ["bus"] if name in positive else [])
                    buses = row["detections"]
                    self.assertTrue(all(b["class"] == "bus" and b["score"] > 0.5 for b in buses))
                    self.assertEqual(score_image(buses, row["truth"], classes={"bus"}), row["counts"])
                    expected_counts = (int(name in positive), 0, 0)
                    if name == "bus-central-mask":
                        expected_counts = (0, 2, 1)
                    self.assertEqual(tuple(row["counts"][key] for key in ("tp", "fp", "fn")), expected_counts)
                    cpu = archives["CPUExecutionProvider"]["images"][name]
                    self.assertEqual(row["truth"], cpu["truth"])
                    self.assertEqual(row["counts"], cpu["counts"])
                    if name in original_views:
                        transported = transport["images"][Path(name).stem]["detections"]
                        expected = [box for box in transported if box["class"] == "bus"]
                        parity = compare(buses, expected, iou)
                        self.assertEqual((parity["extra"], parity["missing"]), (0, 0))
                        if expected:
                            self.assertGreaterEqual(parity["min_iou"], 0.999)
                            self.assertLessEqual(parity["max_score_delta"], 0.0001)

    def test_directml_matches_cpu_on_every_independent_view(self):
        directory = Path(__file__).parent
        cpu, dml = [
            json.loads((directory / f"resultats-rt-detr-independants-{provider}.json")
                       .read_text(encoding="utf-8"))
            for provider in ("cpu", "dml")
        ]
        self.assertTrue(dml["ok"])
        for key in ("sha256", "revision", "backend", "numpy", "pillow"):
            self.assertEqual(dml[key], cpu[key])
        self.assertEqual(dml["requested"], "DmlExecutionProvider")
        self.assertEqual(dml["providers"][0], dml["requested"])
        self.assertEqual(dml["images"].keys(), cpu["images"].keys())
        for name, row in dml["images"].items():
            with self.subTest(view=name):
                expected = cpu["images"][name]
                parity = compare(row["detections"], expected["detections"], iou)
                self.assertEqual(parity["matched"], len(expected["detections"]))
                self.assertEqual((parity["extra"], parity["missing"]), (0, 0))
                counts = score_image(row["detections"], INDEPENDENT_TRUTH[name.removeprefix("masked-")])
                self.assertEqual(counts, expected["counts"])
                self.assertEqual(counts, row["counts"])

    def test_oriented_batch_matches_upright_reference_and_negative(self):
        directory = Path(__file__).parent
        previous = json.loads((directory / "resultats-rt-detr-apercu-dml.json").read_text("utf-8"))
        batch = json.loads((directory / "resultats-rt-detr-lot-oriente-dml.json").read_text("utf-8"))
        for key in ("provider", "revision"):
            self.assertEqual(batch[key], previous[key])
        self.assertEqual(set(batch["views"]), {"oriented", "blank"})
        oriented, blank = (batch["views"][name] for name in ("oriented", "blank"))
        self.assertEqual(blank["detections"], [])
        self.assertNotEqual(blank["content_blake3"], oriented["content_blake3"])
        self.assertNotEqual(blank["preview_blake3"], oriented["preview_blake3"])
        parity = compare(oriented["detections"], previous["detections"], iou)
        self.assertEqual((parity["matched"], parity["extra"], parity["missing"]), (5, 0, 0))
        self.assertGreaterEqual(parity["min_iou"], 0.99)
        self.assertLessEqual(parity["max_score_delta"], 0.01)

    def test_transport_returns_reference_regions_by_input(self):
        directory = Path(__file__).parent
        transport = json.loads((directory / "resultats-rt-detr-transport-dml.json").read_text(encoding="utf-8"))
        direct = json.loads((directory / "resultats-rt-detr-independants-dml.json").read_text(encoding="utf-8"))
        self.assertEqual(transport["model"], "rt-detr-r50vd")
        self.assertEqual(transport["revision"], direct["revision"])
        self.assertEqual(transport["device"], direct["requested"])
        self.assertEqual(transport["unknown"], "INVALID_REQUEST")
        self.assertEqual(set(transport["images"]), {Path(name).stem for name in direct["images"]})
        for name, row in direct["images"].items():
            with self.subTest(view=name):
                actual = transport["images"][Path(name).stem]["detections"]
                parity = compare(actual, row["detections"], iou)
                self.assertEqual(parity["matched"], len(row["detections"]))
                self.assertEqual((parity["extra"], parity["missing"]), (0, 0))
                if actual:
                    self.assertGreaterEqual(parity["min_iou"], 0.999)
                    self.assertLessEqual(parity["max_score_delta"], 0.0001)
                self.assertEqual(score_image(actual, INDEPENDENT_TRUTH[name.removeprefix("masked-")]),
                                 row["counts"])

    def test_cpu_archive_matches_frozen_annotations(self):
        archive = Path(__file__).with_name("resultats-rt-detr-independants-cpu.json")
        report = json.loads(archive.read_text(encoding="utf-8"))
        self.assertTrue(report["ok"])
        self.assertEqual(report["sha256"], MODEL_SHA256)
        self.assertEqual(report["providers"], ["CPUExecutionProvider"])
        truth = {**INDEPENDENT_TRUTH, **{"masked-" + k: INDEPENDENT_TRUTH[k] for k in MASKS}}
        self.assertEqual(set(SAMPLES), set(INDEPENDENT_TRUTH))
        self.assertEqual(set(report["images"]), set(truth))
        for name, boxes in truth.items():
            with self.subTest(name=name):
                row = report["images"][name]
                self.assertEqual(score_image(row["detections"], boxes), row["counts"])
        totals = summarize([row["counts"] for row in report["images"].values()])
        self.assertEqual((totals["tp"], totals["fp"], totals["fn"]), (14, 3, 0))
        seconds = sum(row["seconds"] for row in report["images"].values())
        self.assertAlmostEqual(len(truth) / seconds, report["images_per_second"])


if __name__ == "__main__":
    unittest.main()
