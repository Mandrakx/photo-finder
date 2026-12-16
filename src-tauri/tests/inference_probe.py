"""Backend synthétique pour qualifier le transport sous le profil LPAC de test."""

import sys

sys.path.insert(0, "worker")
from core.inference import ItemFailure
from core.stdio import serve


class Backend:
    models = (("synthetic", "v1"),)
    devices = ("cpu",)

    def batch_limit(self, model, version):
        return 2

    def infer_batch(self, model, version, items):
        return {
            item.item_id: ItemFailure.INVALID if item.input_ref == "unreadable"
            else {"vector": [] if item.input_ref == "badvector" else [len(items), len(item.input_ref or item.text)]}
            for item in reversed(items)
        }


raise SystemExit(serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr, backend=Backend()))
