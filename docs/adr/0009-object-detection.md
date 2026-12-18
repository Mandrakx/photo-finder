# ADR-0009 — Localiser les objets et classer les scènes

**Statut** — Proposed

[OBJ-001](../action-plan/implementation-plan.md#obj-001) consigne le choix local de RT-DETR. [ADR-0031](0031-visual-tags-captions.md) précise la publication des tags et les critères de réexamen des scènes.

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Une scène globale et les objets visibles exigent des sorties distinctes. Le vocabulaire du détecteur reste limité.

## Décision

Évaluer RT-DETR pour produire des catégories, des zones dans l’image orientée et des scores. Conserver des identifiants de catégories stables et des libellés français séparés. Compléter les scènes et concepts ouverts par SigLIP 2. Séparer suggestions automatiques et mots-clés saisis.

## Options écartées

La classification globale seule ne situe pas plusieurs objets. Des légendes libres sont plus difficiles à filtrer par catégorie.

## Conséquences

Les catégories absentes du détecteur peuvent rester accessibles via la recherche sémantique. Conserver la version du modèle et les rejets manuels pour éviter de réintroduire les mêmes erreurs.

## Validation et réexamen

Évaluer précision, objets manqués et débit par lot sur des scènes variées. Vérifier les droits de redistribution avant de retenir les poids.

Le 16 décembre 2026, RT-DETR R50-vd (Apache-2.0) a retrouvé les huit instances annotées sur huit vues de qualification. Le lot de quatre a atteint 40,92 images/s sur RTX 3090 dans un environnement WSL2 hors ligne. Le corpus comprend cinq classes, deux témoins négatifs et un montage qui répète le même chat. L’adoption reste proposée en attendant des cas plus difficiles et l’inférence sous LPAC Windows, où l’import de PyTorch a échoué avec WinError 10013. [Mesures et protocole](../../worker/objects/qualification-rt-detr.md)

Le 17 décembre 2026, OBJ-005-A valide le calcul multilibellé et l’abstention sur les vecteurs SigLIP 2 du worker Windows. Le premier seuil global (0,06) produit quatre faux positifs et une omission sur neuf vues indépendantes. Deux des quatre témoins sans scène reçoivent un libellé. Ce seuil est écarté pour l’activation locale. Une nouvelle calibration et une validation indépendante couvrant les huit catégories doivent précéder le raccordement. [Recette et résultats](../../worker/semantic/evaluation.md#obj-005-a--libellés-de-scène-et-abstention)

OBJ-005-C écarte l’activation locale des seuils ajustés par catégorie sur les scores de l’essai OBJ-005-B. Le passage de un à cinq faux positifs par rapport au seuil 0,08 s’accompagne de trois témoins étiquetés sur cinq. Le panorama rocheux déclenche toujours « plage ». Comparer de nouvelles formulations sur la calibration et éprouver le candidat figé sur un lot inédit avant d’autoriser la publication des scènes. [Comparaison](../../worker/semantic/evaluation.md#obj-005-c--décision-sur-les-seuils-par-catégorie)

[Tâches du plan](../action-plan/implementation-plan.md) — OBJ-001, OBJ-002, OBJ-005, AI-006.
