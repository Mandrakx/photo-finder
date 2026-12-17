"""SRC-002-D : sérialise/relit le vecteur d'image en payload_json (forme lue par CAT-007)."""

import json
import math

import numpy as np

DIMENSION = 768
NORM_TOLERANCE = 1e-3


def _check(vector, dimension):
    if len(vector) != dimension:
        raise ValueError(f"dimension {len(vector)} au lieu de {dimension}")
    if not all(math.isfinite(x) for x in vector):
        raise ValueError("vecteur non fini (NaN ou infini)")
    norm = math.sqrt(sum(x * x for x in vector))
    if abs(norm - 1.0) > NORM_TOLERANCE:
        raise ValueError(f"norme L2 {norm} hors de 1 ± {NORM_TOLERANCE}")


def _require(data, field):
    value = data.get(field) if isinstance(data, dict) else None
    if not isinstance(value, str) or not value:
        raise ValueError(f"champ obligatoire absent ou vide : {field}")
    return value


def vector_payload(encoded, dimension=DIMENSION):
    """Valide le résultat d'encodage avant transmission ou publication."""
    fields = {name: _require(encoded, name) for name in ("key", "model_id", "revision")}
    vector = [float(x) for x in np.asarray(encoded["vector"], dtype=np.float32)]
    _check(vector, dimension)
    return {"vector": vector, **fields}


def to_payload_json(encoded, dimension=DIMENSION):
    """Renvoie le payload_json (float32 -> float exact)."""
    return json.dumps(vector_payload(encoded, dimension), allow_nan=False)


def read_payload_json(payload_json, dimension=DIMENSION, expected_key=None):
    """Relit et valide ; renvoie {vector (float32), model_id, revision, key}."""
    try:
        data = json.loads(payload_json)
    except (TypeError, ValueError) as error:
        raise ValueError(f"payload_json illisible : {error}") from error
    fields = {name: _require(data, name) for name in ("key", "model_id", "revision")}
    raw = data.get("vector")
    if not isinstance(raw, list) or not all(
        isinstance(x, (int, float)) and not isinstance(x, bool) for x in raw
    ):
        raise ValueError("champ vector absent ou non numérique")
    _check(raw, dimension)
    if expected_key is not None and fields["key"] != expected_key:
        raise ValueError("clé d'invalidation périmée")
    return {"vector": np.asarray(raw, dtype=np.float32), **fields}
