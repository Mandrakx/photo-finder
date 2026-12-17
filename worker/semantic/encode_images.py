"""SRC-002 : encode une image (aperçu) en vecteur float32 L2-normalisé, avec clé d'invalidation."""

import hashlib

import numpy as np
from PIL import Image


def preview_tensor(image):
    """Même prétraitement que windows_onnx_corpus.image_vector (SigLIP 2 224, BILINEAR, [-1, 1])."""
    rgb = image.convert("RGB").resize((224, 224), Image.Resampling.BILINEAR)
    pixels = (np.asarray(rgb, dtype=np.float32) / 255.0 - 0.5) / 0.5
    return np.ascontiguousarray(pixels.transpose(2, 0, 1)[None])


def invalidation_key(image, model_id, revision):
    """Hash du contenu de l'aperçu (pixels RGB + taille) + model_id + révision."""
    rgb = image.convert("RGB")
    digest = hashlib.sha256()
    for part in (model_id, revision, f"{rgb.width}x{rgb.height}"):
        digest.update(part.encode("utf-8") + b"\0")
    digest.update(rgb.tobytes())
    return digest.hexdigest()


def encode_image(image, session, model_id, revision):
    """Renvoie {vector, model_id, revision, key}; session = onnxruntime.InferenceSession (ou factice)."""
    raw = session.run(["embedding"], {"pixel_values": preview_tensor(image)})[0][0]
    vector = np.asarray(raw, dtype=np.float32)
    norm = np.linalg.norm(vector)
    if not np.isfinite(norm) or norm == 0:
        raise ValueError("embedding invalide (norme nulle ou non finie)")
    return {
        "vector": vector / norm,
        "model_id": model_id,
        "revision": revision,
        "key": invalidation_key(image, model_id, revision),
    }


def is_stale(stored_key, image, model_id, revision):
    return stored_key != invalidation_key(image, model_id, revision)
