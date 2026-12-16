"""Qualification locale de BLIP anglais puis Marian anglais-français, en série."""

import hashlib
import io
import json
import resource
import time
from dataclasses import asdict
from pathlib import Path

from evaluate import SAMPLES, Target, attempt


RECIPE = "blip-marian-single-fp16-greedy24-40"
MANIFEST = Path(__file__).with_name("blip-marian-models.json")


def verify_models():
    models = json.loads(MANIFEST.read_text(encoding="utf-8"))
    for directory, model in models.items():
        for filename, expected in model["sha256"].items():
            with (Path(directory) / filename).open("rb") as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
                    raise ValueError(f"Empreinte invalide pour {directory}/{filename}")
    return models


def evaluate():
    import torch
    import transformers
    from PIL import Image
    from transformers import (
        BertTokenizerFast, BlipForConditionalGeneration, BlipImageProcessor,
        MarianMTModel, MarianTokenizer,
    )

    models = verify_models()
    start = time.perf_counter()
    device = torch.device("cuda:0")
    local = {"local_files_only": True}
    # Les deux dépôts publient un state_dict PyTorch ; chargement restreint aux poids.
    weights = dict(**local, dtype=torch.float16, weights_only=True, use_safetensors=False)
    images = BlipImageProcessor.from_pretrained("blip", **local)
    english = BertTokenizerFast.from_pretrained("blip", **local)
    captioner = BlipForConditionalGeneration.from_pretrained("blip", **weights).to(device).eval()
    french = MarianTokenizer.from_pretrained("marian", **local)
    translator = MarianMTModel.from_pretrained("marian", **weights).to(device).eval()
    torch.cuda.synchronize()
    load_s = time.perf_counter() - start
    model_id = "+".join(model["model"] for model in models.values())
    revision = "+".join(model["revision"] for model in models.values())

    @torch.inference_mode()
    def generate(target, metrics):
        encoded = (Path("samples") / target.photo_id).read_bytes()
        if hashlib.sha256(encoded).hexdigest() != target.content_sha256:
            raise ValueError("Copie de qualification inattendue.")
        with Image.open(io.BytesIO(encoded)) as image:
            pixels = images(image.convert("RGB"), return_tensors="pt").pixel_values
        tokens = captioner.generate(pixel_values=pixels.to(device, dtype=torch.float16),
                                    max_new_tokens=24, do_sample=False, num_beams=1)
        text = english.decode(tokens[0], skip_special_tokens=True).strip()
        if not text:
            raise ValueError("Légende anglaise absente.")
        metrics["english"] = text
        metrics["blip_limit_reached"] = tokens.shape[1] >= 25
        inputs = french(text, return_tensors="pt").to(device)
        tokens = translator.generate(**inputs, max_new_tokens=40, do_sample=False, num_beams=1)
        metrics["marian_limit_reached"] = tokens.shape[1] >= 41
        return french.decode(tokens[0], skip_special_tokens=True)

    rows = []
    torch.cuda.reset_peak_memory_stats(device)
    for name, (digest, category, details) in SAMPLES.items():
        start = time.perf_counter()
        target = Target(name, 1, digest, model_id, revision, RECIPE)
        metrics = {}
        result = attempt(target, lambda: generate(target, metrics))
        torch.cuda.synchronize()
        rows.append(dict(**asdict(result), **metrics, category=category, details=details,
                         elapsed_s=round(time.perf_counter() - start, 6)))

    return dict(models=models, recipe=RECIPE, gpu=torch.cuda.get_device_name(device),
                torch=torch.__version__, transformers=transformers.__version__, load_s=load_s,
                peak_cuda_allocated_mib=torch.cuda.max_memory_allocated(device) / 2**20,
                peak_cuda_reserved_mib=torch.cuda.max_memory_reserved(device) / 2**20,
                peak_process_rss_mib=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024,
                photos=rows)


if __name__ == "__main__":
    print(json.dumps(evaluate(), ensure_ascii=True, indent=2))
