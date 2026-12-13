import subprocess
import sys


def test_check_reports_ready() -> None:
    result = subprocess.run(
        [sys.executable, "-m", "core", "--check"], capture_output=True, text=True, check=True
    )
    assert "prêt" in result.stderr
