from dataclasses import replace

from captions.evaluate import CaptionAttempt, QWEN, Target, attempt


def test_reuses_success_and_retries_only_the_selected_failure():
    first = Target("first", 1, "hash-1")
    second = Target("second", 1, "hash-2")
    calls = []

    def fail():
        calls.append("failed")
        raise ValueError("chemin-confidentiel")

    def succeed():
        calls.append("generated")
        return "Un chat regarde devant lui."

    valid = attempt(first, succeed)
    failed = attempt(second, fail)
    assert failed == CaptionAttempt(second, "failed", None, "CAPTION_GENERATION_FAILED")
    assert attempt(second, succeed, failed) is failed
    assert attempt(first, fail, valid, retry_failed=True) is valid
    resumed = attempt(second, succeed, failed, retry_failed=True)
    assert resumed.target == second and resumed.status == "generated"
    assert calls == ["generated", "failed", "generated"]


def test_empty_caption_is_absent_and_a_new_revision_is_evaluated():
    original = Target("photo", 1, "hash")
    old = attempt(original, lambda: "Une tasse est posée sur une table.")
    for target in [
        replace(original, file_revision=2),
        replace(original, content_sha256="changed"),
        replace(original, model=QWEN),
        replace(original, model_revision="new-model"),
        replace(original, recipe="new-prompt"),
    ]:
        result = attempt(target, lambda: " ", old)
        assert result == CaptionAttempt(target, "failed", None, "CAPTION_EMPTY")
