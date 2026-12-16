"""Interface interne vers les backends d'inférence autorisés."""

from typing import Protocol


class InferenceBackend(Protocol):
    models: tuple[tuple[str, str], ...]
    devices: tuple[str, ...]

    def infer(
        self, model: str, model_version: str, *, input_ref: str | None, text: str | None
    ) -> dict[str, object]:
        """Calcule une sortie JSON à partir d'un jeton de dérivé ou d'un texte."""
        ...
