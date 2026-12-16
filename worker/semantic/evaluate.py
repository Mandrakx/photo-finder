"""SRC-001. Évaluation hors ligne sur sept copies publiques et trois scènes dessinées."""

import hashlib
import json
import math
import platform
import re
import resource
import statistics
import time
import unicodedata
from collections import Counter
from pathlib import Path

import PIL
import torch
import torch.nn.functional as F
import transformers
from PIL import Image, ImageDraw, ImageOps
from transformers import AutoModel, AutoProcessor


MODEL = Path("siglip2-base-patch16-224")
SAMPLES = Path("samples")
REVISION = "75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2"
WEIGHT_SHA256 = "612923381c76ec5a9bed335d1c48827e3f2e506ac31b044b63b2031fadee6a0b"
FILES = [
    "astronaut.png",
    "camera.png",
    "chelsea.png",
    "coffee.png",
    "horse.png",
    "coins.png",
    "rocket.jpg",
]

# Chaque entrée fixe les tags consultables par la référence lexicale et deux
# requêtes françaises jugées pertinentes pour cette seule famille avant le calcul.
CASES = {
    "astronaut": (
        "astronaute casque combinaison spatiale",
        "portrait d’une astronaute",
        "une femme en tenue pour aller dans l’espace",
    ),
    "camera": (
        "photographe appareil trépied",
        "un photographe avec son appareil",
        "une personne qui s’apprête à prendre une photo",
    ),
    "chelsea": (
        "chat fourrure moustaches",
        "le visage d’un chat",
        "un félin aux yeux clairs vu de près",
    ),
    "coffee": (
        "café tasse soucoupe",
        "une tasse de café",
        "une boisson brune servie dans de la porcelaine",
    ),
    "horse": (
        "cheval silhouette profil",
        "la silhouette d’un cheval",
        "un équidé vu de côté",
    ),
    "coins": (
        "pièces monnaie métal",
        "des pièces de monnaie",
        "des disques métalliques qui servent à payer",
    ),
    "rocket": (
        "fusée pas de tir ciel",
        "une fusée sur son pas de tir",
        "un lanceur spatial debout sur une plateforme",
    ),
    "beach-sunset": (
        "plage coucher soleil mer",
        "plage au coucher du soleil",
        "le disque orangé descend sur le rivage",
    ),
    "beach-day": (
        "plage ciel bleu mer jour",
        "une plage de jour sous un ciel bleu",
        "du sable au bord de l’eau en pleine journée",
    ),
    "mountain-sunset": (
        "montagne coucher soleil sommets",
        "le soleil se couche derrière la montagne",
        "des pics rocheux se détachent dans le crépuscule",
    ),
}
STOP = set(
    "a au aux avec ce cet cette d dans de des du en et la le les l qui qu que s se son sur un une".split()
)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def landscape(name):
    """Témoins de composition avec deux contre-exemples pour la plage au crépuscule."""
    day = name == "beach-day"
    image = Image.new("RGB", (352, 240))
    draw = ImageDraw.Draw(image)
    top, bottom = (
        ((44, 141, 222), (183, 231, 251)) if day else ((69, 50, 106), (255, 156, 77))
    )
    for y in range(148):
        draw.line(
            (0, y, 351, y),
            fill=tuple(round(a + (b - a) * y / 147) for a, b in zip(top, bottom)),
        )
    sun_y = 32 if day else 138
    draw.ellipse((222, sun_y - 19, 260, sun_y + 19), fill=(255, 239, 156))
    if name == "mountain-sunset":
        draw.polygon(
            [
                (0, 130),
                (55, 81),
                (99, 121),
                (167, 50),
                (225, 133),
                (296, 83),
                (352, 132),
                (352, 240),
                (0, 240),
            ],
            fill=(77, 65, 85),
        )
        draw.polygon(
            [
                (0, 147),
                (71, 163),
                (145, 128),
                (204, 158),
                (286, 115),
                (352, 144),
                (352, 240),
                (0, 240),
            ],
            fill=(48, 49, 64),
        )
    else:
        draw.rectangle(
            (0, 147, 352, 240), fill=(45, 154, 183) if day else (101, 100, 133)
        )
        draw.polygon(
            [(0, 162), (87, 181), (191, 194), (352, 213), (352, 240), (0, 240)],
            fill=(227, 197, 138) if day else (166, 126, 111),
        )
        draw.line(
            [(0, 162), (87, 181), (191, 194), (352, 213)], fill=(244, 224, 192), width=3
        )
    return image


def corpus():
    bases = {}
    for filename in FILES:
        with Image.open(SAMPLES / filename) as source:
            bases[Path(filename).stem] = source.convert("RGB")
    for name in CASES.keys() - bases.keys():
        bases[name] = landscape(name)
    images = {}
    for name in sorted(bases):
        im = bases[name]
        dx, dy = im.width // 12, im.height // 12
        for variant, view in [
            ("base", im),
            ("mirror", ImageOps.mirror(im)),
            ("crop", im.crop((dx, dy, im.width - dx, im.height - dy))),
        ]:
            images[f"{name}/{variant}"] = view
    return images


def tokens(text):
    folded = unicodedata.normalize("NFKD", text.lower())
    words = re.findall(
        "[a-z]+", "".join(c for c in folded if not unicodedata.combining(c))
    )
    return [word for word in words if word not in STOP]


def lexical(query, ids, missing_tags=None):
    """BM25. Aucun résultat de score nul. Les documents ex aequo suivent leur ID."""
    documents = [
        tokens(CASES[i.split("/")[0]][0]) if i.split("/")[0] != missing_tags else []
        for i in ids
    ]
    df = Counter(term for doc in documents for term in set(doc))
    length = statistics.mean(map(len, documents))
    ranked = []
    for image_id, doc in zip(ids, documents):
        score = 0.0
        for term in set(tokens(query)):
            freq = doc.count(term)
            if freq:
                idf = math.log1p((len(ids) - df[term] + 0.5) / (df[term] + 0.5))
                score += (
                    idf * freq * 2.2 / (freq + 1.2 * (0.25 + 0.75 * len(doc) / length))
                )
        if score:
            ranked.append((image_id, score))
    return [key for key, _ in sorted(ranked, key=lambda x: (-x[1], x[0]))]


def metrics(ranking, target, positives=3):
    ranks = [
        rank for rank, key in enumerate(ranking, start=1) if key.split("/")[0] == target
    ]
    hits = sum(rank <= 10 for rank in ranks)
    return {
        "first_rank": ranks[0] if ranks else None,
        "p1": int(1 in ranks),
        "p10": hits / 10,
        "recall10": hits / positives,
        "rr": 1 / ranks[0] if ranks else 0,
    }


def aggregate(rows, method):
    return {
        key: round(statistics.mean(row[method][key] for row in rows), 4)
        for key in ["p1", "p10", "recall10", "rr"]
    }


def measure(call, values):
    durations = []
    for value in values:
        torch.cuda.synchronize()
        then = time.perf_counter()
        call(value)
        torch.cuda.synchronize()
        durations.append(time.perf_counter() - then)
    durations.sort()
    return {
        "calls": len(durations),
        "elapsed_s": sum(durations),
        "median_ms": 1000 * statistics.median(durations),
        "p95_ms": 1000 * durations[math.ceil(0.95 * len(durations)) - 1],
    }


@torch.inference_mode()
def evaluate():
    inventory = {p.name: digest(p) for p in sorted(MODEL.iterdir()) if p.is_file()}
    if inventory["model.safetensors"] != WEIGHT_SHA256:
        raise ValueError("Empreinte des poids inattendue.")
    sample_hashes = {name: digest(SAMPLES / name) for name in FILES}
    images = corpus()
    ids = list(images)
    views = list(images.values())
    queries = [
        (target, style, phrase)
        for target, (_, direct, other) in CASES.items()
        for style, phrase in [("directe", direct), ("reformulée", other)]
    ]

    torch.backends.cuda.matmul.allow_tf32 = False
    torch.backends.cudnn.allow_tf32 = False
    torch.cuda.reset_peak_memory_stats()
    then = time.perf_counter()
    processor = AutoProcessor.from_pretrained(
        MODEL, use_fast=False, local_files_only=True, trust_remote_code=False
    )
    model = (
        AutoModel.from_pretrained(
            MODEL,
            local_files_only=True,
            trust_remote_code=False,
            use_safetensors=True,
            dtype=torch.float32,
        )
        .eval()
        .to("cuda")
    )
    torch.cuda.synchronize()
    load_s = time.perf_counter() - then

    def encode_images(batch):
        values = processor.image_processor(images=batch, return_tensors="pt").to("cuda")
        return F.normalize(model.get_image_features(**values), dim=-1)

    def encode_text(batch):
        values = processor.tokenizer(
            batch,
            padding="max_length",
            max_length=64,
            truncation=True,
            return_tensors="pt",
        ).to("cuda")
        return F.normalize(model.get_text_features(**values), dim=-1)

    vectors = torch.cat(
        [encode_images(views[i : i + 4]) for i in range(0, len(views), 4)]
    )
    phrases = [phrase for _, _, phrase in queries]
    text_vectors = encode_text(phrases)
    scores = (text_vectors @ vectors.T).cpu()
    if not scores.isfinite().all() or vectors.shape[1] != text_vectors.shape[1]:
        raise ValueError("Espace vectoriel incompatible.")
    rows = []
    for idx, (target, style, phrase) in enumerate(queries):
        semantic = sorted(
            ids, key=lambda key: (-scores[idx, ids.index(key)].item(), key)
        )
        baseline = lexical(phrase, ids)
        base_only = [key for key in semantic if key.endswith("/base")]
        base_lex = lexical(phrase, [key for key in ids if key.endswith("/base")])
        rows.append(
            {
                "query": phrase,
                "style": style,
                "target": target,
                "cosine": metrics(semantic, target),
                "bm25": metrics(baseline, target),
                "base_top1": {
                    "cosine": base_only[0],
                    "bm25": base_lex[0] if base_lex else None,
                },
                "cosine_top10": [
                    [key, round(scores[idx, ids.index(key)].item(), 6)]
                    for key in semantic[:10]
                ],
                "bm25_top10": baseline[:10],
            }
        )

    perf = {}
    for batch_size in (1, 4):
        batches = [views[i : i + batch_size] for i in range(0, len(views), batch_size)]
        encode_images(batches[0])
        result = measure(encode_images, batches * 3)
        result["images_per_second"] = 3 * len(views) / result["elapsed_s"]
        perf[str(batch_size)] = result

    def search(phrase):
        return torch.topk(encode_text([phrase]) @ vectors.T, 10).indices.cpu()

    search(phrases[0])
    perf["text_search"] = measure(search, phrases * 5)
    without = lexical(CASES["beach-sunset"][1], ids, missing_tags="beach-sunset")
    return {
        "model": "google/siglip2-base-patch16-224",
        "revision": REVISION,
        "weight_bytes": (MODEL / "model.safetensors").stat().st_size,
        "model_sha256": inventory,
        "samples_sha256": sample_hashes,
        "gpu": torch.cuda.get_device_name(),
        "device_bytes": torch.cuda.get_device_properties(0).total_memory,
        "python": platform.python_version(),
        "torch": torch.__version__,
        "cuda": torch.version.cuda,
        "transformers": transformers.__version__,
        "pillow": PIL.__version__,
        "image_vectors": len(vectors),
        "dimension": vectors.shape[1],
        "queries": len(rows),
        "summary": {
            group: {
                m: aggregate(
                    [r for r in rows if group == "toutes" or r["style"] == group], m
                )
                for m in ["cosine", "bm25"]
            }
            for group in ["toutes", "directe", "reformulée"]
        },
        "no_beach_sunset_tags": {
            "lexical": metrics(without, "beach-sunset"),
            "top10": without[:10],
        },
        "rankings": rows,
        "performance": perf,
        "load_s": load_s,
        "peak_cuda_allocated_bytes": torch.cuda.max_memory_allocated(),
        "peak_cuda_reserved_bytes": torch.cuda.max_memory_reserved(),
        "peak_process_rss_bytes": 1024
        * resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,
    }


if __name__ == "__main__":
    print(json.dumps(evaluate(), ensure_ascii=False, allow_nan=False, indent=2))
