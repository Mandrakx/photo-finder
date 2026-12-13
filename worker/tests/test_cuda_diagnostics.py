import json
import sys
from types import SimpleNamespace

from core.__main__ import main
from core.cuda_diagnostics import diagnose_cuda


def test_minimal_worker_reports_unavailable_as_json(monkeypatch, capsys) -> None:
    monkeypatch.setitem(sys.modules, "torch", None)
    monkeypatch.setattr(sys, "argv", ["core", "--diagnose-cuda"])

    assert main() == 0
    captured = capsys.readouterr()
    assert not captured.err
    assert json.loads(captured.out) == {
        "status": "unavailable",
        "reason": "pytorch_missing",
        "cuda_runtime": None,
        "devices": [],
    }


def test_cpu_build_reports_no_cuda(monkeypatch) -> None:
    monkeypatch.setitem(sys.modules, "torch", SimpleNamespace(version=SimpleNamespace(cuda=None)))

    assert diagnose_cuda()["reason"] == "pytorch_without_cuda"


def test_failing_cuda_initialization_does_not_expose_paths(monkeypatch, capsys) -> None:
    def fail() -> bool:
        raise RuntimeError(r"C:\dossier-prive\driver")

    torch = SimpleNamespace(
        version=SimpleNamespace(cuda="12.8"),
        cuda=SimpleNamespace(is_available=fail),
    )
    monkeypatch.setitem(sys.modules, "torch", torch)
    monkeypatch.setattr(sys, "argv", ["core", "--diagnose-cuda"])

    assert main() == 0
    captured = capsys.readouterr()
    assert not captured.err
    assert "dossier-prive" not in captured.out
    assert json.loads(captured.out)["reason"] == "cuda_probe_failed"


def test_reports_memory_and_only_precisions_that_pass_the_calculation(monkeypatch) -> None:
    class GoodMatrix:
        def __matmul__(self, _other):
            return self

        def tolist(self):
            return [[7.0, 10.0], [15.0, 22.0]]

    def tensor(_values, *, dtype, device):
        assert device == ("cuda", 0)
        if dtype == "bf16":
            raise RuntimeError("unsupported")
        return GoodMatrix()

    torch = SimpleNamespace(
        version=SimpleNamespace(cuda="12.8"),
        cuda=SimpleNamespace(
            is_available=lambda: True,
            device_count=lambda: 1,
            get_device_properties=lambda _device: SimpleNamespace(name="GPU synthétique", major=8, minor=6),
            mem_get_info=lambda _device: (20, 24),
        ),
        device=lambda kind, index: (kind, index),
        tensor=tensor,
        float32="f32",
        float16="f16",
        bfloat16="bf16",
    )
    monkeypatch.setitem(sys.modules, "torch", torch)

    report = diagnose_cuda()
    assert report["status"] == "available"
    assert report["devices"] == [
        {
            "index": 0,
            "name": "GPU synthétique",
            "compute_capability": (8, 6),
            "memory_total_bytes": 24,
            "memory_available_bytes": 20,
            "memory_used_bytes": 4,
            "usable_precisions": ["float32", "float16"],
        },
    ]
