"""Exécution bornée des lots, avec admission de la mémoire pour un modèle CUDA."""

import sys
from collections.abc import Callable, Mapping
from dataclasses import dataclass
from typing import Generic, TypeVar

from .inference import BatchInferenceBackend, BatchInput, BatchOutputs, InferenceBackend, ItemFailure
from .vram import ModelKey, VramBudgetExceeded, VramPool


MAX_BATCH_ITEMS = 32
Resident = TypeVar("Resident")


@dataclass(frozen=True)
class BatchModel(Generic[Resident]):
    model_bytes: int
    workspace_bytes_per_item: int
    max_items: int
    load: Callable[[], Resident]
    forward: Callable[[Resident, tuple[BatchInput, ...]], BatchOutputs]

    def __post_init__(self) -> None:
        if any(type(n) is not int or n <= 0 for n in (self.model_bytes, self.workspace_bytes_per_item, self.max_items)):
            raise ValueError("Configuration mémoire du modèle invalide.")


class GpuBatchBackend(Generic[Resident]):
    """Partage le pool d'un périphérique entre les modèles et les inférences par lots."""

    def __init__(self, device: str, pool: VramPool[Resident], models: Mapping[ModelKey, BatchModel[Resident]]):
        self._pool = pool
        self._models = dict(models)
        self.models = tuple(self._models)
        self.devices = (device,)

    def batch_limit(self, model: str, model_version: str) -> int:
        return min(MAX_BATCH_ITEMS, self._models[model, model_version].max_items)

    def infer_batch(self, model: str, model_version: str, items: tuple[BatchInput, ...]) -> BatchOutputs:
        if not 1 <= len(items) <= self.batch_limit(model, model_version):
            raise ValueError("Taille de lot invalide.")
        key = (model, model_version)
        config = self._models[key]
        # Torch est facultatif. Le backend qui exécute un modèle Torch l’a déjà chargé.
        cuda = getattr(sys.modules.get("torch"), "cuda", None)
        oom = getattr(cuda, "OutOfMemoryError", VramBudgetExceeded)
        try:
            with self._pool.use(
                key, model_bytes=config.model_bytes, workspace_bytes=config.workspace_bytes_per_item * len(items),
                load=config.load,
            ) as resident:
                outputs = config.forward(resident, items)
        except (VramBudgetExceeded, oom):
            outputs = dict.fromkeys((item.item_id for item in items), ItemFailure.MEMORY)

        # Le bail du pool et la traceback du forward sont libérés avant empty_cache.
        if ItemFailure.MEMORY in outputs.values() and cuda is not None:
            try:
                cuda.empty_cache()
            except Exception:
                # Ne pas réessayer automatiquement si la libération a échoué.
                return {
                    item_id: ItemFailure.INTERNAL if value is ItemFailure.MEMORY else value
                    for item_id, value in outputs.items()
                }
        return outputs


def batch_size(backend: BatchInferenceBackend | InferenceBackend, model: str, version: str) -> int:
    if not hasattr(backend, "infer_batch"):
        return 1
    limit = backend.batch_limit(model, version)
    if type(limit) is not int or limit <= 0:
        raise ValueError("Limite de lot invalide.")
    return min(MAX_BATCH_ITEMS, limit)


def execute(backend: BatchInferenceBackend | InferenceBackend, model: str, version: str, items: tuple[BatchInput, ...]) -> BatchOutputs:
    if not items:
        return {}
    try:
        if hasattr(backend, "infer_batch"):
            outputs = backend.infer_batch(model, version, items)
            if not isinstance(outputs, dict) or outputs.keys() != {item.item_id for item in items}:
                raise ValueError("Association des sorties incertaine.")
            return outputs
        # Le backend historique reçoit des lots d'un seul élément.
        (item,) = items
        return {item.item_id: backend.infer(model, version, input_ref=item.input_ref, text=item.text)}
    except VramBudgetExceeded:
        failure = ItemFailure.MEMORY
    except Exception:
        failure = ItemFailure.INTERNAL
    return dict.fromkeys((item.item_id for item in items), failure)
