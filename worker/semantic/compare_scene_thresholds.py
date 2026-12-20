"""Compare des seuils de scène à partir des cosinus archivés par OBJ-005-B."""

import json
from pathlib import Path


REFERENCE = Path(__file__).with_name("scene_photo_results.json")


def choose_thresholds(calibration, categories):
    """Minimise les faux positifs, puis les omissions, par catégorie."""
    thresholds = {}
    for category in categories:
        positives = []
        negatives = []
        for view in calibration.values():
            scores = positives if category in view["expected"] else negatives
            scores.append(view["cosines"][category])
        candidates = []
        for hundredth in range(-100, 101):
            threshold = hundredth / 100
            false_positives = sum(score >= threshold for score in negatives)
            omissions = sum(score < threshold for score in positives)
            candidates.append((false_positives, omissions, threshold))
        thresholds[category] = min(candidates)[2]
    return thresholds


def evaluate(views, thresholds):
    categories = {
        category: {"true_positives": 0, "false_positives": 0, "omissions": 0}
        for category in thresholds
    }
    abstentions = negative_views_with_labels = 0
    for view in views.values():
        expected = set(view["expected"])
        predicted = {
            category for category, threshold in thresholds.items()
            if view["cosines"][category] >= threshold
        }
        for category in predicted & expected:
            categories[category]["true_positives"] += 1
        for category in predicted - expected:
            categories[category]["false_positives"] += 1
        for category in (expected & thresholds.keys()) - predicted:
            categories[category]["omissions"] += 1
        abstentions += not predicted
        negative_views_with_labels += bool(predicted) and not expected

    metrics = {
        key: sum(counts[key] for counts in categories.values())
        for key in ("true_positives", "false_positives", "omissions")
    }
    metrics.update(abstentions=abstentions, negative_views_with_labels=negative_views_with_labels)
    return {"metrics": metrics, "categories": categories}


def compare(reference):
    calibration = reference["calibration"]["views"]
    categories = sorted(reference["calibration"]["categories"])
    thresholds = {
        "previous_global": dict.fromkeys(categories, reference["previous_threshold"]),
        "calibrated_global": dict.fromkeys(categories, reference["threshold"]),
        "per_category": choose_thresholds(calibration, categories),
    }
    validation = reference["validation"]["views"]
    return {
        method: {
            "thresholds": values,
            "calibration": evaluate(calibration, values),
            "validation": evaluate(validation, values),
        }
        for method, values in thresholds.items()
    }


def choose_global_threshold(views, categories):
    def errors(step):
        counts = evaluate(views, dict.fromkeys(categories, step / 100))["metrics"]
        return counts["false_positives"], counts["omissions"], step

    return min(range(-100, 101), key=errors) / 100


def fit_formulations(calibration, categories):
    """Compare les familles et règle les seuils sur la seule calibration."""
    candidates = {}
    for name, views in calibration.items():
        methods = {
            "global": dict.fromkeys(categories, choose_global_threshold(views, categories)),
            "per_category": choose_thresholds(views, categories),
        }
        for method, thresholds in methods.items():
            candidates[f"{name}/{method}"] = {
                "formulation": name, "method": method, "thresholds": thresholds,
                **evaluate(views, thresholds),
            }

    def rank(candidate):
        metrics = candidate["metrics"]
        return (metrics["false_positives"], metrics["omissions"], candidate["method"] != "global")

    # À erreur égale, préférer le seuil global puis l’ordre de déclaration des formulations.
    selected = min(candidates, key=lambda name: rank(candidates[name]))
    return selected, candidates


if __name__ == "__main__":
    reference = json.loads(REFERENCE.read_text(encoding="utf-8"))
    print(json.dumps(compare(reference), indent=2, allow_nan=False))
