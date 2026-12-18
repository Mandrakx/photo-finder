# ADR-0007 — Aligner les images et les requêtes françaises

**Statut** — Proposed

Le choix local de SigLIP 2 est consigné dans [SRC-001](../action-plan/implementation-plan.md#src-001). Le déploiement Windows et le classement suivent [ADR-0029](0029-persistent-visual-inference.md) et [ADR-0030](0030-hybrid-photo-search.md).

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Une description comme « un chien sur une plage » doit retrouver des images sans annotation préalable.

## Décision

Évaluer SigLIP 2 Base, variante patch 16 à 224 pixels, pour encoder les images et les phrases dans un espace commun. Versionner ensemble poids, normalisation, traitement des images et tokenizer. Encoder une seule fois chaque révision d’image, puis encoder le texte restant après extraction des filtres.

## Options écartées

Une recherche par étiquettes seules ne couvre pas les relations entre concepts. La génération systématique de légendes ajoute une étape d’inférence par photo.

## Conséquences

Une similarité n’est pas une preuve d’identité ou de lieu. Les scores servent à ordonner les candidats compatibles. Un changement d’espace impose de recalculer les deux types de vecteurs.

## Validation et réexamen

Comparer le classement sur des requêtes en français annotées avec une référence lexicale. Documenter les échecs, la latence, les licences et le coût mémoire avant adoption.

Le 16 décembre 2026, sur trente vues issues de dix scènes, SigLIP 2 a placé une vue pertinente en tête pour vingt requêtes françaises sur vingt (BM25 : dix). Le résultat inclut une plage sans tag. La recherche sur les trente vecteurs a pris 17,38 ms au P95 sur RTX 3090 et le pic GPU alloué était de 1,45 Gio. Conserver cette variante Apache-2.0 comme candidate. Qualifier son runtime Windows avant l’adoption. [Rapport et limites](../../worker/semantic/evaluation.md)

[Tâches du plan](../action-plan/implementation-plan.md) — SRC-001, SRC-002, SRC-003, QA-006.
