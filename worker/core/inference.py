"""Contrats locaux des backends d'inférence autorisés."""

from dataclasses import dataclass
from enum import Enum
from typing import Protocol


@dataclass(frozen=True)
class BatchInput:
    item_id: str
    input_ref: str | None
    text: str | None


class ItemFailure(Enum):
    INVALID = "INVALID_REQUEST"
    MEMORY = "GPU_MEMORY"
    INTERNAL = "INTERNAL_ERROR"


BatchOutputs = dict[str, dict[str, object] | ItemFailure]


class Backend(Protocol):
    models: tuple[tuple[str, str], ...]
    devices: tuple[str, ...]


class InferenceBackend(Backend, Protocol):
    def infer(
        self, model: str, model_version: str, *, input_ref: str | None, text: str | None
    ) -> dict[str, object]:
        """Calcule une sortie JSON à partir d'un jeton de dérivé ou d'un texte."""
        ...


class BatchInferenceBackend(Backend, Protocol):
    def batch_limit(self, model: str, model_version: str) -> int:
        """Nombre maximal d'éléments admis par le backend pour ce modèle."""
        ...

    def infer_batch(self, model: str, model_version: str, items: tuple[BatchInput, ...]) -> BatchOutputs:
        """Retourne une sortie ou une erreur individuelle pour chaque identifiant."""
        ...
