import json

import numpy as np
import pytest

from semantic.encode_texts import invalidation_key
from semantic.scene_labels import VIS06_VOCABULARY, VOCABULARY, SceneClassifier
from semantic.stdio_encoder import MODEL_ID, REVISION
from semantic.vector_payload import DIMENSION, to_payload_json


def payload(index, key):
    encoded = np.zeros(DIMENSION, dtype=np.float32)
    encoded[index] = 1
    return to_payload_json({"vector": encoded, "key": key, "model_id": MODEL_ID, "revision": REVISION})


@pytest.fixture
def text_payloads():
    return {
        scene.id: payload(0 if scene.id in {"beach", "mountain"} else index + 1,
                          invalidation_key(scene.prompt, MODEL_ID, REVISION))
        for index, scene in enumerate(VOCABULARY)
    }


def test_suggests_multiple_scenes_and_includes_exact_threshold(text_payloads):
    scores = SceneClassifier(text_payloads).classify(
        payload(0, "content-1"), expected_image_key="content-1", minimum_cosine=1
    )
    assert [(score.scene.id, score.scene.label, score.cosine) for score in scores] == [
        ("beach", "plage", 1.0), ("mountain", "montagne", 1.0),
    ]


def test_abstains_when_no_scene_meets_threshold(text_payloads):
    assert SceneClassifier(text_payloads).classify(
        payload(20, "content-1"), expected_image_key="content-1", minimum_cosine=0.1
    ) == []


def test_suggests_only_scenes_with_qualified_thresholds(text_payloads):
    classifier = SceneClassifier(text_payloads)
    scores = classifier.classify(
        payload(0, "content-1"), expected_image_key="content-1",
        minimum_cosine={"mountain": 0.8, "garden": 0.1},
    )
    assert [score.scene.id for score in scores] == ["mountain"]

    with pytest.raises(ValueError, match="étrangère"):
        classifier.classify(
            payload(0, "content-1"), expected_image_key="content-1",
            minimum_cosine={"unknown": 0.1},
        )


def test_rejects_vectors_from_another_revision(text_payloads):
    classifier = SceneClassifier(text_payloads)
    other = json.loads(payload(0, "content-1"))
    other["revision"] = "another-revision"
    with pytest.raises(ValueError, match="Génération"):
        classifier.classify(json.dumps(other), expected_image_key="content-1", minimum_cosine=0.1)


def test_rejects_stale_image_key(text_payloads):
    with pytest.raises(ValueError, match="périmée"):
        SceneClassifier(text_payloads).classify(
            payload(0, "content-1"), expected_image_key="content-2", minimum_cosine=0.1
        )


def test_rejects_stale_text_prompt(text_payloads):
    text_payloads["beach"] = payload(0, invalidation_key("plage", MODEL_ID, REVISION))
    with pytest.raises(ValueError, match="périmée"):
        SceneClassifier(text_payloads)


def test_rejects_missing_scene(text_payloads):
    del text_payloads["garden"]
    with pytest.raises(ValueError, match="incomplets"):
        SceneClassifier(text_payloads)


@pytest.mark.parametrize("threshold", [float("nan"), 1.01])
def test_rejects_invalid_threshold(text_payloads, threshold):
    with pytest.raises(ValueError, match="seuil"):
        SceneClassifier(text_payloads).classify(
            payload(0, "content-1"), expected_image_key="content-1", minimum_cosine=threshold
        )


def test_averages_and_renormalizes_formulations_for_extended_vocabulary():
    forest = next(scene for scene in VIS06_VOCABULARY if scene.id == "tropical_forest")
    formulations = {forest.id: (forest.prompt, "une forêt tropicale")}
    text_payloads = {
        prompt: payload(index, invalidation_key(prompt, MODEL_ID, REVISION))
        for index, prompt in enumerate(formulations[forest.id])
    }
    classifier = SceneClassifier(text_payloads, vocabulary=(forest,), formulations=formulations)
    scores = classifier.classify(
        payload(0, "content"), expected_image_key="content", minimum_cosine=0.7,
    )
    (score,) = scores
    assert score.scene.id == "tropical_forest"
    assert score.scene.aliases == ("jungle",)
    assert score.scene.parents == ("forest",)
    assert score.cosine == pytest.approx(2 ** -0.5)

    text_payloads["une forêt tropicale"] = text_payloads[forest.prompt]
    with pytest.raises(ValueError, match="périmée"):
        SceneClassifier(text_payloads, vocabulary=(forest,), formulations=formulations)
