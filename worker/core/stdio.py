"""Négociation du protocole JSON sur les flux standard du worker."""

import json
import re
import sys
from pathlib import Path
from typing import BinaryIO, TextIO
from uuid import uuid4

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


def serve(source: BinaryIO, output: BinaryIO, diagnostics: TextIO) -> int:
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
        if not isinstance(request_id, str) or not TOKEN.fullmatch(request_id):
            print("Identifiant du protocole invalide.", file=diagnostics)
            continue

        response = {"version": VERSION, "id": request_id}
        version = request.get("version")
        if type(version) is not int:
            code = "INVALID_REQUEST"
        elif version != VERSION:
            code = "VERSION_MISMATCH"
        elif request.keys() != {"version", "id", "method", "params"} or (
            request["method"] != "hello" or request["params"] != {}
        ):
            code = "INVALID_REQUEST"
        else:
            code = None

        if code is None:
            response["result"] = {"versions": [VERSION], "models": [], "devices": []}
        else:
            response["error"] = {"code": code, **codes[code], "correlation_id": str(uuid4())}

        output.write((json.dumps(response, ensure_ascii=False, separators=(",", ":")) + "\n").encode("utf-8"))
        output.flush()

    return 0


def run() -> int:
    return serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr)
