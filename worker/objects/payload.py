"""OBJ-003-C : zones de regions() -> payload_json (kind « objects ») validé, prêt pour CAT-007.

Format : tableau JSON compact, clés dans l'ordre de ZONES (crates/catalog/tests/object_regions.rs).
Le worker ne publie rien lui-même.
"""

import json
import math

KEYS = ("x", "y", "width", "height", "score", "class_id", "label_fr", "model_id", "model_version",
        "content_id")
_UNIT = ("x", "y", "width", "height", "score")
_TEXT = ("label_fr", "model_id", "model_version", "content_id")
_EPS = 1e-9  # tolérance sur x + width <= 1 (arrondis flottants)


def _check(i, z):
    miss = [k for k in KEYS if k not in z]
    if miss:
        raise ValueError(f"Zone {i} : champs manquants {miss}.")
    for k in _UNIT:
        v = z[k]
        if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v) \
                or not 0 <= v <= 1:
            raise ValueError(f"Zone {i} : {k}={v!r} hors de [0, 1].")
    if z["width"] <= 0 or z["height"] <= 0:
        raise ValueError(f"Zone {i} : surface nulle.")
    if z["x"] + z["width"] > 1 + _EPS or z["y"] + z["height"] > 1 + _EPS:
        raise ValueError(f"Zone {i} : zone hors de l'image.")
    if isinstance(z["class_id"], bool) or not isinstance(z["class_id"], int):
        raise ValueError(f"Zone {i} : class_id doit être un entier.")
    for k in _TEXT:
        if not isinstance(z[k], str) or not z[k].strip():
            raise ValueError(f"Zone {i} : {k} absent ou vide.")


def to_payload_json(zones):
    """Valide les zones puis les sérialise ; « [] » si aucune zone."""
    zones = list(zones)
    for i, z in enumerate(zones):
        _check(i, z)
    return json.dumps([{k: z[k] for k in KEYS} for z in zones], separators=(",", ":"),
                      ensure_ascii=False)


def from_payload_json(text):
    """Relit un payload_json et le revalide ; renvoie la liste de zones."""
    zones = json.loads(text)
    if not isinstance(zones, list):
        raise ValueError("payload_json doit être un tableau.")
    for i, z in enumerate(zones):
        if not isinstance(z, dict):
            raise ValueError(f"Zone {i} : objet attendu.")
        _check(i, z)
    return zones
