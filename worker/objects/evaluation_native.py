"""RT-DETR FP32, qualification uniquement dans le processus Windows LPAC."""

import json
import os
import statistics
import sys
import time
import traceback
from contextlib import contextmanager
from pathlib import Path


MODEL = "onnx-community/rtdetr_r50vd"
REVISION = "b5266597ef253407995497df94da34f244bbec05"
MODEL_SHA256 = "b1a6aa26c56b7838b02c2b5fa66d312deee1295095ea5e85f5679a6f41eee855"


def compare(rows, expected, iou):
    remaining = list(expected)
    scores, overlaps = [], []
    for row in sorted(rows, key=lambda x: -x["score"]):
        matches = [(iou(row["xyxy_pixels"], ref["xyxy_pixels"]), i)
                   for i, ref in enumerate(remaining) if ref["class_id"] == row["class_id"]]
        if not matches:
            continue
        overlap, index = max(matches)
        if overlap >= 0.5:
            ref = remaining.pop(index)
            overlaps.append(overlap)
            scores.append(abs(row["score"] - ref["score"]))
    return dict(matched=len(scores), extra=len(rows) - len(scores), missing=len(remaining),
                min_iou=min(overlaps, default=None), max_score_delta=max(scores, default=None))


def parity_cases(root, Image, reference):
    reference.verify_files(root / "samples", reference.SAMPLES)
    images = {}
    for name in reference.SAMPLES:
        with Image.open(root / "samples" / name) as im:
            images[name] = im.convert("RGB")
    hard, hard_truth, _ = reference.difficult_cases(images)
    cat = images["chelsea.png"]
    pair = Image.new("RGB", (cat.width * 2, cat.height))
    pair.paste(cat, (0, 0))
    pair.paste(cat, (cat.width, 0))
    images["two-cats"] = pair
    images.update(hard)
    truth = {**reference.TRUTH, **hard_truth}
    expected = {}
    for filename in ["resultats-rt-detr.json", "resultats-rt-detr-difficiles.json"]:
        expected.update(json.loads((root / filename).read_text(encoding="utf-8"))["detections"])
    return images, truth, expected


@contextmanager
def open_detector(root):
    packages = root / "eval-packages"
    sys.path[:0] = [str(root), str(packages)]
    dlls = os.add_dll_directory(str(packages / "onnxruntime" / "capi"))
    import numpy as np
    import onnxruntime as ort
    from PIL import Image, __version__ as pillow_version
    import reference

    requested = (root / "provider.txt").read_text(encoding="ascii").strip()
    if requested not in {"CPUExecutionProvider", "DmlExecutionProvider"}:
        raise ValueError("Fournisseur inconnu.")
    reference.verify_files(root, {"model.onnx": MODEL_SHA256, "config.json": reference.MODEL_FILES["config.json"],
                                  "preprocessor_config.json": reference.MODEL_FILES["preprocessor_config.json"]})
    if requested not in ort.get_available_providers():
        raise RuntimeError(f"Fournisseur indisponible : {requested}")
    ort.disable_telemetry_events()
    opts = ort.SessionOptions()
    opts.enable_mem_pattern = False
    opts.execution_mode = ort.ExecutionMode.ORT_SEQUENTIAL
    opts.intra_op_num_threads = 4
    start = time.perf_counter()
    session = ort.InferenceSession(str(root / "model.onnx"), sess_options=opts, providers=[requested])
    session.disable_fallback()
    load_s = time.perf_counter() - start
    active = session.get_providers()
    if active[0] != requested:
        raise RuntimeError(f"Fournisseur principal inattendu : {active}")
    label_map = json.loads((root / "config.json").read_text())["id2label"]

    def infer(image):
        data = np.asarray(image.resize((640, 640), Image.Resampling.BILINEAR), dtype=np.float32)
        tensor = np.ascontiguousarray(data.transpose(2, 0, 1)[None] / np.float32(255))
        logits, regions = session.run(["logits", "pred_boxes"], {"pixel_values": tensor})
        scores = 1 / (1 + np.exp(-logits[0]))
        if not np.isfinite(scores).all() or not np.isfinite(regions).all():
            raise ValueError("Prédiction non finie.")
        rows = []
        for flat in np.argsort(scores, axis=None)[::-1][:300]:
            query, label = np.unravel_index(flat, scores.shape)
            score = float(scores[query, label])
            if score <= reference.SCORE:
                break
            x, y, w, h = regions[0, query].tolist()
            box = [(x-w/2)*image.width, (y-h/2)*image.height, (x+w/2)*image.width, (y+h/2)*image.height]
            rows.append({"class_id": int(label), "class": label_map[str(label)],
                         "score": score, "xyxy_pixels": box})
        return rows

    metadata = dict(model=MODEL, revision=REVISION, sha256=MODEL_SHA256, backend=ort.__version__,
                    numpy=np.__version__, pillow=pillow_version, requested=requested, providers=active,
                    load_seconds=load_s)
    try:
        yield infer, metadata
    finally:
        dlls.close()


def evaluate(make_cases=None, *, classes=None):
    root = Path(__file__).resolve().parent
    with open_detector(root) as (infer, metadata):
        from PIL import Image
        import reference

        if make_cases is None:
            images, truth, expected = parity_cases(root, Image, reference)
        else:
            images, truth = make_cases(root, Image, reference)
            expected = None
        infer(next(iter(images.values())))
        results = {}
        elapsed = []
        for name, image in images.items():
            start = time.perf_counter()
            detections = infer(image)
            elapsed.append(time.perf_counter() - start)
            results[name] = {"detections": detections, "seconds": elapsed[-1],
                             "counts": reference.score_image(detections, truth[name],
                                                             classes=reference.CLASSES if classes is None else classes)}
            if expected is not None:
                results[name]["comparison"] = compare(detections, expected[name], reference.iou)
    return dict(ok=True, **metadata, median_seconds=statistics.median(elapsed),
                images_per_second=len(elapsed)/sum(elapsed), images=results)


if __name__ == "__main__":
    try:
        report = evaluate()
    except Exception as error:
        report = dict(ok=False, error_type=type(error).__name__, error=str(error),
                      trace=traceback.format_exc(limit=12))
    print(json.dumps(report, ensure_ascii=True, allow_nan=False))
