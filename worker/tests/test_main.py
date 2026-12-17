import sys

import pytest

from core.__main__ import main


def test_check_reports_ready(monkeypatch, capsys) -> None:
    monkeypatch.setattr(sys, "argv", ["core", "--check"])

    assert main() == 0
    assert "prêt" in capsys.readouterr().err


def test_detector_requires_stdio(monkeypatch, capsys) -> None:
    monkeypatch.setattr(sys, "argv", ["core", "--check", "--qualify-rt-detr",
                                     "227fc500-89ce-49bb-bbb3-da45f5e60176"])
    with pytest.raises(SystemExit) as error:
        main()
    assert error.value.code == 2
    assert "--qualify-rt-detr exige --stdio" in capsys.readouterr().err


def test_detector_rejects_path_as_startup_token(monkeypatch) -> None:
    monkeypatch.setattr(sys, "argv", ["core", "--stdio", "--qualify-rt-detr", "../source/bus.jpg"])
    with pytest.raises(SystemExit) as error:
        main()
    assert error.value.code == 2


@pytest.mark.parametrize("tokens", [
    ["227fc500-89ce-49bb-bbb3-da45f5e60176"] * 2,
    [f"00000000-0000-0000-0000-{i:012d}" for i in range(3)],
])
def test_detector_limits_distinct_prepared_inputs(monkeypatch, capsys, tokens) -> None:
    monkeypatch.setattr(sys, "argv", ["core", "--stdio", "--qualify-rt-detr", *tokens])
    with pytest.raises(SystemExit) as error:
        main()
    assert error.value.code == 2
    assert "deux jetons distincts" in capsys.readouterr().err
