"""AI-011 reference measurement. Run with the Windows CUDA worker's python -B."""

import argparse
import json
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory

import torch


def collector_samples(executable):
    result = subprocess.run(
        [executable, "--exact", "background_usage::tests::windows_gpu_rest_samples",
         "--ignored", "--nocapture"],
        capture_output=True, text=True, timeout=30, check=True,
    )
    samples = [int(value) for value in re.findall(r"^GPU_SAMPLE=(\d+)$", result.stdout, re.M)]
    if len(samples) != 5:
        raise RuntimeError(f"Expected five Windows collector readings: {result.stdout}")
    return samples


def measure(device_uuid, phase, collector):
    # Let the driver's previous utilization window expire at each transition.
    time.sleep(2)
    with ThreadPoolExecutor(max_workers=1) as pool:
        probe = pool.submit(collector_samples, collector) if collector else None
        readings = []
        for index in range(5):
            if index:
                time.sleep(1)
            output = subprocess.check_output(
                [
                    "nvidia-smi",
                    "--id=GPU-" + device_uuid,
                    "--query-gpu=utilization.gpu",
                    "--format=csv,noheader,nounits",
                ],
                text=True,
                timeout=5,
            )
            percent = int(output.strip())
            if not 0 <= percent <= 100:
                raise ValueError(f"Invalid GPU utilization: {percent}")
            readings.append(percent)
        if probe:
            observed = probe.result()
            print(f"{phase} collector: {observed} %, median {median(observed)} %", flush=True)
            if abs(median(readings) - median(observed)) > 5:
                raise RuntimeError("Collector and reference medians differ by more than 5 points")
    print(f"{phase}: {readings} %, median {median(readings)} %", flush=True)
    return median(readings)


def qualify_admission(executable, device_uuid, catalog=False):
    test = "worker::scheduler::planning::tests::gpu_batch_waits_for_external_load_then_runs_at_rest"
    if catalog:
        test = "library::background_jobs::tests::gpu_catalog_batch_waits_then_computes_on_cuda"
    with TemporaryDirectory() as directory:
        profile = Path(directory)
        config = profile / "config"
        config.mkdir()
        usage = dict(enabled=True, idleSeconds=1, cpuResume=90, cpuSuspend=99,
                     gpuResume=25, gpuSuspend=75)
        settings = {"enabled": False, "windows": [], "lowUsage": usage}
        (config / "settings.json").write_text(json.dumps({"version": 1, "backgroundSchedule": settings}))
        matrix = torch.ones((4096, 4096), device="cuda:0", dtype=torch.float16)
        result = torch.empty_like(matrix)
        with subprocess.Popen(
            [executable, "--exact", test, "--ignored", "--nocapture"],
            env={**os.environ, "PHOTO_FINDER_GPU_TEST_PROFILE": directory,
                 "PHOTO_FINDER_GPU_TEST_PYTHON": sys.executable},
        ) as probe:
            try:
                deadline = time.monotonic() + 45
                while not (profile / "observed-wait").exists():
                    if probe.poll() is not None or time.monotonic() >= deadline:
                        raise RuntimeError("Scheduler did not report five GPU waits under load")
                    torch.mm(matrix, matrix, out=result)
                    torch.cuda.synchronize()
                percent = int(subprocess.check_output(
                    ["nvidia-smi", "--id=GPU-" + device_uuid, "--query-gpu=utilization.gpu",
                     "--format=csv,noheader,nounits"], text=True, timeout=5,
                ).strip())
                print(f"GPU load at fifth wait: {percent} % (resume 25 %, suspend 75 %)", flush=True)
                if percent < usage["gpuSuspend"]:
                    raise RuntimeError("Expected GPU load above the profile suspension threshold")
                (profile / "load-stopped").touch()
                if probe.wait(timeout=30):
                    raise RuntimeError("GPU admission test failed")
            finally:
                if probe.poll() is None:
                    probe.kill()


def load_until_webview_observation(device_uuid):
    matrix = torch.ones((4096, 4096), device="cuda:0", dtype=torch.float16)
    result = torch.empty_like(matrix)
    deadline = time.monotonic() + 90
    started = time.monotonic()
    ready = Path("load-ready")
    while not Path("observed-wait").exists():
        if time.monotonic() >= deadline:
            raise RuntimeError("Timed out before WebView observed GPU wait")
        torch.mm(matrix, matrix, out=result)
        torch.cuda.synchronize()
        if time.monotonic() - started >= 2 and not ready.exists():
            ready.touch()
    percent = int(subprocess.check_output(
        ["nvidia-smi", "--id=GPU-" + device_uuid, "--query-gpu=utilization.gpu",
         "--format=csv,noheader,nounits"], text=True, timeout=5,
    ).strip())
    print(f"GPU load at WebView observation: {percent} %", flush=True)
    if percent < 75:
        raise RuntimeError("GPU below suspension threshold at WebView observation")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--collector-test", help="Rust photo_finder library test executable")
    parser.add_argument("--admission-test", help="Run the real GPU batch admission test")
    parser.add_argument("--catalog-test", help="Run the catalog dispatcher with a CUDA calculation")
    parser.add_argument("--webview-load", action="store_true", help="Hold CUDA load until the WebView driver observes both cards")
    args = parser.parse_args()
    collector = args.collector_test
    device = torch.cuda.get_device_properties(0)
    if device.name != "NVIDIA GeForce RTX 3090":
        raise RuntimeError(f"Expected RTX 3090, found {device.name}")
    print(f"{device.name}, torch {torch.__version__}", flush=True)
    device_uuid = str(device.uuid)
    if args.webview_load:
        load_until_webview_observation(device_uuid)
        return
    if args.catalog_test:
        qualify_admission(args.catalog_test, device_uuid, catalog=True)
        return
    if args.admission_test:
        qualify_admission(args.admission_test, device_uuid)
        return
    before = measure(device_uuid, "idle", collector)
    matrix = torch.ones((4096, 4096), device="cuda:0", dtype=torch.float16)
    result = torch.empty_like(matrix)
    with ThreadPoolExecutor(max_workers=1) as pool:
        measurement = pool.submit(measure, device_uuid, "matrix multiplication", collector)
        while not measurement.done():
            torch.mm(matrix, matrix, out=result)
            torch.cuda.synchronize()
        loaded = measurement.result()
    del matrix, result
    torch.cuda.empty_cache()
    after = measure(device_uuid, "after load", collector)
    if max(before, after) > 25 or loaded < 75:
        raise RuntimeError("Expected idle medians <= 25 % and load median >= 75 %")


if __name__ == "__main__":
    main()
