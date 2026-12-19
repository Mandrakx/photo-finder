"""Évaluer une recherche SFace 1:N sur deux partitions annotées d'une même version du modèle."""

import argparse
import json
from pathlib import Path

import numpy as np


def rank_identities(rows):
    references = {}
    queries = []
    for row in rows:
        person = row["person"]
        if row.get("detection") == "missed":
            if row["role"] != "query" or "embedding" in row:
                raise ValueError("Seule une requête sans empreinte peut manquer de détection")
            queries.append((person, None))
            continue
        vector = np.asarray(row["embedding"], dtype=np.float64)
        if vector.shape != (128,) or not np.isfinite(vector).all() or not np.linalg.norm(vector):
            raise ValueError("Empreinte SFace invalide")
        vector = vector / np.linalg.norm(vector)
        if row["role"] == "reference":
            references.setdefault(person, []).append(vector)
        elif row["role"] == "query":
            queries.append((person, vector))
        else:
            raise ValueError("Rôle inconnu")
    if len(references) < 2:
        raise ValueError("Deux identités de référence sont nécessaires")
    for person, vector in queries:
        if vector is None:
            yield person, person in references, []
            continue
        scores = sorted(((max(np.dot(ref, vector) for ref in refs), identity)
                         for identity, refs in references.items()), reverse=True)
        yield person, person in references, scores


def rank(rows):
    ranked = []
    for person, known, scores in rank_identities(rows):
        if not scores:
            ranked.append((known, False, None, None))
            continue
        best, candidate = scores[0]
        ranked.append((known, person == candidate, float(best), float(best - scores[1][0])))
    if {known for known, *_ in ranked} != {False, True}:
        raise ValueError("Requêtes connues et inconnues nécessaires")
    return ranked


def counts(ranked, threshold, margin):
    known = sum(row[0] for row in ranked)
    correct = wrong = false_unknown = 0
    undetected_known = undetected_unknown = 0
    for enrolled, match, score, gap in ranked:
        if score is None:
            if enrolled:
                undetected_known += 1
            else:
                undetected_unknown += 1
            continue
        if score >= threshold and gap > 0 and gap >= margin:
            if match:
                correct += 1
            elif enrolled:
                wrong += 1
            else:
                false_unknown += 1
    return dict(known=known, unknown=len(ranked) - known, correct=correct, wrong_identity=wrong,
                undetected_known=undetected_known, undetected_unknown=undetected_unknown,
                missed_known=known - correct - wrong, proposed_unknown=false_unknown)


def calibrate(ranked):
    # Toute frontière utile conserve au moins une proposition correcte.
    positives = [(score, gap) for _, match, score, gap in ranked if match and gap > 0]
    best = None
    for threshold in sorted({s for s, _ in positives}):
        for margin in sorted({g for _, g in positives}):
            c = counts(ranked, threshold, margin)
            proposed = c["correct"] + c["wrong_identity"] + c["proposed_unknown"]
            if not proposed or 100 * c["correct"] < 98 * proposed or 100 * c["proposed_unknown"] > c["unknown"]:
                continue
            key = (c["correct"], -proposed, threshold, margin)
            if best is None or key > best:
                best = key
    if best is None:
        raise ValueError("Aucun couple seuil/marge admissible en calibration")
    return best[2:]


def evaluate(corpus):
    calibration, test = corpus["calibration"], corpus["test"]
    for field in ("person", "event"):
        if {r[field] for r in calibration} & {r[field] for r in test}:
            raise ValueError(f"Partitions non indépendantes : {field}")
    for rows in (calibration, test):
        if {r["event"] for r in rows if r["role"] == "reference"} & {r["event"] for r in rows if r["role"] == "query"}:
            raise ValueError("Événement commun aux références et aux requêtes")
    calibration_ranks = rank(calibration)
    threshold, margin = calibrate(calibration_ranks)
    return dict(threshold=threshold, margin=margin, calibration=counts(calibration_ranks, threshold, margin),
                test=counts(rank(test), threshold, margin))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("corpus", type=Path, help="JSON avec listes calibration et test (person, event, role, embedding)")
    print(json.dumps(evaluate(json.loads(parser.parse_args().corpus.read_text(encoding="utf-8"))), indent=2))
