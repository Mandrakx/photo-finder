"""AI-011 reference measurement. Run with the Windows CUDA worker's python -B."""

import subprocess
import time
from concurrent.futures import ThreadPoolExecutor
from statistics import median

import torch


def measure(device_uuid, phase):
    # Let the driver's previous utilization window expire at each transition.
    time.sleep(2)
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
    print(f"{phase}: {readings} %, median {median(readings)} %", flush=True)
    return median(readings)


def main():
    device = torch.cuda.get_device_properties(0)
    if device.name != "NVIDIA GeForce RTX 3090":
        raise RuntimeError(f"Expected RTX 3090, found {device.name}")
    print(f"{device.name}, torch {torch.__version__}", flush=True)
    device_uuid = str(device.uuid)
    before = measure(device_uuid, "idle")
    matrix = torch.ones((4096, 4096), device="cuda:0", dtype=torch.float16)
    result = torch.empty_like(matrix)
    with ThreadPoolExecutor(max_workers=1) as pool:
        measurement = pool.submit(measure, device_uuid, "matrix multiplication")
        while not measurement.done():
            torch.mm(matrix, matrix, out=result)
            torch.cuda.synchronize()
        loaded = measurement.result()
    del matrix, result
    torch.cuda.empty_cache()
    after = measure(device_uuid, "after load")
    if max(before, after) > 25 or loaded < 75:
        raise RuntimeError("Expected idle medians <= 25 % and load median >= 75 %")


if __name__ == "__main__":
    main()
