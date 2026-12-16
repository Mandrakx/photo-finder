from types import SimpleNamespace

import pytest

from core.vram import VramBudgetExceeded, VramPool, VramSnapshot, VramStateError, measure_torch_cuda


class FakeDevice:
    def __init__(self) -> None:
        self.residents: dict[str, int] = {}
        self.external_bytes = 0
        self.take_released_memory = False
        self.fail_unload = False
        self.events: list[tuple[str, str]] = []

    def measure(self) -> VramSnapshot:
        reserved = sum(self.residents.values())
        return VramSnapshot(100 - reserved - self.external_bytes, 100, reserved)

    def load(self, name: str, actual_bytes: int) -> str:
        self.residents[name] = actual_bytes
        self.events.append(("load", name))
        return name

    def unload(self, model: str) -> None:
        if self.fail_unload:
            raise OSError("failure")
        released = self.residents.pop(model)
        if self.take_released_memory:
            self.external_bytes += released
        self.events.append(("unload", model))


def use(pool, device, model, size=30, workspace=0, actual_size=None):
    return pool.use(
        (model, "v1"), model_bytes=size, workspace_bytes=workspace,
        load=lambda: device.load(model, size if actual_size is None else actual_size),
    )


def test_evicts_the_least_recently_used_inactive_model_before_loading() -> None:
    device = FakeDevice()
    pool = VramPool(budget_bytes=75, reserve_bytes=0, measure=device.measure, unload=device.unload)
    with use(pool, device, "a"), use(pool, device, "b"):
        pass
    with use(pool, device, "a") as again:
        assert again == "a"
    with use(pool, device, "c"):
        assert device.residents == {"a": 30, "c": 30}
    assert device.events == [("load", "a"), ("load", "b"), ("unload", "b"), ("load", "c")]


def test_remeasures_global_memory_to_preserve_reserve() -> None:
    device = FakeDevice()
    device.external_bytes = 20
    pool = VramPool(budget_bytes=100, reserve_bytes=20, measure=device.measure, unload=device.unload)
    with use(pool, device, "a", size=35):
        pass
    with use(pool, device, "b"):
        assert device.measure().free_bytes >= 20
    assert device.events == [("load", "a"), ("unload", "a"), ("load", "b")]

    device.take_released_memory = True
    with pytest.raises(VramBudgetExceeded), use(pool, device, "c", size=35):
        pass
    assert device.events[-1] == ("unload", "b")
    assert ("load", "c") not in device.events


def test_active_leases_and_workspace_stay_reserved_even_after_nested_use() -> None:
    device = FakeDevice()
    pool = VramPool(budget_bytes=80, reserve_bytes=0, measure=device.measure, unload=device.unload)
    with use(pool, device, "a", workspace=25):
        with use(pool, device, "a", workspace=10):
            pass
        with pytest.raises(VramBudgetExceeded), use(pool, device, "b"):
            pass
        assert device.residents == {"a": 30}
    with use(pool, device, "b"):
        assert device.residents == {"a": 30, "b": 30}


def test_failed_body_releases_lease_and_reservation() -> None:
    device = FakeDevice()
    pool = VramPool(budget_bytes=50, reserve_bytes=0, measure=device.measure, unload=device.unload)
    with pytest.raises(ValueError), use(pool, device, "a", workspace=15):
        raise ValueError("synthetic failing operation")
    with use(pool, device, "b", workspace=15):
        assert device.residents == {"b": 30}
    assert device.events == [("load", "a"), ("unload", "a"), ("load", "b")]


def test_drops_a_new_model_if_real_usage_exceeds_its_estimate() -> None:
    device = FakeDevice()
    pool = VramPool(budget_bytes=50, reserve_bytes=10, measure=device.measure, unload=device.unload)
    with pytest.raises(VramBudgetExceeded), use(pool, device, "large", actual_size=60):
        pass
    assert device.events == [("load", "large"), ("unload", "large")]
    assert device.residents == {}


def test_unload_failure_blocks_reuse_of_an_uncertain_model() -> None:
    device = FakeDevice()
    pool = VramPool(budget_bytes=50, reserve_bytes=0, measure=device.measure, unload=device.unload)
    with use(pool, device, "a"):
        pass
    device.fail_unload = True
    with pytest.raises(VramStateError), use(pool, device, "b"):
        pass
    with pytest.raises(VramStateError), use(pool, device, "a"):
        pass
    assert device.events == [("load", "a")]


def test_refuses_unmeasured_or_intrinsically_oversized_requests() -> None:
    device = FakeDevice()

    def unavailable():
        raise RuntimeError("no measurements")

    pool = VramPool(budget_bytes=50, reserve_bytes=0, measure=unavailable, unload=device.unload)
    with pytest.raises(VramBudgetExceeded), use(pool, device, "large", size=51):
        pass
    with pytest.raises(VramStateError), use(pool, device, "small"):
        pass
    assert device.events == []


def test_impossible_reserve_does_not_evict_an_idle_model() -> None:
    device = FakeDevice()
    pool = VramPool(budget_bytes=100, reserve_bytes=60, measure=device.measure, unload=device.unload)
    with use(pool, device, "a"):
        pass
    with pytest.raises(VramBudgetExceeded), use(pool, device, "large", size=50):
        pass
    assert device.events == [("load", "a")]


def test_cuda_adapter_measures_only_the_selected_device() -> None:
    torch = SimpleNamespace(
        cuda=SimpleNamespace(
            mem_get_info=lambda index: (90 - index, 100),
            memory_reserved=lambda index: index,
        ),
    )
    assert measure_torch_cuda(torch, 2) == VramSnapshot(88, 100, 2)
