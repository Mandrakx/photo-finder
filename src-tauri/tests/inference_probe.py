"""Backend synthétique pour qualifier le transport sous le profil LPAC de test."""

import sys

sys.path.insert(0, "worker")
from core.stdio import serve


class Backend:
    models = (("synthetic", "v1"),)
    devices = ("cpu",)

    def infer(self, model, model_version, *, input_ref, text):
        return {"vector": [1, len(input_ref or text)]}


raise SystemExit(serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr, backend=Backend()))
