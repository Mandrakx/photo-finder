"""OBJ-003 : sorties de detections() -> zones normalisées 0..1 de l'aperçu orienté, avec provenance.

Champs alignés sur le catalogue : x, y, width, height (RegionNote, repère du contenu orienté) et
model_id / model_version / content_id (Analysis, CAT-007). Le worker ne publie rien lui-même.
"""

if __package__:
    from .labels_fr import label_fr
else:
    from labels_fr import label_fr


def _clamp(v):
    return min(1.0, max(0.0, v))


def normalized_regions(dets, width, height):
    """Zones localisées dans l'ordre des détections, avant ajout de la provenance.

    width/height : taille en pixels de l'aperçu orienté sur lequel les détections ont été calculées.
    Les boîtes sont bornées à l'image ; une boîte sans surface après bornage est écartée.
    """
    if not (width > 0 and height > 0):
        raise ValueError("Dimensions d'aperçu invalides.")
    out = []
    for d in dets:
        x0, y0, x1, y1 = d["xyxy_pixels"]
        x0, x1, y0, y1 = _clamp(x0 / width), _clamp(x1 / width), _clamp(y0 / height), _clamp(y1 / height)
        if x1 <= x0 or y1 <= y0:
            continue
        out.append({"x": x0, "y": y0, "width": x1 - x0, "height": y1 - y0, "score": d["score"],
                    "class_id": d["class_id"], "label_fr": label_fr(d["class_id"])})
    return out


def regions(dets, width, height, model_id, model_version, content_id):
    """Zones prêtes à publier (kind « objects »)."""
    return [
        {**zone, "model_id": model_id, "model_version": model_version, "content_id": content_id}
        for zone in normalized_regions(dets, width, height)
    ]


def to_pixels(region, width, height):
    """Zone normalisée -> [x0, y0, x1, y1] en pixels d'un aperçu de taille width x height."""
    x, y = region["x"] * width, region["y"] * height
    return [x, y, x + region["width"] * width, y + region["height"] * height]
