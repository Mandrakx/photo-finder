"""Qualification hors ligne de SmolVLM sur sept copies isolées, sans publication."""

from __future__ import annotations

import hashlib
import io
import json
import time
from collections.abc import Callable
from dataclasses import asdict, dataclass
from pathlib import Path


MODEL = "HuggingFaceTB/SmolVLM-256M-Instruct"
REVISION = "d039ab0d4b9311b617e8ffec1d06c8464364aeb3"
MODEL_SHA256 = "74dea5904032e5ae99a2e0eef5179e6ac0f1dedc3ab0c7c2a5d4d387c843203e"
PROMPT = (
    "Décris le sujet principal et ce qui est visible sur cette image. "
    "Réponds uniquement en français, en une seule phrase courte."
)
RECIPE = "fr-1-single512-fp16-greedy48"

# Catégorie et deux détails visibles par image, fixés avant la génération.
# La catégorie annotée sert de référence simple. Le modèle ne voit que l’image et PROMPT.
SAMPLES = {
    "astronaut.png": (
        "88431cd9653ccd539741b555fb0a46b61558b301d4110412b5bc28b5e3ea6cb5",
        "une astronaute",
        ("combinaison orange", "casque"),
    ),
    "camera.png": (
        "b0793d2adda0fa6ae899c03989482bff9a42d3d5690fc7e3648f2795d730c23a",
        "un photographe",
        ("appareil sur trépied", "scène extérieure"),
    ),
    "chelsea.png": (
        "596aa1e7cb875eb79f437e310381d26b338a81c2da23439704a73c4651e8c4bb",
        "un chat",
        ("gros plan", "yeux jaune-vert"),
    ),
    "coffee.png": (
        "cc02f8ca188b167c775a7101b5d767d1e71792cf762c33d6fa15a4599b5a8de7",
        "une tasse de café",
        ("soucoupe", "cuillère"),
    ),
    "coins.png": (
        "f8d773fc9cfa6f4d8e5942dc34d0a0788fcaed2a4fefbbed0aef5398d7ef4cba",
        "des pièces de monnaie",
        ("disposition en rangées", "fond sombre"),
    ),
    "horse.png": (
        "c7fb60789fe394c485f842291ea3b21e50d140f39d6dcb5fb9917cc178225455",
        "un cheval",
        ("silhouette noire", "fond blanc"),
    ),
    "rocket.jpg": (
        "c2dd0de7c538df8d111e479619b129464d0269d0ae5fd18ca91d33a7fdfea95c",
        "une fusée",
        ("structures métalliques autour", "éclairage au sol"),
    ),
}


@dataclass(frozen=True)
class Target:
    photo_id: str
    file_revision: int
    content_sha256: str
    model: str = MODEL
    model_revision: str = REVISION
    recipe: str = RECIPE


@dataclass(frozen=True)
class CaptionAttempt:
    target: Target
    status: str
    text: str | None
    error_code: str | None


def attempt(
    target: Target,
    generate: Callable[[], str],
    previous: CaptionAttempt | None = None,
    *,
    retry_failed: bool = False,
) -> CaptionAttempt:
    """Réutilise le résultat de cette révision. Une reprise explicite cible son seul échec."""
    if previous is not None and previous.target == target:
        if previous.status == "generated" or not retry_failed:
            return previous
    try:
        text = generate().strip()
    except Exception:
        return CaptionAttempt(target, "failed", None, "CAPTION_GENERATION_FAILED")
    if not text:
        return CaptionAttempt(target, "failed", None, "CAPTION_EMPTY")
    return CaptionAttempt(target, "generated", text, None)


def evaluate(*, english_instruction: bool = False) -> dict:
    import resource

    import torch
    import transformers
    from PIL import Image
    from transformers import AutoModelForImageTextToText, AutoProcessor

    clock = time.perf_counter
    device = torch.device("cuda:0")
    directory = Path("SmolVLM-256M-Instruct")
    with (directory / "model.safetensors").open("rb") as weights:
        if hashlib.file_digest(weights, "sha256").hexdigest() != MODEL_SHA256:
            raise ValueError("Empreinte du poids inattendue.")
    start = clock()
    processor = AutoProcessor.from_pretrained(
        directory, local_files_only=True, trust_remote_code=False
    )
    model = (
        AutoModelForImageTextToText.from_pretrained(
            directory,
            dtype=torch.float16,
            attn_implementation="sdpa",
            local_files_only=True,
            trust_remote_code=False,
            use_safetensors=True,
        )
        .to(device)
        .eval()
    )
    instruction = (
        (
            "Write one short caption in French for this photo. Name the visible subject and one detail. "
            "Answer in French only."
        )
        if english_instruction
        else PROMPT
    )
    recipe = (
        "en-instruction-fr-single512-fp16-greedy48" if english_instruction else RECIPE
    )
    messages = [
        {
            "role": "user",
            "content": [{"type": "image"}, {"type": "text", "text": instruction}],
        }
    ]
    prompt = processor.apply_chat_template(messages, add_generation_prompt=True)
    torch.cuda.synchronize()
    load_seconds = clock() - start

    def generate(path: Path, expected_hash: str) -> str:
        encoded = path.read_bytes()
        if hashlib.sha256(encoded).hexdigest() != expected_hash:
            raise ValueError("Copie de qualification inattendue.")
        with Image.open(io.BytesIO(encoded)) as image:
            inputs = processor(
                text=prompt,
                images=[image.convert("RGB")],
                return_tensors="pt",
                images_kwargs={
                    "do_image_splitting": False,
                    "size": {"longest_edge": 512},
                },
            ).to(device, dtype=torch.float16)
        with torch.inference_mode():
            sequence = model.generate(
                **inputs, max_new_tokens=48, do_sample=False, num_beams=1
            )
        return processor.batch_decode(
            sequence[:, inputs.input_ids.shape[1] :], skip_special_tokens=True
        )[0]

    rows = []
    torch.cuda.reset_peak_memory_stats()
    for name, (content_hash, category, details) in SAMPLES.items():
        start = clock()
        target = Target(name, 1, content_hash, recipe=recipe)
        prepared = clock()
        baseline = f"On voit {category}."
        baseline_us = (clock() - prepared) * 1_000_000
        result = attempt(target, lambda: generate(Path("samples") / name, content_hash))
        torch.cuda.synchronize()
        rows.append(
            {
                **asdict(result),
                "baseline": baseline,
                "details": details,
                "elapsed_s": round(clock() - start, 6),
                "baseline_format_us": round(baseline_us, 2),
            }
        )
    return {
        "gpu": torch.cuda.get_device_name(device),
        "torch": torch.__version__,
        "transformers": transformers.__version__,
        "prompt": instruction,
        "model_sha256": MODEL_SHA256,
        "load_s": round(load_seconds, 4),
        "peak_cuda_allocated_mib": round(torch.cuda.max_memory_allocated() / 2**20, 1),
        "peak_cuda_reserved_mib": round(torch.cuda.max_memory_reserved() / 2**20, 1),
        "peak_process_rss_mib": round(
            resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024, 1
        ),
        "photos": rows,
    }


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--english-instruction", action="store_true")
    args = parser.parse_args()
    print(
        json.dumps(
            evaluate(english_instruction=args.english_instruction),
            ensure_ascii=False,
            indent=2,
        )
    )
