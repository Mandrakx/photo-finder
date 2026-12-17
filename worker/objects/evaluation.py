"""OBJ-001. Point d'entrée du runtime de qualification isolé, sans téléchargement."""

import argparse
import hashlib
import json
import math
import os
import statistics
import sys
import time
import traceback
from pathlib import Path


MODEL_ID = "PekingU/rtdetr_r50vd"
REVISION = "df939e661d8c52e80608d1ec566561aabd25a4e7"
MODEL_FILES = {
    "config.json": "2ed2a305c51eef46715eb755a02b2a266ecfb752936cc9574bb5714601c2742d",
    "model.safetensors": "5263d5521eff3e356f6cd8a371fd5dfb891725beda5f713674f79669115cdc64",
    "preprocessor_config.json": "ffb4b9461a1dad746be8f0f9c8330ed7743a1ba5fba4f75c232cd281b3d4c64a",
}
SAMPLES = {
    "astronaut.png": "88431cd9653ccd539741b555fb0a46b61558b301d4110412b5bc28b5e3ea6cb5",
    "camera.png": "b0793d2adda0fa6ae899c03989482bff9a42d3d5690fc7e3648f2795d730c23a",
    "chelsea.png": "596aa1e7cb875eb79f437e310381d26b338a81c2da23439704a73c4651e8c4bb",
    "coffee.png": "cc02f8ca188b167c775a7101b5d767d1e71792cf762c33d6fa15a4599b5a8de7",
    "coins.png": "f8d773fc9cfa6f4d8e5942dc34d0a0788fcaed2a4fefbbed0aef5398d7ef4cba",
    "horse.png": "c7fb60789fe394c485f842291ea3b21e50d140f39d6dcb5fb9917cc178225455",
    "rocket.jpg": "c2dd0de7c538df8d111e479619b129464d0269d0ae5fd18ca91d33a7fdfea95c",
}
# Inspection visuelle avant exécution. Rectangles en pixels xyxy, bord droit exclusif.
TRUTH = {
    "astronaut.png": [("person", (17, 15, 370, 512))],
    "camera.png": [("person", (0, 64, 331, 512))],
    "chelsea.png": [("cat", (0, 0, 451, 300))],
    "coffee.png": [("cup", (172, 18, 409, 308)), ("spoon", (325, 66, 425, 328))],
    "coins.png": [],
    "horse.png": [("horse", (17, 8, 390, 314))],
    "rocket.jpg": [],
    "two-cats": [("cat", (0, 0, 451, 300)), ("cat", (451, 0, 902, 300))],
}
CLASSES = {"person", "cat", "cup", "spoon", "horse"}
SCORE = 0.50
IOU = 0.50


def verify_files(root, expected):
    for name, digest in expected.items():
        with (root / name).open("rb") as stream:
            actual = hashlib.file_digest(stream, "sha256").hexdigest()
        if actual != digest:
            raise ValueError(f"Empreinte invalide pour {name}")


def iou(a, b):
    overlap = max(0, min(a[2], b[2]) - max(a[0], b[0])) * max(
        0, min(a[3], b[3]) - max(a[1], b[1])
    )
    union = (a[2] - a[0]) * (a[3] - a[1]) + (b[2] - b[0]) * (b[3] - b[1]) - overlap
    return overlap / union if union > 0 else 0.0


def score_image(predictions, truth, *, classes=CLASSES):
    remaining = list(truth)
    counts = dict(tp=0, fp=0, fn=0, outside_scope=0)
    for pred in sorted(predictions, key=lambda x: -x["score"]):
        if pred["class"] not in classes:
            counts["outside_scope"] += 1
            continue
        overlap, index = max(
            ((iou(pred["xyxy_pixels"], box), i)
             for i, (label, box) in enumerate(remaining) if label == pred["class"]),
            default=(0.0, -1),
        )
        if overlap >= IOU:
            counts["tp"] += 1
            remaining.pop(index)
        else:
            counts["fp"] += 1
    counts["fn"] = len(remaining)
    return counts


def difficult_cases(samples):
    """Fixed transformations of the annotated copies, in memory, before inference."""
    from PIL import Image, ImageOps

    images, truth, groups = {}, {}, {}

    def add(name, group, image, boxes):
        images[name] = image
        truth[name] = boxes
        groups[name] = group

    def montage(name, group, backdrop, tiles):
        canvas = ImageOps.fit(samples[backdrop], (640, 640), method=Image.Resampling.LANCZOS)
        boxes = []
        for source, x, y, width, height in tiles:
            original = samples[source]
            patch = original.resize((width, height), Image.Resampling.LANCZOS)
            canvas.paste(patch, (x, y))
            for label, (left, top, right, bottom) in TRUTH[source]:
                boxes.append((label, (
                    x + left * width / original.width, y + top * height / original.height,
                    x + right * width / original.width, y + bottom * height / original.height,
                )))
        add(name, group, canvas, boxes)

    # All projected boxes on the 640-square canvas have area below 32 x 32.
    montage("small-cat", "small", "coins.png", [("chelsea.png", 144, 196, 32, 21)])
    montage("small-horses", "small", "rocket.jpg", [
        ("horse.png", 72, 56, 34, 27), ("horse.png", 430, 400, 24, 19)])
    montage("small-people", "small", "coins.png", [
        ("camera.png", 514, 302, 34, 34), ("astronaut.png", 127, 409, 36, 36)])

    # A strip hides the centre of one object. Both outer edges remain visible.
    for source, name, strip in [
        ("chelsea.png", "occluded-cat", (158, 0, 293, 300)),
        ("horse.png", "occluded-horse", (138, 8, 268, 314)),
        ("astronaut.png", "occluded-person", (17, 187, 370, 340)),
    ]:
        image = samples[source].copy()
        image.paste((86, 89, 92), strip)
        add(name, "occluded", image, TRUTH[source])

    # The pasted patches are disjoint, so every original box is still visible.
    montage("mixed-three-species", "composite", "rocket.jpg", [
        ("astronaut.png", 24, 25, 180, 180), ("horse.png", 295, 148, 160, 131),
        ("chelsea.png", 90, 365, 270, 180)])
    montage("mixed-two-people", "composite", "coins.png", [
        ("astronaut.png", 40, 35, 136, 136), ("camera.png", 395, 50, 180, 180),
        ("coffee.png", 65, 306, 330, 220)])
    montage("mixed-two-cats", "composite", "rocket.jpg", [
        ("chelsea.png", 20, 72, 226, 150), ("chelsea.png", 435, 115, 135, 90),
        ("coffee.png", 255, 354, 270, 180)])

    add("negative-coin-detail", "negative", samples["coins.png"].crop((44, 44, 300, 240)), [])
    montage("negative-rocket-coins", "negative", "rocket.jpg", [
        ("coins.png", 22, 355, 192, 152), ("coins.png", 458, 67, 144, 114)])
    grid = Image.new("RGB", (640, 640), (62, 90, 120))
    for row in range(10):
        for col in range(row % 2, 10, 2):
            grid.paste((187, 162, 134), (64 * col, 64 * row, 64 * (col + 1), 64 * (row + 1)))
    add("negative-checkerboard", "negative", grid, [])
    return images, truth, groups


def summarize(rows):
    totals = {key: sum(row[key] for row in rows) for key in ("tp", "fp", "fn", "outside_scope")}
    tp, fp, fn = totals["tp"], totals["fp"], totals["fn"]
    return dict(**totals, precision=tp / (tp + fp) if tp + fp else None,
                recall=tp / (tp + fn) if tp + fn else None)


def evaluate(suite="base"):
    os.environ.update(HF_HUB_OFFLINE="1", TRANSFORMERS_OFFLINE="1",
                      HF_HUB_DISABLE_TELEMETRY="1", TOKENIZERS_PARALLELISM="false")
    sys.path.append(str(Path("eval-packages").resolve()))
    model_dir = Path("rtdetr_r50vd")
    sample_dir = Path("samples")
    verify_files(model_dir, MODEL_FILES)
    verify_files(sample_dir, SAMPLES)

    import torch
    import transformers
    from PIL import Image
    from transformers import RTDetrForObjectDetection, RTDetrImageProcessor

    images = {}
    for name in SAMPLES:
        with Image.open(sample_dir / name) as image:
            images[name] = image.convert("RGB")
    if suite == "difficult":
        images, truth, groups = difficult_cases(images)
    else:
        cat = images["chelsea.png"]
        pair = Image.new("RGB", (cat.width * 2, cat.height))
        pair.paste(cat, (0, 0))
        pair.paste(cat, (cat.width, 0))
        images["two-cats"] = pair
        truth = TRUTH

    cuda = torch.cuda.is_available()
    device = torch.device("cuda:0" if cuda else "cpu")
    if cuda:
        torch.cuda.init()
        torch.cuda.reset_peak_memory_stats(device)
    load_start = time.perf_counter()
    processor = RTDetrImageProcessor.from_pretrained(model_dir, local_files_only=True)
    model = RTDetrForObjectDetection.from_pretrained(
        model_dir, local_files_only=True, use_safetensors=True,
    ).to(device).eval()

    def synchronize():
        if cuda:
            torch.cuda.synchronize(device)

    synchronize()
    load_seconds = time.perf_counter() - load_start

    @torch.inference_mode()
    def infer(batch):
        values = processor(images=batch, return_tensors="pt").to(device)
        output = model(**values)
        raw = processor.post_process_object_detection(
            output, threshold=SCORE, target_sizes=[(im.height, im.width) for im in batch],
        )
        results = []
        for image, record in zip(batch, raw, strict=True):
            predictions = []
            for label, score, box in zip(record["labels"].tolist(), record["scores"].tolist(),
                                         record["boxes"].tolist(), strict=True):
                if not all(math.isfinite(x) for x in [score, *box]):
                    raise ValueError("Sortie non finie")
                scaled = [min(1.0, max(0.0, x / size)) for x, size in zip(box, image.size * 2)]
                predictions.append(dict(class_id=label, **{"class": model.config.id2label[label]},
                                        score=score, xyxy_pixels=box, xyxy=scaled))
            results.append(predictions)
        return results

    benchmarks = {}
    single = {}
    names = list(images)
    for size in (1, 4):
        batches = [names[i:i + size] for i in range(0, len(names), size)]
        infer([images[name] for name in batches[0]])
        synchronize()
        times = []
        for _ in range(3):
            for batch in batches:
                inputs = [images[name] for name in batch]
                start = time.perf_counter()
                results = infer(inputs)
                synchronize()
                times.append(time.perf_counter() - start)
                if size == 1:
                    single[batch[0]] = results[0]
        benchmarks[size] = dict(
            timed_batches=len(times),
            median_batch_ms=1000 * statistics.median(times),
            p95_batch_ms=1000 * sorted(times)[math.ceil(.95 * len(times)) - 1],
            images_per_second=len(names) * 3 / sum(times),
        )

    per_image = {name: score_image(predictions, truth[name]) for name, predictions in single.items()}
    totals = summarize(per_image.values())
    report = dict(ok=True, model=MODEL_ID, revision=REVISION, torch=torch.__version__,
                transformers=transformers.__version__, gpu=torch.cuda.get_device_name(device) if cuda else None,
                cuda=torch.version.cuda, device=str(device), dtype=str(next(model.parameters()).dtype),
                load_seconds=load_seconds, score_threshold=SCORE, iou_threshold=IOU, benchmarks=benchmarks,
                peak_cuda_allocated_bytes=torch.cuda.max_memory_allocated(device) if cuda else None,
                peak_cuda_reserved_bytes=torch.cuda.max_memory_reserved(device) if cuda else None,
                totals=totals, per_image=per_image, detections=single)
    if suite == "difficult":
        report.update(suite=suite, truth=truth, groups=groups, per_group={
            group: summarize([per_image[name] for name in images if groups[name] == group])
            for group in sorted(set(groups.values()))
        })
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite", choices=["base", "difficult"], default="base")
    args = parser.parse_args()
    try:
        report = evaluate(args.suite)
    except Exception as error:
        report = {"ok": False, "error_type": type(error).__name__, "error": str(error), "trace": traceback.format_exc(limit=12)}
    print(json.dumps(report, allow_nan=False, ensure_ascii=True))
