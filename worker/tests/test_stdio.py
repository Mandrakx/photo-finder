import json
import subprocess
import sys
from io import BytesIO, StringIO
from uuid import UUID

import pytest

from core.stdio import MAX_LINE_BYTES, serve


class SyntheticBackend:
    models = (("synth", "v1"),)
    devices = ("cpu",)

    def __init__(self) -> None:
        self.calls = []

    def infer(self, model, model_version, *, input_ref, text):
        self.calls.append((model, model_version, input_ref, text))
        if input_ref == "fail":
            raise RuntimeError(r"C:\dossier-prive\original.jpg")
        if input_ref == "nonfinite":
            return {"vector": [float("inf")]}
        if input_ref == "large":
            return {"data": "a" * (MAX_LINE_BYTES // 2)}
        return {"vector": [0.0, float(len(text if text is not None else input_ref))]}


def request(method, params, *, version=1, request_id="r1"):
    return {"version": version, "id": request_id, "method": method, "params": params}


def infer(items, **kwargs):
    return request("infer", {"model": "synth", "model_version": "v1", "items": items}, **kwargs)


def exchange(*requests, backend=None):
    wire = b"".join(json.dumps(value).encode("utf-8") + b"\n" for value in requests)
    stdout, stderr = BytesIO(), StringIO()
    assert serve(BytesIO(wire), stdout, stderr, backend=backend) == 0
    frames = stdout.getvalue().splitlines(keepends=True)
    assert len(frames) == len(requests)
    assert all(len(frame) <= MAX_LINE_BYTES for frame in frames)
    assert stderr.getvalue() == ""
    return [json.loads(frame) for frame in frames]


def test_negotiates_and_isolates_bad_items_before_and_during_inference() -> None:
    backend = SyntheticBackend()
    hello, result = exchange(
        request("hello", {}, request_id="greeting"),
        infer(
            [
                {"item_id": "text", "text": "texte synthétique"},
                {"item_id": "path", "input_ref": r"C:\dossier-prive\original.jpg"},
                {"item_id": "fault", "input_ref": "fail"},
                {"item_id": "nan", "input_ref": "nonfinite"},
                {"item_id": "bad-unicode", "text": "\ud800"},
                {"item_id": "ref", "input_ref": "tmp9"},
            ],
            request_id="batch",
        ),
        backend=backend,
    )
    assert hello == {
        "version": 1,
        "id": "greeting",
        "result": {"versions": [1], "models": [{"model": "synth", "model_version": "v1"}], "devices": ["cpu"]},
    }
    assert result["id"] == "batch"
    assert result["result"]["model_version"] == "v1"
    items = result["result"]["items"]
    assert [item["item_id"] for item in items] == ["text", "path", "fault", "nan", "bad-unicode", "ref"]
    assert items[0]["output"] == {"vector": [0.0, 17.0]}
    assert items[-1]["output"] == {"vector": [0.0, 4.0]}
    errors = [item["error"] for item in items[1:-1]]
    assert [error["code"] for error in errors] == [
        "INVALID_REQUEST", "INTERNAL_ERROR", "INTERNAL_ERROR", "INVALID_REQUEST",
    ]
    assert len({UUID(error["correlation_id"]) for error in errors}) == len(errors)
    assert "dossier-prive" not in json.dumps(result)
    assert backend.calls == [
        ("synth", "v1", None, "texte synthétique"),
        ("synth", "v1", "fail", None),
        ("synth", "v1", "nonfinite", None),
        ("synth", "v1", "tmp9", None),
    ]


def test_rejects_an_ambiguous_batch_or_wrong_version_before_dispatch() -> None:
    backend = SyntheticBackend()
    item = {"item_id": "same", "input_ref": "tmp9"}
    wrong_version, duplicate, no_id, invalid_model, unavailable = exchange(
        infer([item], version=2),
        infer([item, item]),
        infer([{"input_ref": "tmp9"}]),
        request("infer", {"model": r"C:\synth", "model_version": "v1", "items": [item]}),
        request("infer", {"model": "other", "model_version": "v1", "items": [item]}),
        backend=backend,
    )
    assert wrong_version["error"]["code"] == "VERSION_MISMATCH"
    assert all(reply["error"]["code"] == "INVALID_REQUEST" for reply in [duplicate, no_id, invalid_model, unavailable])
    assert not backend.calls


def test_keeps_response_under_limit_and_accepts_the_next_request() -> None:
    backend = SyntheticBackend()
    reply, hello = exchange(
        infer([{"item_id": "one", "input_ref": "large"}, {"item_id": "two", "input_ref": "large"}]),
        request("hello", {}, request_id="after"),
        backend=backend,
    )
    assert reply["error"]["code"] == "INTERNAL_ERROR"
    assert hello["id"] == "after"
    assert hello["result"]["versions"] == [1]


@pytest.mark.parametrize(
    "frame", [b"a" * MAX_LINE_BYTES + b"\n", b'{"version":1}'], ids=["oversized", "incomplete"]
)
def test_closes_session_on_invalid_frame_size_or_missing_newline(frame) -> None:
    stdout, stderr = BytesIO(), StringIO()
    assert serve(BytesIO(frame), stdout, stderr) == 2
    assert stdout.getvalue() == b""
    assert "hors limites ou incomplète" in stderr.getvalue()


def test_next_valid_frame_survives_invalid_utf8_and_duplicate_keys() -> None:
    hello = json.dumps(request("hello", {})).encode("utf-8") + b"\n"
    frames = b'\xff\n{"id":"a","id":"b"}\n' + hello
    stdout, stderr = BytesIO(), StringIO()
    assert serve(BytesIO(frames), stdout, stderr) == 0
    assert json.loads(stdout.getvalue())["id"] == "r1"
    assert stderr.getvalue().count("Trame du protocole invalide.") == 2


def test_worker_closes_cleanly_without_an_installed_backend() -> None:
    commands = [
        request("hello", {}),
        infer([{"item_id": "ref", "input_ref": "tmp9"}], request_id="unavailable"),
    ]
    result = subprocess.run(
        [sys.executable, "-B", "-m", "core", "--stdio"],
        input="".join(json.dumps(command) + "\n" for command in commands).encode("utf-8"),
        capture_output=True,
        check=True,
        timeout=10,
    )
    hello, unavailable = [json.loads(line) for line in result.stdout.splitlines()]
    assert hello["result"] == {"versions": [1], "models": [], "devices": []}
    assert unavailable["id"] == "unavailable"
    assert unavailable["error"]["code"] == "INVALID_REQUEST"
    assert result.stderr == b""
