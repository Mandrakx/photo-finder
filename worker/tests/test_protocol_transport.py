import io
import json
from uuid import UUID

from core import stdio


def test_correlated_protocol_replies_on_binary_streams() -> None:
    requests = [
        {"version": 2, "id": "r7", "method": "hello", "params": {}},
        {"version": 1, "id": "r8", "method": "hello", "params": {}},
        {"version": 1, "id": "r9", "method": "hello", "params": {"unexpected": True}},
    ]
    source = io.BytesIO(b"".join(json.dumps(request).encode("utf-8") + b"\n" for request in requests))
    output = io.BytesIO()
    diagnostics = io.StringIO()

    assert stdio.serve(source, output, diagnostics) == 0
    assert diagnostics.getvalue() == ""
    replies = [json.loads(line) for line in output.getvalue().splitlines()]
    assert len(replies) == len(requests)
    for reply, request in zip(replies, requests, strict=True):
        assert reply["version"] == 1
        assert reply["id"] == request["id"]

    registry = json.loads(stdio.ERROR_REGISTRY.read_text(encoding="utf-8"))
    for reply, code in [(replies[0], "VERSION_MISMATCH"), (replies[2], "INVALID_REQUEST")]:
        assert set(reply) == {"version", "id", "error"}
        error = reply["error"].copy()
        UUID(error.pop("correlation_id"))
        assert error == {"code": code, **registry[code]}
        assert error["retryable"] is False

    assert replies[1] == {
        "version": 1,
        "id": "r8",
        "result": {"versions": [1], "models": [], "devices": []},
    }
