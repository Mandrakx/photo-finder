import json

from semantic.compare_scene_thresholds import REFERENCE, compare


def test_archived_global_results_and_per_category_comparison():
    reference = json.loads(REFERENCE.read_text(encoding="utf-8"))
    comparison = compare(reference)
    for split in ("calibration", "validation"):
        assert comparison["calibrated_global"][split]["metrics"] == reference[split]["metrics"]
        assert (
            comparison["previous_global"][split]["metrics"]
            == reference[split]["previous_threshold_metrics"]
        )
    candidate = comparison["per_category"]
    assert candidate["validation"]["metrics"] == {
        "true_positives": 14,
        "false_positives": 5,
        "omissions": 5,
        "abstentions": 5,
        "negative_views_with_labels": 3,
    }


def test_validation_annotations_do_not_set_thresholds():
    reference = json.loads(REFERENCE.read_text(encoding="utf-8"))
    before = compare(reference)["per_category"]
    for view in reference["validation"]["views"].values():
        view["expected"] = []

    after = compare(reference)["per_category"]
    assert after["thresholds"] == before["thresholds"]
    assert after["validation"]["metrics"]["true_positives"] == 0
