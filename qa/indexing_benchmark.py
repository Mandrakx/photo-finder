"""Measure the complete offline indexing pipeline before building the gallery."""

import math
from collections.abc import Callable, Mapping
from dataclasses import dataclass
from pathlib import Path
from tempfile import mkdtemp
from time import perf_counter

TARGET_PHOTOS = 60_000
TARGET_SECONDS = 12 * 60 * 60
REPETITIONS = 3
PHASES = (
    "read",
    "decode",
    "thumbnails",
    "image_analysis",
    "face_analysis",
    "object_detection",
    "gps_geocoding",
    "catalog",
)


@dataclass(frozen=True)
class IndexingResult:
    catalogued_photos: int
    failed_photos: int
    phase_seconds: Mapping[str, float]


IndexSample = Callable[[Path, Path], IndexingResult]


def measure_three_passes(measure, sample_size):
    """Apply the same throughput projection to three independently timed runs."""
    if type(sample_size) is not int or sample_size < 1:
        raise ValueError("sample_size must be a positive integer")
    runs = []
    for _ in range(REPETITIONS):
        run = measure()
        elapsed = run["seconds"]
        if not math.isfinite(elapsed) or elapsed <= 0:
            raise ValueError("invalid elapsed time")
        run["photos_per_second"] = sample_size / elapsed
        run["projected_seconds"] = elapsed * TARGET_PHOTOS / sample_size
        runs.append(run)
    return runs


def benchmark(
    index_sample: IndexSample,
    *,
    source: Path,
    workspace: Path,
    medium: str,
    sample_size: int,
) -> dict:
    """Run the trusted local indexer with a fresh catalogue and cache each time.

    The caller provides a read-only source and an approved local application
    directory. The indexer must await successful catalogue publication before
    returning. Run directories remain in the workspace for local inspection.
    """
    if medium not in {"ssd", "hdd", "nas"}:
        raise ValueError("medium must be ssd, hdd or nas")
    if type(sample_size) is not int or sample_size < 1:
        raise ValueError("sample_size must be a positive integer")

    source = source.resolve(strict=True)
    workspace = workspace.resolve(strict=True)
    if not source.is_dir() or not workspace.is_dir():
        raise ValueError("source and workspace must be directories")
    if source.is_relative_to(workspace) or workspace.is_relative_to(source):
        raise ValueError("source and workspace must be separate")

    def measure():
        run_dir = Path(mkdtemp(prefix="photo-finder-bench-", dir=workspace))
        started = perf_counter()
        result = index_sample(source, run_dir)
        elapsed = perf_counter() - started
        if result.failed_photos != 0 or result.catalogued_photos != sample_size:
            raise ValueError("indexing did not publish the complete sample")
        if result.phase_seconds.keys() != set(PHASES) or any(
            not math.isfinite(value) or value < 0
            for value in result.phase_seconds.values()
        ):
            raise ValueError("indexer must report valid durations for all phases")
        return {"seconds": elapsed, "phase_seconds": dict(result.phase_seconds)}

    runs = measure_three_passes(measure, sample_size)
    projections = [run["projected_seconds"] for run in runs]
    slowest = max(projections)
    verdict = "target_met"
    if min(projections) <= TARGET_SECONDS < slowest:
        verdict = "increase_sample"
    elif slowest > TARGET_SECONDS:
        verdict = "target_missed"

    return {
        "medium": medium,
        "sample_size": sample_size,
        "target_photos": TARGET_PHOTOS,
        "target_seconds": TARGET_SECONDS,
        "runs": runs,
        "slowest_projected_seconds": slowest,
        "verdict": verdict,
    }
