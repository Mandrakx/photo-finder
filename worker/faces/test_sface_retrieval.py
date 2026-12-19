import math

import pytest

from faces.qualify_sface_retrieval import evaluate


def partition(prefix):
    def row(person, role, x, y):
        embedding = [x, y, math.sqrt(max(0, 1 - x*x - y*y))] + [0] * 125
        return dict(person=prefix + person, role=role, event=prefix + role, embedding=embedding)

    return [
        row("A", "reference", 1, 0), row("A", "reference", 1, 0), row("B", "reference", 0, 1),
        row("A", "query", .8, .4), row("B", "query", .4, .8),
        row("lookalike", "query", .83, .55), row("unknown", "query", .7, 0),
    ]


def test_frozen_operating_point_counts_held_out_errors():
    calibration = partition("cal")
    test = partition("test")
    # Une requête connue se rapproche de la mauvaise personne, un inconnu passe les deux seuils.
    test[3]["embedding"] = test[2]["embedding"]
    test[4]["embedding"] = test[5]["embedding"]
    test[6]["embedding"] = test[0]["embedding"]
    result = evaluate(dict(calibration=calibration, test=test))
    assert result["threshold"] == pytest.approx(.8)
    assert result["margin"] == pytest.approx(.4)
    assert result["calibration"] == dict(known=2, unknown=2, undetected_known=0, undetected_unknown=0, correct=2, wrong_identity=0,
                                         missed_known=0, proposed_unknown=0)
    assert result["test"] == dict(known=2, unknown=2, undetected_known=0, undetected_unknown=0, correct=0, wrong_identity=1, missed_known=1, proposed_unknown=1)


@pytest.mark.parametrize("field", ["person", "event"])
def test_rejects_overlapping_partitions(field):
    calibration, test = partition("cal"), partition("test")
    test[0][field] = calibration[0][field]
    with pytest.raises(ValueError, match="Partitions non indépendantes"):
        evaluate(dict(calibration=calibration, test=test))


def test_rejects_reference_and_query_from_one_session():
    calibration, test = partition("cal"), partition("test")
    calibration[-1]["event"] = calibration[0]["event"]
    with pytest.raises(ValueError, match="Événement commun"):
        evaluate(dict(calibration=calibration, test=test))

def test_undetected_queries_remain_in_end_to_end_denominators():
    calibration, test = partition("cal"), partition("test")
    baseline = evaluate(dict(calibration=calibration, test=test))
    for person in ("testA", "testAbsent"):
        test.append(dict(person=person, role="query", event="testMiss", detection="missed"))
    result = evaluate(dict(calibration=calibration, test=test))
    assert (result["threshold"], result["margin"]) == (baseline["threshold"], baseline["margin"])
    assert result["test"] == dict(known=3, unknown=3, correct=2, wrong_identity=0,
                                  missed_known=1, proposed_unknown=0, undetected_known=1, undetected_unknown=1)
