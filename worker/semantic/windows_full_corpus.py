"""SRC-001-B. Entry point for the full Windows LPAC reference evaluation."""

import json
import statistics
import sys
import time
from pathlib import Path


def compare(images, reference, image_vector, text_vector):
    import numpy as np
    from evaluation_corpus import CASES

    names = list(images)
    rows = reference["rankings"]
    phrases = {phrase for _, direct, other in CASES.values() for phrase in (direct, other)}
    if len(images) != 30 or len(rows) != 20 or {r["query"] for r in rows} != phrases:
        raise ValueError("unexpected corpus")

    image_ms = []
    vectors = []
    for image in images.values():
        start = time.perf_counter()
        vectors.append(image_vector(image))
        image_ms.append(1000 * (time.perf_counter() - start))
    vectors = np.stack(vectors)
    text_ms = []
    results = []
    for row in rows:
        start = time.perf_counter()
        scores = vectors @ text_vector(row["query"])
        if not np.isfinite(scores).all():
            raise ValueError("nonfinite cosine")
        ranking = sorted(range(len(names)), key=lambda i: (-scores[i], names[i]))
        text_ms.append(1000 * (time.perf_counter() - start))
        top = [names[i] for i in ranking[:10]]
        expected = row["cosine_top10"]
        error = max(abs(float(scores[names.index(name)]) - score) for name, score in expected)
        results.append({
            "query": row["query"],
            "top10_match": top == [name for name, _ in expected],
            "top": top[0],
            "max_abs_error": error,
        })
    return {
        "ok": all(r["top10_match"] and r["max_abs_error"] < 0.0001 for r in results),
        "images": len(images),
        "image_median_ms": statistics.median(image_ms),
        "query_median_ms": statistics.median(text_ms),
        "numpy": np.__version__,
        "results": results,
    }


if __name__ == "__main__":
    # -I excludes the entry point's directory. Load the adjacent trusted probes.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from windows_cpu_probe import run

    try:
        print(json.dumps(run(compare)))
    except Exception as error:
        print(json.dumps({"ok": False, "error": str(error)}))
