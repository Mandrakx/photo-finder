"""Lecture en mémoire d'un aperçu JPEG transmis par le moteur."""

from io import BytesIO


MAX_PREVIEW_BYTES = 8 * 1024 * 1024


def read_preview(source):
    from PIL import Image

    with Image.open(source, formats=["JPEG"]) as preview:
        if max(preview.size) > 1600:
            raise ValueError("Aperçu hors limites.")
        return preview.convert("RGB")


def receive_preview(source, size):
    if not 0 < size <= MAX_PREVIEW_BYTES:
        raise ValueError("Longueur d'aperçu hors limites.")
    payload = source.read(size)
    if len(payload) != size:
        raise ValueError("Aperçu incomplet.")
    return BytesIO(payload)
