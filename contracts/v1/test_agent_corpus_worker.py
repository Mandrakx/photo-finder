import json
import subprocess
import sys
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
FIXTURE = Path(__file__).with_name("examples") / "agent-corpus.json"


class AgentCorpusWorkerTest(unittest.TestCase):
    def test_worker_starts_without_models_or_gpu(self):
        exchange = json.loads(FIXTURE.read_text(encoding="utf-8"))["worker"]
        wire = (json.dumps(exchange["request"], ensure_ascii=False) + "\n").encode("utf-8")
        result = subprocess.run(
            [sys.executable, "-B", "-m", "core", "--stdio"],
            cwd=ROOT / "worker",
            input=wire,
            capture_output=True,
            check=True,
            timeout=10,
        )
        self.assertEqual(result.stderr, b"")
        self.assertEqual(json.loads(result.stdout), exchange["response"])
        self.assertEqual(exchange["response"]["result"]["devices"], [])
        self.assertEqual(exchange["response"]["result"]["models"], [])
