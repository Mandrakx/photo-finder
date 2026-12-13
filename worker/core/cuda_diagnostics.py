"""Diagnostic local de CUDA, sans modèle ni données de photothèque."""

import warnings
from types import ModuleType
from typing import TypedDict


class CudaDevice(TypedDict):
    index: int
    name: str
    compute_capability: tuple[int, int]
    memory_total_bytes: int
    memory_available_bytes: int
    memory_used_bytes: int
    usable_precisions: list[str]


class CudaDiagnostic(TypedDict):
    status: str
    reason: str | None
    cuda_runtime: str | None
    devices: list[CudaDevice]


def _result(
    reason: str | None,
    cuda_runtime: str | None = None,
    devices: list[CudaDevice] | None = None,
) -> CudaDiagnostic:
    return {
        "status": "available" if reason is None else "unavailable",
        "reason": reason,
        "cuda_runtime": cuda_runtime,
        "devices": devices if devices is not None else [],
    }


def _probe_device(torch: ModuleType, index: int) -> CudaDevice:
    device = torch.device("cuda", index)
    properties = torch.cuda.get_device_properties(device)
    usable_precisions = []
    for precision in ("float32", "float16", "bfloat16"):
        try:
            matrix = torch.tensor([[1.0, 2.0], [3.0, 4.0]], dtype=getattr(torch, precision), device=device)
            if (matrix @ matrix).tolist() == [[7.0, 10.0], [15.0, 22.0]]:
                usable_precisions.append(precision)
        except (RuntimeError, ValueError):
            continue
        finally:
            # Libère la référence avant de tester une autre précision ou un autre périphérique.
            matrix = None

    available, total = torch.cuda.mem_get_info(device)
    return {
        "index": index,
        "name": properties.name,
        "compute_capability": (properties.major, properties.minor),
        "memory_total_bytes": total,
        "memory_available_bytes": available,
        "memory_used_bytes": total - available,
        "usable_precisions": usable_precisions,
    }


def diagnose_cuda() -> CudaDiagnostic:
    """Vérifie la disponibilité au moment du diagnostic et ne restitue aucun détail d’exception."""
    with warnings.catch_warnings():
        # PyTorch peut inclure des chemins de son installation dans les avertissements.
        warnings.simplefilter("ignore")
        try:
            import torch
        except ModuleNotFoundError as error:
            return _result("pytorch_missing" if error.name == "torch" else "pytorch_load_failed")
        except (ImportError, OSError, RuntimeError):
            return _result("pytorch_load_failed")

        cuda_runtime = torch.version.cuda
        if cuda_runtime is None:
            return _result("pytorch_without_cuda")
        try:
            if not torch.cuda.is_available():
                return _result("cuda_unavailable", cuda_runtime)
            count = torch.cuda.device_count()
        except (OSError, RuntimeError, AssertionError):
            return _result("cuda_probe_failed", cuda_runtime)

        devices = []
        for index in range(count):
            try:
                devices.append(_probe_device(torch, index))
            except (OSError, RuntimeError, AssertionError, ValueError):
                continue
        if not devices:
            return _result("cuda_probe_failed", cuda_runtime)
        reason = None if any(device["usable_precisions"] for device in devices) else "cuda_no_usable_precision"
        return _result(reason, cuda_runtime, devices)
