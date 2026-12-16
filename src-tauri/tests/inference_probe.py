"""Backend synthétique pour qualifier le transport sous le profil LPAC de test."""

import sys

sys.path.insert(0, "worker")
from core.inference import ItemFailure
from core.stdio import serve


class Backend:
    models = (("synthetic", "v1"),)
    devices = ("cpu",)

    def __init__(self):
        self.calls = 0

    def batch_limit(self, model, version):
        return 2

    def infer_batch(self, model, version, items):
        self.calls += 1
        outputs = {}
        for item in reversed(items):
            value = item.input_ref or item.text
            if value == "sequence":
                outputs[item.item_id] = {"vector": [1, self.calls]}
            elif item.input_ref == "unreadable":
                outputs[item.item_id] = ItemFailure.INVALID
            elif item.input_ref == "badvector":
                outputs[item.item_id] = {"vector": []}
            else:
                outputs[item.item_id] = {"vector": [len(items), len(value)]}
        return outputs


raise SystemExit(serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr, backend=Backend()))
