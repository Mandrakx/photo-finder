"""SRC-001-F. Run the same LPAC corpus without ONNX graph optimizations."""

import json
import sys
from pathlib import Path

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from windows_onnx_corpus import run

    try:
        print(json.dumps(run(optimize=False)))
    except Exception as error:
        print(json.dumps({"ok": False, "error": str(error)}))
