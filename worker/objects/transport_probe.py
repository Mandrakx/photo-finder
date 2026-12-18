"""Adaptateur de recette RT-DETR pour le transport standard, dans la copie LPAC."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
sys.path[:0] = [str(ROOT), str(ROOT / "worker")]

from core.inference import ItemFailure  # noqa: E402 - après l'ajout de la copie LPAC à sys.path
from core.stdio import serve  # noqa: E402 - après l'ajout de la copie LPAC à sys.path
from evaluation_independent import independent_cases  # noqa: E402 - après l'ajout de la copie LPAC à sys.path
from evaluation_native import REVISION, open_detector  # noqa: E402 - après l'ajout de la copie LPAC à sys.path


class CorpusBackend:
    models = (("rt-detr-r50vd", REVISION),)

    def __init__(self, infer, images, provider):
        self.infer_image = infer
        self.images = {Path(name).stem: image for name, image in images.items()}
        self.devices = (provider,)

    def batch_limit(self, model, model_version):
        return 1  # Le graphe évalué reçoit un tenseur image par appel.

    def infer_batch(self, model, model_version, items):
        (item,) = items
        image = self.images.get(item.input_ref)
        if image is None:
            return {item.item_id: ItemFailure.INVALID}
        return {item.item_id: {"detections": self.infer_image(image)}}


def main():
    with open_detector(ROOT) as (infer, metadata):
        from PIL import Image
        import reference

        images, _ = independent_cases(ROOT, Image, reference)
        backend = CorpusBackend(infer, images, metadata["providers"][0])
        return serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr, backend=backend)


if __name__ == "__main__":
    raise SystemExit(main())
