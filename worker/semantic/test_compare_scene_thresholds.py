import json

from semantic.compare_scene_thresholds import REFERENCE, compare, evaluate, fit_formulations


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


def test_formulation_selection_and_thresholds_use_calibration_only():
    calibration = {
        "overlapping": {
            "positive": {"expected": ["lake"], "cosines": {"lake": 0.06}},
            "negative": {"expected": [], "cosines": {"lake": 0.09}},
        },
        "separated": {
            "positive": {"expected": ["lake"], "cosines": {"lake": 0.08}},
            "negative": {"expected": [], "cosines": {"lake": 0.04}},
        },
    }
    selected, candidates = fit_formulations(calibration, ["lake"])
    assert selected == "separated/global"
    assert candidates["overlapping/global"]["metrics"]["omissions"] == 1
    thresholds = candidates[selected]["thresholds"]
    assert thresholds == {"lake": 0.05}

    holdout = {
        "unseen-positive": {"expected": ["lake"], "cosines": {"lake": 0.04}},
        "unseen-negative": {"expected": [], "cosines": {"lake": 0.05}},
    }
    metrics = evaluate(holdout, thresholds)["metrics"]
    assert metrics == {
        "true_positives": 0, "false_positives": 1, "omissions": 1,
        "abstentions": 1, "negative_views_with_labels": 1,
    }


def test_evaluate_limits_omissions_to_qualified_categories():
    views = {
        "other-scene": {"expected": ["forest"], "cosines": {"beach": 0.21}},
        "mixed-scene": {"expected": ["beach", "mountain"], "cosines": {"beach": 0.19}},
        "negative-control": {"expected": [], "cosines": {"beach": 0.19}},
    }
    assert evaluate(views, {"beach": 0.20})["metrics"] == {
        "true_positives": 0, "false_positives": 1, "omissions": 1,
        "abstentions": 2, "negative_views_with_labels": 0,
    }


def test_archived_vis06_selection_and_holdout_are_reproducible():
    report = json.loads(REFERENCE.read_text(encoding="utf-8"))["u07_4"]
    categories = [scene["id"] for scene in report["scenes"]]
    calibration = report["calibration"]
    selected, candidates = fit_formulations(calibration["views"], categories)
    assert selected == report["selected"]
    assert candidates == calibration["candidates"]

    validation = report["validation"]
    thresholds = candidates[selected]["thresholds"]
    assert evaluate(validation["views"], thresholds) == {
        "metrics": validation["metrics"], "categories": validation["categories"],
    }
    for view in validation["views"].values():
        assert view["suggested"] == [
            scene for scene, score in view["cosines"].items() if score >= thresholds[scene]
        ]
