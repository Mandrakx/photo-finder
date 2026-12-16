"""Négociation du protocole JSON sur les flux standard du worker."""

import json
import re
import sys
from pathlib import Path
from typing import BinaryIO, TextIO
from uuid import uuid4

from .batches import batch_size, execute
from .inference import BatchInferenceBackend, BatchInput, InferenceBackend, ItemFailure

VERSION = 1
MAX_LINE_BYTES = 64 * 1024
TOKEN = re.compile(r"[A-Za-z0-9_-]{1,64}")
ERROR_REGISTRY = Path(__file__).resolve().parents[2] / "contracts" / "v1" / "error-codes.json"


def unique_fields(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("Clé JSON dupliquée")
        result[key] = value
    return result


def reject_nonfinite(_: str) -> None:
    raise ValueError("Nombre JSON non fini")


def public_error(codes: dict, code: str) -> dict:
    return {"code": code, **codes[code], "correlation_id": str(uuid4())}


def encode(value: object) -> bytes:
    return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(",", ":")).encode("utf-8")


def is_token(value: object) -> bool:
    return isinstance(value, str) and TOKEN.fullmatch(value) is not None


def validated_input(item: dict) -> BatchInput | None:
    input_ref, text = item.get("input_ref"), item.get("text")
    if set(item) == {"item_id", "input_ref"} and is_token(input_ref):
        return BatchInput(item["item_id"], input_ref, None)
    if set(item) == {"item_id", "text"} and isinstance(text, str):
        try:
            text.encode("utf-8")
        except UnicodeError:
            return None
        return BatchInput(item["item_id"], None, text)
    return None


def item_result(item_id: str, output: object, codes: dict) -> dict:
    if isinstance(output, ItemFailure):
        return {"item_id": item_id, "error": public_error(codes, output.value)}
    try:
        if not isinstance(output, dict):
            raise TypeError("La sortie doit être un objet JSON")
        encoded = encode(output)
        if len(encoded) >= MAX_LINE_BYTES:
            raise ValueError("La sortie dépasse la taille maximale d’une trame")
        output = json.loads(encoded, object_pairs_hook=unique_fields)
    except Exception:
        # Le backend peut renvoyer un objet dont la sérialisation échoue.
        return {"item_id": item_id, "error": public_error(codes, "INTERNAL_ERROR")}
    return {"item_id": item_id, "output": output}


def infer_items(items: list, backend, model: str, version: str, limit: int, codes: dict):
    for start in range(0, len(items), limit):
        chunk = items[start:start + limit]
        valid = tuple(entry for item in chunk if (entry := validated_input(item)) is not None)
        outputs = execute(backend, model, version, valid)
        for item in chunk:
            item_id = item["item_id"]
            yield item_result(item_id, outputs.get(item_id, ItemFailure.INVALID), codes)


def dispatch(request: dict, backend: InferenceBackend | BatchInferenceBackend | None, codes: dict) -> dict:
    version = request.get("version")
    if type(version) is not int:
        return {"error": public_error(codes, "INVALID_REQUEST")}
    if version != VERSION:
        return {"error": public_error(codes, "VERSION_MISMATCH")}
    if request.keys() != {"version", "id", "method", "params"}:
        return {"error": public_error(codes, "INVALID_REQUEST")}

    params = request["params"]
    if request["method"] == "hello" and params == {}:
        models, devices = [], []
        if backend is not None:
            models = [{"model": model, "model_version": version} for model, version in backend.models]
            devices = list(backend.devices)
        return {"result": {"versions": [VERSION], "models": models, "devices": devices}}

    if request["method"] != "infer" or not isinstance(params, dict) or set(params) != {
        "model", "model_version", "items"
    }:
        return {"error": public_error(codes, "INVALID_REQUEST")}

    model, model_version, items = params["model"], params["model_version"], params["items"]
    if (
        not is_token(model) or not is_token(model_version)
        or backend is None or (model, model_version) not in backend.models
        or not isinstance(items, list) or not items
    ):
        return {"error": public_error(codes, "INVALID_REQUEST")}

    if any(not isinstance(item, dict) or not is_token(item.get("item_id")) for item in items):
        return {"error": public_error(codes, "INVALID_REQUEST")}
    if len({item["item_id"] for item in items}) != len(items):
        return {"error": public_error(codes, "INVALID_REQUEST")}

    results = []
    response = {"result": {"model_version": model_version, "items": results}}
    size = len(encode({"version": VERSION, "id": request["id"], **response})) + 1
    try:
        limit = batch_size(backend, model, model_version)
    except Exception:
        return {"error": public_error(codes, "INTERNAL_ERROR")}
    for result in infer_items(items, backend, model, model_version, limit, codes):
        if results:
            size += 1  # Virgule entre deux éléments.
        size += len(encode(result))
        if size > MAX_LINE_BYTES:
            return {"error": public_error(codes, "INTERNAL_ERROR")}
        results.append(result)
    return response


def serve(source: BinaryIO, output: BinaryIO, diagnostics: TextIO, *, backend: InferenceBackend | BatchInferenceBackend | None = None) -> int:
    try:
        codes = json.loads(ERROR_REGISTRY.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        print("Registre des erreurs indisponible.", file=diagnostics)
        return 2

    while line := source.readline(MAX_LINE_BYTES + 1):
        if len(line) > MAX_LINE_BYTES or not line.endswith(b"\n"):
            print("Trame du protocole hors limites ou incomplète.", file=diagnostics)
            return 2
        try:
            request = json.loads(
                line.decode("utf-8"), object_pairs_hook=unique_fields, parse_constant=reject_nonfinite
            )
        except (ValueError, RecursionError):
            print("Trame du protocole invalide.", file=diagnostics)
            continue

        request_id = request.get("id") if isinstance(request, dict) else None
        if not is_token(request_id):
            print("Identifiant du protocole invalide.", file=diagnostics)
            continue

        envelope = {"version": VERSION, "id": request_id}
        response = encode({**envelope, **dispatch(request, backend, codes)})
        if len(response) >= MAX_LINE_BYTES:
            response = encode({**envelope, "error": public_error(codes, "INTERNAL_ERROR")})
        output.write(response + b"\n")
        output.flush()

    return 0


def run() -> int:
    return serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr)
