"""Mesurer les repères de profil et le rappel de YuNet sur des scènes annotées."""

import argparse
import json
import sys
from math import dist
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from core.inference import BatchInput
from faces.qualify_resolution import iou, manifest
from faces.stdio_detector import LANDMARKS, MODEL_ID, MODEL_VERSION, PreviewDetector


# Annotations à vue dans camera.png (512 x 512), fixées avant inférence.
# L’œil et la commissure du côté gauche du sujet sont occultés.
DIGEST = "b0793d2adda0fa6ae899c03989482bff9a42d3d5690fc7e3648f2795d730c23a"
FACE = (182, 112, 256, 200)
VISIBLE = {"right_eye": (237, 147), "nose": (252, 168), "right_mouth": (231, 182)}

# Copie OBJ-005-B, scène de mariage (1024 × 684). Le carré isole le marié.
# Cadre et points annotés à vue dans le repère du carré, avant inférence.
WEDDING_FILE = "fbde77a07ece0cc0.jpg"
WEDDING_DIGEST = "70662dbb17d1bbf190d01da6df341d805693f71c54172b64fd9d197948eed534"
WEDDING_CROP = (736, 76, 1024, 364)
WEDDING_FACE = (11, 99, 187, 273)
WEDDING_VISIBLE = {"left_eye": (60, 151), "nose": (13, 184), "left_mouth": (59, 212)}


# Cadres annotés à vue sur la scène entière avant inférence. À gauche, seule
# la partie visible du visage derrière la mariée sert de référence.
WEDDING_SCENE = {
    "marie": tuple(v + WEDDING_CROP[i % 2] for i, v in enumerate(WEDDING_FACE)),
    "mariee": (249, 215, 408, 408),
    "officiante": (658, 254, 787, 400),
    "invite_partiellement_masque": (166, 178, 268, 348),
}

# Copie OBJ-005-B (1024 × 682), cadres fixés à vue avant inférence.
# La troisième personne tourne le dos et ne présente aucun visage visible.
BEACH_FILE = "68a6b366ad1a361d.jpg"
BEACH_DIGEST = "9abed79fef65fcd6a5c413b15775fe1d3a8b722486f0fe8f7184483fe9d1247e"
BEACH_SCENE = {
    "premier_plan": (655, 121, 699, 177),
    "arriere_plan": (893, 32, 927, 71),
}

# Copie OBJ-005-B (1024 × 786), joueur tête inclinée. Cadre fixé à vue
# avant inférence sur la scène entière, en excluant la casquette.
TENNIS_FILE = "13b9d8ab697d0893.jpg"
TENNIS_DIGEST = "7a4fe8e4d8e3b2e16fc9a8f45339930f6c20509105ebb8608305e1195501d678"
TENNIS_SCENE = {"joueur": (635, 165, 710, 248)}

# Réception en salle (1024 × 768), cadres discernables fixés avant inférence.
# La personne de dos et les silhouettes indistinctes au fond sont exclues.
RECEPTION_FILE = "b053b1f12641af60.jpg"
RECEPTION_DIGEST = "587c8ae8dd930fa57b02cc9313a954548dc0fe0ba6053decb164f7748e1517b8"
RECEPTION_SCENE = {
    "premier_plan_gauche": (463, 213, 552, 325),
    "premier_plan_droit": (550, 227, 669, 357),
    "arriere_plan_centre": (838, 226, 879, 281),
    "arriere_plan_profil": (927, 208, 978, 279),
}

# Rassemblement nocturne (1024 × 683). Annotations à vue avant inférence.
# Malgré le flou, le front, la joue et le menton délimitent ces trois visages.
NIGHT_FILE = "e44cac73a1409fc5.jpg"
NIGHT_DIGEST = "01b411eea7c30cdd8a2a70a91ba8bd59c1367608779345defe1496a6c7bffd07"
NIGHT_SCENE = {
    "profil_gauche": (35, 380, 97, 441),
    "profil_pres_des_etincelles": (428, 546, 458, 584),
    "visage_flou_droit": (762, 515, 837, 599),
}
# Zones indécidables : bord gauche tronqué, tête de trois quarts dos,
# silhouettes lointaines et tête brouillée au centre bas. Une détection
# centrée dans ces zones est rapportée à part.
NIGHT_IGNORE = ((0, 226, 19, 347), (104, 351, 200, 465),
                (205, 335, 1024, 501), (478, 506, 558, 605))

# Portrait NASA S69-31739 (640 × 502), lot indépendant de la calibration.
# Cadres fixés à vue avant inférence. Aucun autre visage ni zone ambiguë.
APOLLO_FILE = "S69-31739.jpg"
APOLLO_DIGEST = "dc2b34c63550b50f4b62f49757b7d9d580bee50d6ae049163c751c4be537d5b4"
APOLLO_SCENE = {
    "gauche": (123, 170, 186, 250),
    "centre": (278, 79, 340, 152),
    "droite": (436, 177, 503, 255),
}

# Projection dans Unity, NASA ISS045e019776 (639 × 425). Les quatre
# cadres sont fixés à vue avant inférence. Aucune zone ambiguë.
MOVIE_FILE = "iss045e019776.jpg"
MOVIE_DIGEST = "ea2dceaa0d1dbc011f0fdd02f4f01034c713a0727876acbfbbbc6941a5332bc5"
MOVIE_SCENE = {
    "assis_gauche": (270, 165, 295, 196),
    "au_fond_centre": (325, 124, 345, 150),
    "au_fond_droit": (387, 98, 408, 124),
    "allonge": (331, 246, 357, 276),
}


def detections(source, size, model, score_threshold=None):
    preview = source.resize((size, round(size * source.height / source.width)), Image.Resampling.LANCZOS)
    detector = PreviewDetector(model, "preview", preview)
    if score_threshold is not None:
        detector.detector.setScoreThreshold(score_threshold)
    item = BatchInput("profile", "preview", None)
    faces = detector.infer_batch(MODEL_ID, MODEL_VERSION, [item])["profile"]["faces"]
    for face in sorted(faces, key=lambda record: record["score"], reverse=True):
        x, y = face["x"] * source.width, face["y"] * source.height
        box = (x, y, x + face["width"] * source.width, y + face["height"] * source.height)
        yield box, face


def measure_scene(source, size, model, annotations, score_threshold=None, ignore_regions=()):
    remaining = dict(annotations)
    matched = {}
    false_positives = 0
    ignored = 0
    for box, _ in detections(source, size, model, score_threshold):
        overlap, name = max(((iou(box, ref), name) for name, ref in remaining.items()), default=(0, None))
        if overlap >= 0.5:
            matched[name] = round(overlap, 3)
            del remaining[name]
        else:
            cx, cy = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2
            if any(l <= cx < r and t <= cy < b for l, t, r, b in ignore_regions):
                ignored += 1
            else:
                false_positives += 1
    result = dict(width=size, matched_iou=matched, missed=list(remaining), false_positives=false_positives)
    if ignore_regions:
        result["ignored"] = ignored
    return result


def measure(source, size, model, reference_box, visible):
    faces = list(detections(source, size, model))
    matches = []
    for box, face in faces:
        overlap = iou(box, reference_box)
        if overlap >= 0.5:
            matches.append((overlap, face))
    result = dict(size=size, missed=int(not matches), false_positives=len(faces) - int(bool(matches)),
                  visible_errors_px=None, occluded=[name for name in LANDMARKS if name not in visible])
    if matches:
        overlap, face = max(matches, key=lambda match: match[0])
        errors = {}
        for name, reference in visible.items():
            point = face["landmarks"][name]
            observed = (point["x"] * source.width, point["y"] * source.height)
            errors[name] = round(dist(reference, observed) * size / source.width, 2)
        result.update(iou=round(overlap, 3), visible_errors_px=errors)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path, help="Dossier des copies de recette")
    parser.add_argument("model", type=Path)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--wedding", action="store_true", help="Mesurer le profil de la copie de mariage OBJ-005-B")
    modes.add_argument("--wedding-scene", action="store_true", help="Mesurer les quatre visages en contexte")
    modes.add_argument("--beach-scene", action="store_true", help="Mesurer les deux petits visages sur la plage")
    modes.add_argument("--tennis-scene", action="store_true", help="Mesurer le visage du joueur de tennis")
    modes.add_argument("--reception-scene", action="store_true", help="Mesurer quatre visages en salle sombre")
    modes.add_argument("--night-scene", action="store_true", help="Mesurer trois visages au rassemblement nocturne")
    modes.add_argument("--apollo-scene", action="store_true", help="Mesurer le portrait de groupe indépendant Apollo 11")
    modes.add_argument("--movie-scene", action="store_true", help="Mesurer le groupe en faible lumière dans Unity")
    parser.add_argument("--compare-scores", action="store_true",
                        help="Comparer les seuils YuNet de 0,90 et 0,75 sur la scène annotée")
    args = parser.parse_args()
    if args.compare_scores and not (args.wedding_scene or args.beach_scene or args.tennis_scene
                                    or args.reception_scene or args.night_scene or args.apollo_scene or args.movie_scene):
        parser.error("--compare-scores exige une scène entière annotée")
    before = manifest(args.samples)
    name, digest, box, visible = "camera.png", DIGEST, FACE, VISIBLE
    annotations = None
    if args.wedding or args.wedding_scene:
        name, digest, box, visible = WEDDING_FILE, WEDDING_DIGEST, WEDDING_FACE, WEDDING_VISIBLE
        if args.wedding_scene:
            annotations = WEDDING_SCENE
    elif args.beach_scene:
        name, digest, annotations = BEACH_FILE, BEACH_DIGEST, BEACH_SCENE
    elif args.tennis_scene:
        name, digest, annotations = TENNIS_FILE, TENNIS_DIGEST, TENNIS_SCENE
    elif args.reception_scene:
        name, digest, annotations = RECEPTION_FILE, RECEPTION_DIGEST, RECEPTION_SCENE
    elif args.night_scene:
        name, digest, annotations = NIGHT_FILE, NIGHT_DIGEST, NIGHT_SCENE
    elif args.apollo_scene:
        name, digest, annotations = APOLLO_FILE, APOLLO_DIGEST, APOLLO_SCENE
    elif args.movie_scene:
        name, digest, annotations = MOVIE_FILE, MOVIE_DIGEST, MOVIE_SCENE
    if before[name][2] != digest:
        raise ValueError("Copie différente de celle annotée")
    with Image.open(args.samples / name) as image:
        source = image.convert("RGB")
    if args.wedding:
        source = source.crop(WEDDING_CROP)
    widths = (384, 512)
    if args.beach_scene or args.tennis_scene or args.reception_scene or args.night_scene:
        widths += (source.width,)
    for size in widths:
        for threshold in (0.90, 0.75) if args.compare_scores else (None,):
            if annotations is not None:
                result = measure_scene(source, size, args.model, annotations, threshold,
                                       NIGHT_IGNORE if args.night_scene else ())
            else:
                result = measure(source, size, args.model, box, visible)
            if threshold is not None:
                result["score_threshold"] = threshold
            if manifest(args.samples) != before:
                raise RuntimeError(f"Manifeste modifié après la passe à {size} px")
            print(json.dumps(result))


if __name__ == "__main__":
    main()
