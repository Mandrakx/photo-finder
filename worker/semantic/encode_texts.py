"""SRC-003 : encode une phrase en vecteur float32 L2-normalisé, avec clé d'invalidation."""

import hashlib

import numpy as np

SEQUENCE_LENGTH = 64
DIMENSION = 768


class TextLengthError(ValueError):
    """La phrase ne tient pas dans l'entrée du graphe."""


def load_tokenizer(path):
    """Même tokenisation que windows_onnx_corpus : tokenizer.json, rembourrage <pad> à 64."""
    from tokenizers import Tokenizer

    tokenizer = Tokenizer.from_file(str(path))
    # Le graphe est fixe et SRC-003 exige de signaler le dépassement.
    tokenizer.no_truncation()
    tokenizer.enable_padding(length=SEQUENCE_LENGTH, pad_id=tokenizer.token_to_id("<pad>"),
                             pad_token="<pad>")
    return tokenizer


def invalidation_key(phrase, model_id, revision):
    """Hash de la phrase (UTF-8 exact) + model_id + révision."""
    digest = hashlib.sha256()
    for part in (model_id, revision, phrase):
        digest.update(part.encode("utf-8") + b"\0")
    return digest.hexdigest()


def encode_text(phrase, session, tokenizer, model_id, revision):
    """Renvoie {vector, model_id, revision, key}; session = InferenceSession (ou factice)."""
    ids = np.asarray([tokenizer.encode(phrase).ids], dtype=np.int64)
    if ids.shape != (1, SEQUENCE_LENGTH):
        raise TextLengthError(
            f"{ids.shape[1]} jetons après remplissage, attendu {SEQUENCE_LENGTH} "
            "(jetons spéciaux compris)"
        )
    vector = np.asarray(session.run(["embedding"], {"input_ids": ids})[0][0], dtype=np.float32)
    norm = np.linalg.norm(vector)
    if not np.isfinite(norm) or norm == 0:
        raise ValueError("embedding invalide (norme nulle ou non finie)")
    return {
        "vector": vector / norm,
        "model_id": model_id,
        "revision": revision,
        "key": invalidation_key(phrase, model_id, revision),
    }


def is_stale(stored_key, phrase, model_id, revision):
    return stored_key != invalidation_key(phrase, model_id, revision)


def check_compatible(text, image):
    """Refuse un couple texte/image de dimension (768) ou de (model_id, revision) différents."""
    for name, record in (("texte", text), ("image", image)):
        if np.asarray(record["vector"]).shape != (DIMENSION,):
            raise ValueError(f"vecteur {name} de forme {np.asarray(record['vector']).shape}, "
                             f"attendu ({DIMENSION},)")
    if (text["model_id"], text["revision"]) != (image["model_id"], image["revision"]):
        raise ValueError("vecteurs texte et image de (model_id, revision) différents")
