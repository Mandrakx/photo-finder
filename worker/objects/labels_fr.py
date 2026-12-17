"""OBJ-004 : libellés français des 80 catégories du détecteur RT-DETR (ordre COCO « darknet »).

L'identifiant stable est class_id (ou le slug anglais). Le libellé français n'est jamais une clé :
il peut être corrigé sans changer l'identifiant. Les libellés sont au singulier, en minuscules.
"""

# (slug anglais tel que fourni par id2label, libellé français) ; la position est le class_id.
_CATEGORIES = (
    ("person", "personne"), ("bicycle", "vélo"), ("car", "voiture"), ("motorbike", "moto"),
    ("aeroplane", "avion"), ("bus", "bus"), ("train", "train"), ("truck", "camion"),
    ("boat", "bateau"), ("traffic light", "feu de circulation"), ("fire hydrant", "bouche d'incendie"),
    ("stop sign", "panneau stop"), ("parking meter", "parcmètre"), ("bench", "banc"),
    ("bird", "oiseau"), ("cat", "chat"), ("dog", "chien"), ("horse", "cheval"),
    ("sheep", "mouton"), ("cow", "vache"), ("elephant", "éléphant"), ("bear", "ours"),
    ("zebra", "zèbre"), ("giraffe", "girafe"), ("backpack", "sac à dos"), ("umbrella", "parapluie"),
    ("handbag", "sac à main"), ("tie", "cravate"), ("suitcase", "valise"), ("frisbee", "frisbee"),
    ("skis", "ski"), ("snowboard", "snowboard"), ("sports ball", "ballon"), ("kite", "cerf-volant"),
    ("baseball bat", "batte de baseball"), ("baseball glove", "gant de baseball"),
    ("skateboard", "skateboard"), ("surfboard", "planche de surf"),
    ("tennis racket", "raquette de tennis"), ("bottle", "bouteille"), ("wine glass", "verre à vin"),
    ("cup", "tasse"), ("fork", "fourchette"), ("knife", "couteau"), ("spoon", "cuillère"),
    ("bowl", "bol"), ("banana", "banane"), ("apple", "pomme"), ("sandwich", "sandwich"),
    ("orange", "orange"), ("broccoli", "brocoli"), ("carrot", "carotte"), ("hot dog", "hot-dog"),
    ("pizza", "pizza"), ("donut", "beignet"), ("cake", "gâteau"), ("chair", "chaise"),
    ("sofa", "canapé"), ("pottedplant", "plante en pot"), ("bed", "lit"),
    ("diningtable", "table à manger"), ("toilet", "toilettes"), ("tvmonitor", "télévision"),
    ("laptop", "ordinateur portable"), ("mouse", "souris"), ("remote", "télécommande"),
    ("keyboard", "clavier"), ("cell phone", "téléphone portable"), ("microwave", "micro-ondes"),
    ("oven", "four"), ("toaster", "grille-pain"), ("sink", "évier"), ("refrigerator", "réfrigérateur"),
    ("book", "livre"), ("clock", "horloge"), ("vase", "vase"), ("scissors", "ciseaux"),
    ("teddy bear", "ours en peluche"), ("hair drier", "sèche-cheveux"), ("toothbrush", "brosse à dents"),
)

SLUGS = tuple(s for s, _ in _CATEGORIES)  # index = class_id
LABELS_FR = {i: fr for i, (_, fr) in enumerate(_CATEGORIES)}  # clé stable : class_id
SLUG_TO_ID = {s: i for i, s in enumerate(SLUGS)}


def label_fr(class_id, labels=LABELS_FR):
    """Libellé français d'un class_id ; KeyError si l'identifiant est inconnu."""
    return labels[int(class_id)]


def check_labels(labels=LABELS_FR, slugs=SLUGS):
    """Retourne la liste des anomalies (vide si la table est complète et propre)."""
    errors = []
    if sorted(labels) != list(range(80)) or len(slugs) != 80 or len(set(slugs)) != 80:
        errors.append("la table doit couvrir exactement les class_id 0 à 79, slugs uniques")
    seen = {}
    for i, fr in labels.items():
        if not isinstance(fr, str) or not fr.strip() or fr != fr.strip() or fr != fr.lower():
            errors.append(f"{i}: libellé vide, avec espaces superflus ou non minuscule")
            continue
        if fr in seen:
            errors.append(f"{i}: doublon avec {seen[fr]}")
        seen[fr] = i
        if "e\u0301" in fr or any(c in fr for c in "\u0300\u0301\u0302\u0308\u0327"):
            errors.append(f"{i}: accent non normalisé (NFC attendu)")
        if fr.endswith(("s", "x")) and fr not in _FINALE_S:
            errors.append(f"{i}: pluriel inattendu")
    return errors


# Libellés en s/x admis : singuliers (bus, ours, souris, sac à dos...) ou pluriels d'usage (ciseaux, toilettes).
_FINALE_S = {"bus", "ours", "sac à dos", "raquette de tennis", "toilettes", "souris", "micro-ondes",
             "ciseaux", "sèche-cheveux", "brosse à dents"}
