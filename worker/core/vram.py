"""Admission mémoire des modèles et des lots d'un backend CUDA."""

from collections import OrderedDict
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from threading import Lock
from types import ModuleType
from typing import Generic, TypeVar


Model = TypeVar("Model")
ModelKey = tuple[str, str]  # Modèle et version.


class VramBudgetExceeded(RuntimeError):
    """Les ressources demandées dépassent le budget ou la mémoire libre."""


class VramStateError(RuntimeError):
    """L'état réel de la mémoire GPU ne peut plus être établi."""


def _is_byte_count(value: int) -> bool:
    return type(value) is int and value >= 0


@dataclass(frozen=True)
class VramSnapshot:
    free_bytes: int
    total_bytes: int
    reserved_by_worker_bytes: int

    def __post_init__(self) -> None:
        if not (
            all(_is_byte_count(value) for value in (self.free_bytes, self.total_bytes, self.reserved_by_worker_bytes))
            and self.total_bytes > 0
            and max(self.free_bytes, self.reserved_by_worker_bytes) <= self.total_bytes
        ):
            raise ValueError("Mesure de mémoire GPU invalide.")


def measure_torch_cuda(torch: ModuleType, device: int) -> VramSnapshot:
    """Lit les compteurs d'un périphérique sans relancer le diagnostic de précision."""
    free, total = torch.cuda.mem_get_info(device)
    return VramSnapshot(free, total, torch.cuda.memory_reserved(device))


@dataclass
class _Resident(Generic[Model]):
    model: Model
    estimated_bytes: int
    users: int = 0


class VramPool(Generic[Model]):
    """Arbitre les admissions sur un périphérique et décharge les résidents inactifs."""

    def __init__(
        self,
        *,
        budget_bytes: int,
        reserve_bytes: int,
        measure: Callable[[], VramSnapshot],
        unload: Callable[[Model], None],
    ) -> None:
        if not _is_byte_count(budget_bytes) or budget_bytes == 0 or not _is_byte_count(reserve_bytes):
            raise ValueError("Budget ou réserve de mémoire GPU invalide.")
        self._budget_bytes = budget_bytes
        self._reserve_bytes = reserve_bytes
        self._measure = measure
        self._unload = unload
        self._residents: OrderedDict[ModelKey, _Resident[Model]] = OrderedDict()
        self._workspaces = 0
        self._unload_failed = False
        self._lock = Lock()

    def _evict(self, key: ModelKey) -> None:
        try:
            self._unload(self._residents[key].model)
        except Exception as error:
            self._unload_failed = True
            raise VramStateError("Le déchargement du modèle GPU a échoué.") from error
        del self._residents[key]

    def _admit(self, key: ModelKey, extra_bytes: int) -> None:
        needed = self._workspaces + extra_bytes
        pinned = sum(
            entry.estimated_bytes for other, entry in self._residents.items() if other == key or entry.users > 0
        )
        if pinned + needed > self._budget_bytes:
            raise VramBudgetExceeded("Le budget de mémoire GPU ne permet pas cette opération.")

        while True:
            try:
                memory = self._measure()
            except Exception as error:
                raise VramStateError("La mémoire GPU ne peut pas être mesurée.") from error
            estimated = sum(entry.estimated_bytes for entry in self._residents.values())
            contained = max(estimated, memory.reserved_by_worker_bytes)
            physical_free = min(memory.free_bytes, memory.total_bytes - memory.reserved_by_worker_bytes)
            if (
                contained + needed <= self._budget_bytes
                and needed + self._reserve_bytes <= physical_free
            ):
                return
            if pinned + needed + self._reserve_bytes > memory.total_bytes:
                raise VramBudgetExceeded("La réserve de mémoire GPU ne permet pas cette opération.")

            victim = next(
                (other for other, entry in self._residents.items() if other != key and entry.users == 0),
                None,
            )
            if victim is None:
                raise VramBudgetExceeded("Le budget de mémoire GPU ne permet pas cette opération.")
            self._evict(victim)

    @contextmanager
    def use(
        self, key: ModelKey, *, model_bytes: int, load: Callable[[], Model], workspace_bytes: int = 0
    ) -> Iterator[Model]:
        """Protège la résidence du modèle et la réservation de travail jusqu'à la fin du bloc."""
        if not _is_byte_count(model_bytes) or model_bytes == 0 or not _is_byte_count(workspace_bytes):
            raise ValueError("Estimation de mémoire GPU invalide.")
        if model_bytes + workspace_bytes > self._budget_bytes:
            raise VramBudgetExceeded("Le budget de mémoire GPU ne permet pas cette opération.")

        with self._lock:
            if self._unload_failed:
                raise VramStateError("Le backend GPU doit être réinitialisé.")
            entry = self._residents.get(key)
            if entry is None:
                self._admit(key, model_bytes + workspace_bytes)
                entry = _Resident(load(), model_bytes)
                self._residents[key] = entry
                try:
                    self._admit(key, workspace_bytes)
                except (VramBudgetExceeded, VramStateError):
                    self._evict(key)
                    raise
            else:
                if model_bytes != entry.estimated_bytes:
                    raise ValueError("L’estimation a changé pour une version de modèle résidente.")
                self._admit(key, workspace_bytes)

            entry.users += 1
            self._workspaces += workspace_bytes
            self._residents.move_to_end(key)

        try:
            yield entry.model
        finally:
            with self._lock:
                entry.users -= 1
                self._workspaces -= workspace_bytes
                self._residents.move_to_end(key)
