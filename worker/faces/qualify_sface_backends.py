"""Compare SFace OpenCV à ONNX Runtime sur un même recadrage annoté U03-C."""

import argparse
import hashlib
import json
import sys
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory
from time import perf_counter

import cv2
import numpy as np
import onnxruntime as ort

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from faces.qualify_landmarks import POINTS
from faces.qualify_profile import APOLLO_DIGEST, APOLLO_FILE, APOLLO_SCENE
from faces.qualify_resolution import SAMPLES, iou, manifest
from faces.stdio_detector import LANDMARKS


def measure(encode, crops):
    encode(crops[0])  # Charger et chauffer le moteur avant les mesures.
    times = []
    for _ in range(20):
        start = perf_counter()
        features = [encode(crop).copy() for crop in crops]
        times.append(1000 * (perf_counter() - start))
        for feature in features:
            if feature.shape != (1, 128) or not np.isfinite(feature).all() or not feature.any():
                raise ValueError("Empreinte SFace invalide")
    return np.vstack(features).astype(np.float64), round(median(times), 3)


def apollo_crops(samples, yunet, cpu):
    data = (samples / APOLLO_FILE).read_bytes()
    if hashlib.sha256(data).hexdigest() != APOLLO_DIGEST:
        raise ValueError("Copie différente du portrait Apollo annoté")
    pixels = cv2.imdecode(np.frombuffer(data, np.uint8), cv2.IMREAD_COLOR)
    detector = cv2.FaceDetectorYN.create(str(yunet), "", pixels.shape[1::-1], score_threshold=0.9)
    _, rows = detector.detect(pixels)
    return align_apollo(pixels, rows, cpu)


def align_apollo(pixels, rows, cpu):
    if rows is None or len(rows) != len(APOLLO_SCENE):
        raise ValueError("Les trois détections Apollo sont requises")
    crops = {}
    for row in rows:
        x, y, w, h = row[:4]
        matches = [name for name, box in APOLLO_SCENE.items() if iou((x, y, x + w, y + h), box) >= 0.5]
        if len(matches) != 1 or matches[0] in crops:
            raise ValueError("Région Apollo ambiguë")
        crops[matches[0]] = cpu.alignCrop(pixels, row)
    return {name: crops[name] for name in APOLLO_SCENE}


def portrait_crop(samples, cpu):
    data = (samples / "astronaut.png").read_bytes()
    if hashlib.sha256(data).hexdigest() != SAMPLES["astronaut.png"]:
        raise ValueError("Copie différente du portrait annoté")
    pixels = cv2.imdecode(np.frombuffer(data, np.uint8), cv2.IMREAD_COLOR)
    row = np.zeros(15, np.float32)
    row[4:14] = np.asarray([POINTS[name] for name in LANDMARKS]).ravel()
    return {"portrait": cpu.alignCrop(pixels, row)}


def prepare_ort_encoder(model_path, provider, profile, sample_crop):
    options = ort.SessionOptions()
    options.log_severity_level = 3
    options.enable_profiling = True
    options.profile_file_prefix = str(profile / "sface")
    session = ort.InferenceSession(str(model_path), options, providers=[provider])
    session.disable_fallback()
    if session.get_providers()[0] != provider:
        raise RuntimeError(f"Fournisseur demandé non chargé : {provider}")

    def encode(crop):
        # Le graphe effectue sa propre normalisation. OpenCV permute BGR vers RGB.
        blob = cv2.dnn.blobFromImage(crop, swapRB=True)
        return session.run(["fc1"], {"data": blob})[0]

    encode(sample_crop)
    trace = json.loads(Path(session.end_profiling()).read_text())
    convolutions = {e["args"]["provider"] for e in trace if "Conv" in e.get("args", {}).get("op_name", "")
                    and "provider" in e["args"]}
    if convolutions != {provider}:
        raise RuntimeError(f"Placement des convolutions inattendu : {convolutions}")
    # Mesurer ensuite sans le coût de la trace, transferts inclus pour CUDA.
    options.enable_profiling = False
    session = ort.InferenceSession(str(model_path), options, providers=[provider])
    session.disable_fallback()
    if session.get_providers()[0] != provider:
        raise RuntimeError(f"Fournisseur absent pour le chronométrage : {provider}")
    return encode


def qualify(samples, model_path, expected, profile, yunet=None):
    registry = Path(__file__).resolve().parents[2] / "crates/models/registry.json"
    model = next(m for m in json.loads(registry.read_text()) if (m["model"], m["version"]) == ("sface", "2021dec"))
    if hashlib.sha256(model_path.read_bytes()).hexdigest() != model["sha256"]:
        raise ValueError("Poids SFace différents du registre")

    cpu = cv2.FaceRecognizerSF.create(str(model_path), "")
    regions = apollo_crops(samples, yunet, cpu) if yunet else portrait_crop(samples, cpu)
    crops = list(regions.values())
    reference, cpu_ms = measure(cpu.feature, crops)

    cuda = "CUDAExecutionProvider"
    available = ort.get_available_providers()
    provider = cuda if cuda in available else "CPUExecutionProvider"
    encode = prepare_ort_encoder(model_path, provider, profile, crops[0])
    candidate, ort_ms = measure(encode, crops)
    agreement = (reference / np.linalg.norm(reference, axis=1, keepdims=True)) @ (
        candidate / np.linalg.norm(candidate, axis=1, keepdims=True)).T
    cosine = float(agreement.diagonal().min())
    # Accord numérique des moteurs sur la même entrée, pas un seuil de reconnaissance.
    if cosine < 0.9999 or not np.array_equal(agreement.argmax(axis=1), np.arange(len(crops))):
        raise ValueError(f"Écart OpenCV/ONNX Runtime : cosinus {cosine}")
    selected = "cuda" if provider == cuda else "opencv-cpu"
    if selected != expected:
        raise RuntimeError(f"Moteur observé {selected}, attendu {expected}")
    if selected == "opencv-cpu":
        for crop, vector in zip(crops, reference):
            np.testing.assert_allclose(cpu.feature(crop).ravel(), vector, rtol=1e-5, atol=1e-5)
    return dict(selected=selected, available=available, conv_provider=provider, cosine=cosine,
                opencv=cv2.__version__, onnxruntime=ort.__version__, samples=20,
                region_cosines=dict(zip(regions, agreement.diagonal().tolist())),
                opencv_median_ms=cpu_ms, ort_median_ms=ort_ms)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("sface", type=Path)
    parser.add_argument("--expect", choices=["cuda", "opencv-cpu"], required=True)
    parser.add_argument("--apollo-yunet", type=Path, help="Mesurer une série de trois visages du groupe Apollo")
    args = parser.parse_args()
    before = manifest(args.samples)
    try:
        with TemporaryDirectory() as profile:
            result = qualify(args.samples, args.sface, args.expect, Path(profile), args.apollo_yunet)
    finally:
        if manifest(args.samples) != before:
            raise RuntimeError("Manifeste des copies modifié")
    print(json.dumps(dict(**result, manifest_files=len(before))))


if __name__ == "__main__":
    main()
