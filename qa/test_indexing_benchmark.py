import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from qa.indexing_benchmark import PHASES, IndexingResult, benchmark


class IndexingBenchmarkTest(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        self.source = root / "synthetic-source"
        self.workspace = root / "local-workspace"
        self.source.mkdir()
        self.workspace.mkdir()
        self.run_dirs = []

    def index_sample(self, source, run_dir):
        self.assertEqual(source, self.source.resolve())
        self.assertEqual(run_dir.parent, self.workspace.resolve())
        self.assertEqual(list(run_dir.iterdir()), [])
        self.run_dirs.append(run_dir)
        return IndexingResult(1_000, 0, dict.fromkeys(PHASES, 0.1))

    def measure(self, seconds, medium="ssd"):
        times = [value for duration in seconds for value in (0, duration)]
        with patch("qa.indexing_benchmark.perf_counter", side_effect=times):
            return benchmark(
                self.index_sample,
                source=self.source,
                workspace=self.workspace,
                medium=medium,
                sample_size=1_000,
            )

    def test_slowest_run_controls_the_verdict(self):
        for seconds, verdict in (
            ((690, 710, 720), "target_met"),
            ((700, 730, 800), "increase_sample"),
            ((721, 750, 800), "target_missed"),
        ):
            with self.subTest(verdict=verdict):
                report = self.measure(seconds)
                self.assertEqual(report["verdict"], verdict)
                self.assertEqual(report["slowest_projected_seconds"], max(seconds) * 60)
        self.assertEqual(len(set(self.run_dirs)), 9)

    def test_hdd_reports_the_slowest_of_three_fresh_runs(self):
        report = self.measure((650, 750, 700), medium="hdd")

        self.assertEqual(report["medium"], "hdd")
        self.assertEqual([run["seconds"] for run in report["runs"]], [650, 750, 700])
        self.assertEqual(report["slowest_projected_seconds"], 750 * 60)
        self.assertEqual(len(set(self.run_dirs)), 3)

    def test_rejects_an_incomplete_catalogue(self):
        with self.assertRaisesRegex(ValueError, "complete sample"):
            benchmark(
                lambda *_: IndexingResult(999, 1, dict.fromkeys(PHASES, 0.1)),
                source=self.source,
                workspace=self.workspace,
                medium="nas",
                sample_size=1_000,
            )

    def test_rejects_writes_under_source_before_starting(self):
        nested = self.source / "nested"
        nested.mkdir()
        with self.assertRaisesRegex(ValueError, "must be separate"):
            benchmark(
                self.index_sample,
                source=self.source,
                workspace=nested,
                medium="ssd",
                sample_size=1_000,
            )
        self.assertEqual(list(nested.iterdir()), [])
