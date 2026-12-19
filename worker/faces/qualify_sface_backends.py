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
from faces.qualify_resolution import SAMPLES, manifest
from faces.stdio_detector import LANDMARKS


def measure(encode):
    encode()  # Charger et chauffer le moteur avant les mesures.
    times = []
    for _ in range(20):
        start = perf_counter()
        feature = encode()
        times.append(1000 * (perf_counter() - start))
        if feature.shape != (1, 128) or not np.isfinite(feature).all() or not feature.any():
            raise ValueError("Empreinte SFace invalide")
    return feature.astype(np.float64).ravel(), round(median(times), 3)


def qualify(samples, model_path, expected, profile):
    registry = Path(__file__).resolve().parents[2] / "crates/models/registry.json"
    model = next(m for m in json.loads(registry.read_text()) if (m["model"], m["version"]) == ("sface", "2021dec"))
    if hashlib.sha256(model_path.read_bytes()).hexdigest() != model["sha256"]:
        raise ValueError("Poids SFace différents du registre")

    data = (samples / "astronaut.png").read_bytes()
    if hashlib.sha256(data).hexdigest() != SAMPLES["astronaut.png"]:
        raise ValueError("Copie différente du portrait annoté")
    pixels = cv2.imdecode(np.frombuffer(data, np.uint8), cv2.IMREAD_COLOR)
    cpu = cv2.FaceRecognizerSF.create(str(model_path), "")
    row = np.zeros(15, np.float32)
    row[4:14] = np.asarray([POINTS[name] for name in LANDMARKS]).ravel()
    crop = cpu.alignCrop(pixels, row)
    reference, cpu_ms = measure(lambda: cpu.feature(crop))

    cuda = "CUDAExecutionProvider"
    available = ort.get_available_providers()
    provider = cuda if cuda in available else "CPUExecutionProvider"
    options = ort.SessionOptions()
    options.log_severity_level = 3
    options.enable_profiling = True
    options.profile_file_prefix = str(profile / "sface")
    session = ort.InferenceSession(str(model_path), options, providers=[provider])
    session.disable_fallback()
    if session.get_providers()[0] != provider:
        raise RuntimeError(f"Fournisseur demandé non chargé : {provider}")

    def encode():
        # Le graphe effectue sa propre normalisation. OpenCV permute BGR vers RGB.
        blob = cv2.dnn.blobFromImage(crop, swapRB=True)
        return session.run(["fc1"], {"data": blob})[0]

    encode()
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
    candidate, ort_ms = measure(encode)
    cosine = float(reference @ candidate / (np.linalg.norm(reference) * np.linalg.norm(candidate)))
    # Accord numérique des moteurs sur la même entrée, pas un seuil de reconnaissance.
    if cosine < 0.9999:
        raise ValueError(f"Écart OpenCV/ONNX Runtime : cosinus {cosine}")
    selected = "cuda" if provider == cuda else "opencv-cpu"
    if selected != expected:
        raise RuntimeError(f"Moteur observé {selected}, attendu {expected}")
    if selected == "opencv-cpu":
        fallback = cpu.feature(crop)
        np.testing.assert_allclose(fallback.ravel(), reference, rtol=1e-5, atol=1e-5)
    return dict(selected=selected, available=available, conv_provider=provider, cosine=cosine,
                opencv=cv2.__version__, onnxruntime=ort.__version__, samples=20,
                opencv_median_ms=cpu_ms, ort_median_ms=ort_ms)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("sface", type=Path)
    parser.add_argument("--expect", choices=["cuda", "opencv-cpu"], required=True)
    args = parser.parse_args()
    before = manifest(args.samples)
    try:
        with TemporaryDirectory() as profile:
            result = qualify(args.samples, args.sface, args.expect, Path(profile))
    finally:
        if manifest(args.samples) != before:
            raise RuntimeError("Manifeste des copies modifié")
    print(json.dumps(dict(**result, manifest_files=len(before))))


if __name__ == "__main__":
    main()
