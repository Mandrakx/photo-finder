"""Mesurer à chaud le parcours YuNet et SFace sur la copie annotée du groupe Apollo."""

import argparse
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory
from time import perf_counter

import cv2
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.qualify_profile import APOLLO_DIGEST, APOLLO_FILE, APOLLO_SCENE
from faces.qualify_resolution import manifest
from faces.qualify_sface_backends import align_apollo, prepare_ort_encoder


def windows_memory():
    """Lire les compteurs du processus pendant que ses sessions restent chargées."""
    pid = os.getpid()
    command = f"""
        $ErrorActionPreference = 'Stop'
        $process = Get-Process -Id {pid}
        $filter = "Name LIKE 'pid[_]{pid}[_]%'"
        $rows = @(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter $filter)
        $dedicated = ($rows | Measure-Object DedicatedUsage -Sum).Sum
        [ordered]@{{
            working_set_bytes = $process.WorkingSet64
            peak_working_set_bytes = $process.PeakWorkingSet64
            dedicated_gpu_bytes = [long]$dedicated
            gpu_adapter_rows = $rows.Count
        }} | ConvertTo-Json -Compress
    """
    output = subprocess.check_output(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command], text=True)
    return json.loads(output)


def gpu_utilization():
    import torch

    device = torch.cuda.get_device_properties(0)
    reading = subprocess.check_output(
        ["nvidia-smi", "--id=GPU-" + str(device.uuid), "--query-gpu=utilization.gpu",
         "--format=csv,noheader,nounits"], text=True, timeout=5,
    )
    percent = int(reading.strip())
    if not 0 <= percent <= 100:
        raise ValueError(f"Charge GPU invalide : {percent}")
    return percent


def measure(source, yunet, sface, profile, cuda=False, memory=False, fallback_percent=None):
    baseline = windows_memory() if memory else None
    registry = json.loads((Path(__file__).resolve().parents[2] / "crates/models/registry.json").read_text())
    for name, version, path in [("yunet", "2023mar", yunet), ("sface", "2021dec", sface)]:
        entry = next(m for m in registry if (m["model"], m["version"]) == (name, version))
        if hashlib.sha256(path.read_bytes()).hexdigest() != entry["sha256"]:
            raise ValueError(f"Poids différents du registre pour {name}")

    detector = cv2.FaceDetectorYN.create(str(yunet), "", (320, 320), score_threshold=0.9)
    recognizer = cv2.FaceRecognizerSF.create(str(sface), "")
    encode = recognizer.feature
    references = None
    lowest_cosine = 1.0
    gpu_percent = None
    timings = []
    for run in range(21):
        output = profile / f"apollo-{run}.npz"
        start = perf_counter()
        data = np.frombuffer(source.read_bytes(), np.uint8)
        pixels = cv2.imdecode(data, cv2.IMREAD_COLOR)
        decoded = perf_counter()
        detector.setInputSize(pixels.shape[1::-1])
        _, rows = detector.detect(pixels)
        detected = perf_counter()
        crops = align_apollo(pixels, rows, recognizer)
        aligned = perf_counter()
        if run == 0 and fallback_percent is not None:
            gpu_percent = gpu_utilization()
            cuda = gpu_percent < fallback_percent
        if run == 0 and cuda:
            reference_vectors = np.vstack([recognizer.feature(crop).copy() for crop in crops.values()]).astype(np.float64)
            references = reference_vectors / np.linalg.norm(reference_vectors, axis=1, keepdims=True)
            encode = prepare_ort_encoder(sface, "CUDAExecutionProvider", profile, next(iter(crops.values())))
        vectors = {name: encode(crop).copy() for name, crop in crops.items()}
        encoded = perf_counter()
        np.savez(output, **vectors)
        saved = perf_counter()
        with np.load(output, allow_pickle=False) as archive:
            if set(archive.files) != set(APOLLO_SCENE):
                raise ValueError("Régions Apollo manquantes")
            for name, vector in vectors.items():
                if vector.shape != (1, 128) or not np.isfinite(vector).all() or not vector.any():
                    raise ValueError(f"Empreinte invalide pour {name}")
                np.testing.assert_array_equal(archive[name], vector)
        if cuda:
            candidates = np.vstack(list(vectors.values())).astype(np.float64)
            agreement = (candidates / np.linalg.norm(candidates, axis=1, keepdims=True)) @ references.T
            cosine = float(agreement.diagonal().min())
            if cosine < 0.9999 or not np.array_equal(agreement.argmax(axis=1), np.arange(len(crops))):
                raise ValueError(f"Empreintes CUDA différentes des références OpenCV : {cosine}")
            lowest_cosine = min(lowest_cosine, cosine)
        if run:
            timings.append((decoded - start, detected - decoded, aligned - detected, encoded - aligned,
                            saved - encoded, saved - start))

    stages = ("read_decode", "detect", "match_align", "encode", "write", "total")
    milliseconds = {name: round(1000 * median(times), 3) for name, times in zip(stages, zip(*timings))}
    result = dict(sface_backend="cuda" if cuda else "opencv-cpu", min_cpu_cosine=lowest_cosine if cuda else None,
                opencv=cv2.__version__, timed_passes=len(timings), faces_per_photo=len(APOLLO_SCENE),
                median_ms=milliseconds, photos_per_second=len(timings) / sum(t[-1] for t in timings))
    result["region_sha256"] = {name: hashlib.sha256(vector.tobytes()).hexdigest() for name, vector in vectors.items()}
    if gpu_percent is not None:
        result.update(gpu_percent_at_selection=gpu_percent, fallback_percent=fallback_percent)
    if memory:
        final = windows_memory()
        if cuda and not final["dedicated_gpu_bytes"]:
            raise RuntimeError("Mémoire dédiée CUDA introuvable pour le processus")
        result.update(memory_before_models=baseline, memory_after_passes=final)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("samples", "yunet", "sface"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--cuda", action="store_true", help="Encoder avec ONNX Runtime CUDA et comparer à OpenCV CPU")
    parser.add_argument("--windows-memory", action="store_true", help="Relever la RAM et la mémoire GPU dédiée du PID")
    parser.add_argument("--fallback-percent", type=int, metavar="1..100",
                        help="Avec --cuda, choisir OpenCV CPU si la charge GPU atteint ce pourcentage")
    args = parser.parse_args()
    if args.fallback_percent is not None and (not args.cuda or not 1 <= args.fallback_percent <= 100):
        parser.error("--fallback-percent exige --cuda et un pourcentage entre 1 et 100")
    before = manifest(args.samples)
    if before[APOLLO_FILE][2] != APOLLO_DIGEST:
        raise ValueError("Copie Apollo différente de celle annotée")
    try:
        with TemporaryDirectory() as profile:
            result = measure(args.samples / APOLLO_FILE, args.yunet, args.sface, Path(profile), args.cuda,
                             args.windows_memory, args.fallback_percent)
    finally:
        if manifest(args.samples) != before:
            raise RuntimeError("Manifeste des copies modifié")
    print(json.dumps(dict(**result, manifest_files=len(before))))


if __name__ == "__main__":
    main()
