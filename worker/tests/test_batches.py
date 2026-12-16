import json
from io import BytesIO, StringIO

import pytest

from core.batches import MAX_BATCH_ITEMS, BatchModel, GpuBatchBackend
from core.inference import ItemFailure
from core.stdio import serve
from core.vram import VramPool, VramSnapshot


def exchange(backend, items):
    request = {"version": 1, "id": "test", "method": "infer", "params": {
        "model": "synth", "model_version": "v1", "items": items,
    }}
    output, diagnostics = BytesIO(), StringIO()
    assert serve(BytesIO(json.dumps(request).encode() + b"\n"), output, diagnostics, backend=backend) == 0
    assert diagnostics.getvalue() == ""
    return json.loads(output.getvalue())


class Native:
    models = (("synth", "v1"),)
    devices = ("cpu",)

    def __init__(self, limit=2):
        self.limit = limit
        self.calls = []

    def batch_limit(self, model, version):
        return self.limit

    def infer_batch(self, model, version, items):
        self.calls.append([item.item_id for item in items])
        return {
            item.item_id: ItemFailure.INVALID if item.input_ref == "unreadable" else {"seen": item.input_ref}
            for item in reversed(items)
        }


def test_native_batches_preserve_order_partial_tail_and_individual_failures():
    backend = Native()
    refs = ["t0", "t1", "../source", "unreadable", "t4"]
    response = exchange(backend, [{"item_id": f"i{i}", "input_ref": ref} for i, ref in enumerate(refs)])
    assert backend.calls == [["i0", "i1"], ["i3"], ["i4"]]
    result = response["result"]["items"]
    assert [r["item_id"] for r in result] == ["i0", "i1", "i2", "i3", "i4"]
    assert [r["output"] for r in result if "output" in r] == [{"seen": ref} for ref in ["t0", "t1", "t4"]]
    assert [r["error"]["code"] for r in result if "error" in r] == ["INVALID_REQUEST"] * 2


def test_empty_request_keeps_v1_contract_and_bound_limits_large_requests():
    backend = Native(10000)
    assert exchange(backend, [])["error"]["code"] == "INVALID_REQUEST"
    assert backend.calls == []
    inputs = [{"item_id": f"i{i}", "input_ref": "tmp"} for i in range(2 * MAX_BATCH_ITEMS + 1)]
    assert len(exchange(backend, inputs)["result"]["items"]) == len(inputs)
    assert list(map(len, backend.calls)) == [MAX_BATCH_ITEMS, MAX_BATCH_ITEMS, 1]


def test_missing_or_unexpected_output_ids_are_never_misattributed():
    backend = Native()
    backend.infer_batch = lambda model, version, items: {"other": {"seen": "wrong"}}
    result = exchange(backend, [{"item_id": "wanted", "input_ref": "tmp"}])["result"]["items"]
    assert result[0]["item_id"] == "wanted"
    assert result[0]["error"]["code"] == "INTERNAL_ERROR"


def test_gpu_admission_covers_the_whole_batch_and_releases_workspace_on_failure():
    calls = []
    pool = VramPool(budget_bytes=65, reserve_bytes=5, measure=lambda: VramSnapshot(100, 100, 0), unload=lambda _: None)

    def forward(resident, items):
        calls.append((resident, len(items)))
        if any(item.input_ref == "fault" for item in items):
            raise RuntimeError("synthetic backend failure")
        return {item.item_id: {"ok": True} for item in items}

    backend = GpuBatchBackend("cuda0", pool, {("synth", "v1"): BatchModel(20, 20, 4, lambda: "resident", forward)})
    def run(refs):
        return exchange(backend, [{"item_id": str(i), "input_ref": ref} for i, ref in enumerate(refs)])["result"]["items"]
    assert [r["error"]["code"] for r in run(["a", "b", "c"])] == ["GPU_MEMORY"] * 3
    assert not calls
    assert run(["fault"])[0]["error"]["code"] == "INTERNAL_ERROR"
    assert [r["output"] for r in run(["a", "b"])] == [{"ok": True}] * 2
    assert calls == [("resident", 1), ("resident", 2)]


@pytest.mark.parametrize("limit", [0, -1, True])
def test_invalid_backend_limit_fails_before_loading_images(limit):
    backend = Native(limit)
    result = exchange(backend, [{"item_id": "i", "input_ref": "tmp"}])
    assert result["error"]["code"] == "INTERNAL_ERROR"
    assert not backend.calls

def test_torch_oom_releases_batch_before_reply_and_preserves_partial_success(monkeypatch):
    from types import SimpleNamespace
    import sys

    class TorchOOM(RuntimeError):
        pass

    events = []
    def cleanup():
        # Toute la réservation du premier lot doit être disponible.
        with pool.use(("synth", "v1"), model_bytes=10, workspace_bytes=20, load=object):
            events.append("released")

    monkeypatch.setitem(sys.modules, "torch", SimpleNamespace(
        cuda=SimpleNamespace(OutOfMemoryError=TorchOOM, empty_cache=cleanup)))
    pool = VramPool(budget_bytes=30, reserve_bytes=0, measure=lambda: VramSnapshot(30, 30, 0), unload=lambda _: None)

    def forward(resident, items):
        if items[0].input_ref == "oom":
            raise TorchOOM()
        return {items[0].item_id: {"ok": True}, items[1].item_id: ItemFailure.MEMORY}

    backend = GpuBatchBackend("cuda0", pool, {("synth", "v1"): BatchModel(10, 10, 2, object, forward)})
    def run(refs):
        return exchange(backend, [{"item_id": str(i), "input_ref": ref} for i, ref in enumerate(refs)])["result"]["items"]
    assert run(["oom"])[0]["error"]["code"] == "GPU_MEMORY"
    results = run(["ok", "limited"])
    assert results[0]["output"] == {"ok": True}
    assert results[1]["error"]["code"] == "GPU_MEMORY"
    assert events == ["released", "released"]

    def fail_cleanup():
        raise RuntimeError("synthetic release failure")

    monkeypatch.setattr(sys.modules["torch"].cuda, "empty_cache", fail_cleanup)
    results = run(["ok", "limited"])
    assert results[0]["output"] == {"ok": True}
    assert results[1]["error"]["code"] == "INTERNAL_ERROR"
