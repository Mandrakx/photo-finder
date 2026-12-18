"""AI-011 reference measurement. Run with the Windows CUDA worker's python -B."""

import argparse
import re
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor
from statistics import median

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


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--collector-test", help="Rust photo_finder library test executable")
    collector = parser.parse_args().collector_test
    device = torch.cuda.get_device_properties(0)
    if device.name != "NVIDIA GeForce RTX 3090":
        raise RuntimeError(f"Expected RTX 3090, found {device.name}")
    print(f"{device.name}, torch {torch.__version__}", flush=True)
    device_uuid = str(device.uuid)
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
