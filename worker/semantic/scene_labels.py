"""Vocabulaire de scènes et scores cosinus pour les vecteurs SigLIP 2 qualifiés."""

import math
from collections.abc import Mapping
from dataclasses import dataclass

import numpy as np

from .encode_texts import invalidation_key
from .stdio_encoder import MODEL_ID, REVISION
from .vector_payload import read_payload_json


VOCABULARY_REVISION = "scenes-fr-v1"


@dataclass(frozen=True)
class Scene:
    id: str
    label: str
    prompt: str
    aliases: tuple[str, ...] = ()
    parents: tuple[str, ...] = ()


# Modifier la révision du vocabulaire si un identifiant, un libellé ou une phrase change.
VOCABULARY = (
    Scene("landscape", "paysage", "une photographie d’un vaste paysage naturel"),
    Scene("beach", "plage", "une plage de sable au bord de la mer"),
    Scene("mountain", "montagne", "un paysage de montagnes aux sommets et aux vallées"),
    Scene("garden", "jardin", "un jardin aménagé avec de la végétation et des fleurs"),
    Scene("building", "bâtiment", "un bâtiment photographié de l’extérieur"),
    Scene("meal", "repas", "un repas servi dans des assiettes sur une table"),
    Scene("event", "événement", "un événement festif avec des personnes rassemblées"),
    Scene("activity", "activité", "des personnes en train de pratiquer une activité de loisir ou un sport"),
)

VIS06_VOCABULARY_REVISION = "scenes-fr-vis06-v1"
VIS06_VOCABULARY = VOCABULARY + (
    Scene("city", "ville", "une vue urbaine avec des rues ou des immeubles"),
    Scene("forest", "forêt", "une forêt avec de nombreux arbres formant un sous-bois"),
    Scene("countryside", "campagne", "un paysage rural avec des champs ou des fermes"),
    Scene("tropical_forest", "forêt tropicale", "une jungle dense avec lianes et feuillage tropical",
          aliases=("jungle",), parents=("forest",)),
    Scene("lake", "lac", "un lac entouré de rives, vu depuis la terre"),
)


ALTERNATIVE_PROMPTS = {
    "landscape": "une vue panoramique de la nature",
    "beach": "le rivage de la mer avec du sable ou des galets",
    "mountain": "des sommets montagneux",
    "garden": "un jardin avec des plantations entretenues",
    "building": "une façade ou un édifice vu de dehors",
    "meal": "un plat préparé prêt à manger",
    "event": "une fête, une cérémonie ou un défilé",
    "activity": "une personne en mouvement qui fait du sport ou un loisir",
    "city": "un paysage de ville",
    "forest": "des bois avec des arbres serrés",
    "countryside": "une vue de campagne avec prés, cultures ou village",
    "tropical_forest": "une forêt tropicale avec des palmes et des fougères",
    "lake": "une étendue d’eau intérieure bordée de terre",
}


@dataclass(frozen=True)
class SceneScore:
    scene: Scene
    cosine: float


def _read_vector(payload_json, expected_key=None):
    record = read_payload_json(payload_json, expected_key=expected_key)
    if (record["model_id"], record["revision"]) != (MODEL_ID, REVISION):
        raise ValueError("Génération SigLIP 2 incompatible avec ce vocabulaire.")
    return record["vector"]


class SceneClassifier:
    """Réutilise un jeu complet de vecteurs texte issu du worker SigLIP 2."""

    def __init__(self, text_payloads, *, vocabulary=VOCABULARY, formulations=None):
        self._vocabulary = tuple(vocabulary)
        scene_ids = {scene.id for scene in self._vocabulary}
        if not scene_ids or len(scene_ids) != len(self._vocabulary):
            raise ValueError("Identifiants de scène vides ou dupliqués.")
        if formulations is None:
            if text_payloads.keys() != scene_ids:
                raise ValueError("Vecteurs texte incomplets ou étrangers au vocabulaire.")
            formulations = {scene.id: (scene.prompt,) for scene in self._vocabulary}
            text_payloads = {scene.prompt: text_payloads[scene.id] for scene in self._vocabulary}
        if formulations.keys() != scene_ids or any(not prompts for prompts in formulations.values()):
            raise ValueError("Formulations manquantes ou étrangères au vocabulaire.")
        if text_payloads.keys() != {prompt for prompts in formulations.values() for prompt in prompts}:
            raise ValueError("Vecteurs texte incomplets ou étrangers au vocabulaire.")
        vectors = {
            prompt: _read_vector(payload, invalidation_key(prompt, MODEL_ID, REVISION))
            for prompt, payload in text_payloads.items()
        }
        self._text = np.stack([
            _centroid([vectors[prompt] for prompt in formulations[scene.id]])
            for scene in self._vocabulary
        ])

    def classify(self, image_payload, *, expected_image_key, minimum_cosine):
        """Applique un seuil global ou les seuils des seules scènes à proposer."""
        scene_ids = {scene.id for scene in self._vocabulary}
        if isinstance(minimum_cosine, Mapping):
            thresholds = minimum_cosine
            if not thresholds.keys() <= scene_ids:
                raise ValueError("Seuil fourni pour une scène étrangère au vocabulaire.")
        else:
            thresholds = dict.fromkeys(scene_ids, minimum_cosine)
        if any(not math.isfinite(value) or not -1 <= value <= 1 for value in thresholds.values()):
            raise ValueError("Le seuil cosinus doit être compris entre -1 et 1.")
        if not expected_image_key:
            raise ValueError("Clé d’invalidation de l’image obligatoire.")
        image = _read_vector(image_payload, expected_image_key)
        cosines = np.clip(self._text @ image, -1.0, 1.0)
        scores = [
            SceneScore(scene, float(cosine))
            for scene, cosine in zip(self._vocabulary, cosines, strict=True)
            if scene.id in thresholds and float(cosine) >= thresholds[scene.id]
        ]
        return sorted(scores, key=lambda score: (-score.cosine, score.scene.id))


def _centroid(vectors):
    if len(vectors) == 1:
        return vectors[0]
    center = np.mean(vectors, axis=0)
    norm = np.linalg.norm(center)
    if norm == 0:
        raise ValueError("Moyenne des formulations de norme nulle.")
    return center / norm
