"""Post-traitement RT-DETR : 0..N détections par image, sans plafond à un objet."""

import numpy as np

SCORE = 0.50  # copie de evaluation.SCORE : le runtime LPAC y place un autre evaluation.py.
MAX_QUERIES = 300  # RT-DETR émet 300 requêtes ; même borne que evaluation_native.


def detections(logits, boxes, width, height, labels, threshold=SCORE):
    """logits (requêtes, classes) et boxes (requêtes, 4 cx/cy/w/h normalisés) -> liste triée.

    Même règle qu'evaluation_native : sigmoïde par classe, score strictement > seuil.
    Ordre stable : score décroissant, puis requête, puis classe croissantes.
    """
    logits, boxes = np.asarray(logits, np.float32), np.asarray(boxes, np.float32)
    scores = 1 / (1 + np.exp(-logits))
    if not (np.isfinite(scores).all() and np.isfinite(boxes).all()):
        raise ValueError("Prédiction non finie.")
    out = []
    for flat in np.argsort(-scores, axis=None, kind="stable")[:MAX_QUERIES]:
        query, label = np.unravel_index(flat, scores.shape)
        score = float(scores[query, label])
        if score <= threshold:
            break
        x, y, w, h = boxes[query].tolist()
        out.append({"class_id": int(label), "class": labels[str(label)], "score": score,
                    "xyxy_pixels": [(x-w/2)*width, (y-h/2)*height, (x+w/2)*width, (y+h/2)*height]})
    return out
