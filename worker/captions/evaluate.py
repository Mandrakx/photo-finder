"""Qualification hors ligne de modèles de description sur sept copies isolées, sans publication."""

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

QWEN = "Qwen/Qwen2-VL-2B-Instruct"
QWEN_REVISION = "1860c46f12b7449d0f5b426a7474ab715342bc65"
QWEN_RECIPE = "fr-1-max262144px-fp16-sdpa-greedy48"
QWEN_CONCISE = (
    "Écris une seule phrase en français de huit à douze mots. "
    "Nomme le sujet principal et un détail visuel évident. "
    "Évite toute supposition sur la marque, le matériau, l’époque ou le lieu."
)
QWEN_SHARDS = {
    "model-00001-of-00002.safetensors": "994ac2b03f97de8bc647d0fe5eba2e4b632b3e28dc03574c29bdfc36cf47e1b9",
    "model-00002-of-00002.safetensors": "92540d8353c8d226a589a3b179bdb33851c970ee2cc2ac7ba035f79425e7b833",
}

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


class LocalCaptioner:
    """Adaptateur local de qualification. La génération prend uniquement des pixels RGB."""

    def __init__(
        self, directory: Path, model_id: str, instruction: str, max_new_tokens: int = 48
    ):
        import torch
        from transformers import AutoModelForImageTextToText, AutoProcessor

        if model_id not in {MODEL, QWEN}:
            raise ValueError("Modèle de description inconnu.")
        if not 1 <= max_new_tokens <= 48:
            raise ValueError("Limite de génération hors budget.")
        self.max_new_tokens = max_new_tokens
        self.device = torch.device("cuda:0")
        is_qwen = model_id == QWEN
        self.weights = QWEN_SHARDS if is_qwen else {"model.safetensors": MODEL_SHA256}
        for filename, sha256 in self.weights.items():
            with (directory / filename).open("rb") as weights:
                if hashlib.file_digest(weights, "sha256").hexdigest() != sha256:
                    raise ValueError("Empreinte du poids inattendue.")
        start = time.perf_counter()
        self.qwen_image_processor = None
        if is_qwen:
            # Charger les deux composants nécessaires aux images fixes. Le processeur
            # multimodal global charge aussi AutoVideoProcessor et exige torchvision.
            from transformers import AutoTokenizer, Qwen2VLImageProcessor

            self.qwen_image_processor = Qwen2VLImageProcessor.from_pretrained(
                directory, local_files_only=True, min_pixels=3136, max_pixels=512 * 512
            )
            self.processor = AutoTokenizer.from_pretrained(
                directory, local_files_only=True, trust_remote_code=False
            )
            template = json.loads((directory / "chat_template.json").read_text())[
                "chat_template"
            ]
            template_kwargs = {"chat_template": template}
        else:
            self.processor = AutoProcessor.from_pretrained(
                directory, local_files_only=True, trust_remote_code=False
            )
            template_kwargs = {}
        self.model = (
            AutoModelForImageTextToText.from_pretrained(
                directory,
                dtype=torch.float16,
                attn_implementation="sdpa",
                local_files_only=True,
                trust_remote_code=False,
                use_safetensors=True,
            )
            .to(self.device)
            .eval()
        )
        messages = [
            {
                "role": "user",
                "content": [{"type": "image"}, {"type": "text", "text": instruction}],
            }
        ]
        self.prompt = self.processor.apply_chat_template(
            messages, add_generation_prompt=True, tokenize=False, **template_kwargs
        )
        torch.cuda.synchronize()
        self.load_seconds = time.perf_counter() - start

    def generate(self, image) -> tuple[str, int, bool]:
        """Texte brut, nombre de tokens nouveaux et troncature sans fin de phrase du modèle."""
        import torch

        if self.qwen_image_processor is None:
            inputs = self.processor(
                text=self.prompt,
                images=[image],
                return_tensors="pt",
                images_kwargs={
                    "do_image_splitting": False,
                    "size": {"longest_edge": 512},
                },
            )
        else:
            # Une photo, une grille. Même nombre de jetons visuels que
            # Qwen2VLProcessor pour les tuiles fusionnées de cette grille.
            from transformers.feature_extraction_utils import BatchFeature

            vision = self.qwen_image_processor(images=[image], return_tensors="pt")
            count = (
                int(vision.image_grid_thw[0].prod())
                // self.qwen_image_processor.merge_size**2
            )
            token = "<|image_pad|>"
            if self.prompt.count(token) != 1 or count <= 0:
                raise ValueError("Grille de l'image incompatible.")
            text = self.processor(
                self.prompt.replace(token, token * count), return_tensors="pt"
            )
            token_id = self.processor.convert_tokens_to_ids(token)
            if int((text.input_ids == token_id).sum()) != count:
                raise ValueError("Nombre de jetons visuels incompatible.")
            inputs = BatchFeature(data={**text, **vision})
        inputs = inputs.to(self.device, dtype=torch.float16)
        with torch.inference_mode():
            sequence = self.model.generate(
                **inputs,
                max_new_tokens=self.max_new_tokens,
                do_sample=False,
                num_beams=1,
            )
        new_tokens = sequence[:, inputs.input_ids.shape[1] :]
        text = self.processor.batch_decode(new_tokens, skip_special_tokens=True)[0]
        size = new_tokens.shape[1]
        eos = self.model.generation_config.eos_token_id
        stop_tokens = eos if isinstance(eos, list) else [eos]
        truncated = (
            size == self.max_new_tokens and int(new_tokens[0, -1]) not in stop_tokens
        )
        return text, size, truncated


def evaluate(
    *, english_instruction: bool = False, qwen: bool = False, concise: bool = False
) -> dict:
    import resource

    import torch
    import transformers
    from PIL import Image

    clock = time.perf_counter
    device = torch.device("cuda:0")
    instruction = (
        (
            "Write one short caption in French for this photo. Name the visible subject and one detail. "
            "Answer in French only."
        )
        if english_instruction
        else PROMPT
    )
    model_id = QWEN if qwen else MODEL
    revision = QWEN_REVISION if qwen else REVISION
    recipe = QWEN_RECIPE if qwen else RECIPE
    if english_instruction:
        recipe = (
            "en-instruction-" + QWEN_RECIPE
            if qwen
            else "en-instruction-fr-single512-fp16-greedy48"
        )
    max_new_tokens = 48
    if concise:
        if not qwen or english_instruction:
            raise ValueError(
                "La consigne courte correspond à la seconde qualification Qwen."
            )
        instruction = QWEN_CONCISE
        max_new_tokens = 32
        recipe = "fr-concise-max262144px-fp16-sdpa-greedy32"
    captioner = LocalCaptioner(
        Path(model_id.split("/")[1]), model_id, instruction, max_new_tokens
    )

    def generate(target: Target, metrics: dict) -> str:
        encoded = (Path("samples") / target.photo_id).read_bytes()
        if hashlib.sha256(encoded).hexdigest() != target.content_sha256:
            raise ValueError("Copie de qualification inattendue.")
        with Image.open(io.BytesIO(encoded)) as image:
            text, tokens, truncated = captioner.generate(image.convert("RGB"))
        metrics["new_tokens"] = tokens
        metrics["truncated"] = truncated
        return text

    rows = []
    torch.cuda.reset_peak_memory_stats()
    for name, (content_hash, category, details) in SAMPLES.items():
        start = clock()
        target = Target(name, 1, content_hash, model_id, revision, recipe)
        prepared = clock()
        baseline = f"On voit {category}."
        baseline_us = (clock() - prepared) * 1_000_000
        metrics = {}
        result = attempt(target, lambda: generate(target, metrics))
        torch.cuda.synchronize()
        rows.append(
            {
                **asdict(result),
                **metrics,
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
        **(
            {"weights_sha256": captioner.weights}
            if qwen
            else {"model_sha256": MODEL_SHA256}
        ),
        "load_s": round(captioner.load_seconds, 4),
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
    parser.add_argument("--qwen", action="store_true")
    parser.add_argument("--concise", action="store_true")
    args = parser.parse_args()
    print(
        json.dumps(
            evaluate(
                english_instruction=args.english_instruction,
                qwen=args.qwen,
                concise=args.concise,
            ),
            ensure_ascii=False,
            indent=2,
        )
    )
