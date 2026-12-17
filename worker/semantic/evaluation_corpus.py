"""Corpus commun aux qualifications CUDA et Windows de SRC-001."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageOps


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


def corpus(samples):
    bases = {}
    for filename in FILES:
        with Image.open(samples / filename) as source:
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
