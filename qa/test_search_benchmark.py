import io
import json
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch

from qa import import_benchmark


class SearchBenchmarkTest(unittest.TestCase):
    def invoke(self, options, expected="fixture.jpg"):
        commands = []

        def output(command):
            commands.append(command)
            if "--search" in command:
                return json.dumps({"result_names": [expected], "result_count": 1})
            return json.dumps({"catalogued_photos": 1, "seconds": 1})

        stream = io.StringIO()
        with (
            patch("sys.argv", ["bench", "exe", "source", "workspace", "1", *options]),
            patch.object(import_benchmark, "snapshot", return_value={}),
            patch("subprocess.check_output", side_effect=output),
            redirect_stdout(stream),
        ):
            import_benchmark.main()
        return commands, json.loads(stream.getvalue())["runs"]

    def test_existing_import_only_protocol(self):
        commands, runs = self.invoke([])
        self.assertEqual(len(commands), 3)
        self.assertTrue(all(len(command) == 3 for command in commands))
        self.assertTrue(all("search" not in run for run in runs))

    def test_each_search_reopens_its_imported_profile(self):
        commands, runs = self.invoke(["--search", "ete", "--expect-name", "fixture.jpg"])
        self.assertEqual(len(commands), 6)
        self.assertEqual(len({command[-1] for command in commands[::2]}), 3)
        for build, search in zip(commands[::2], commands[1::2]):
            self.assertEqual(search, [*build, "--search", "ete"])
        self.assertTrue(all(run["search"]["result_count"] == 1 for run in runs))

    def test_correct_count_with_wrong_name_fails(self):
        with self.assertRaisesRegex(ValueError, "unexpected gallery"):
            self.invoke(["--search", "ete", "--expect-name", "other.jpg"])
