import sys

from core.__main__ import main


def test_check_reports_ready(monkeypatch, capsys) -> None:
    monkeypatch.setattr(sys, "argv", ["core", "--check"])

    assert main() == 0
    assert "prêt" in capsys.readouterr().err
