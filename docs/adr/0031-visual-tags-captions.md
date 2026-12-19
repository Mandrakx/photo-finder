# ADR-0031 — Identifier les sujets et les scènes, puis décrire la photo en français

**Statut** — Accepted · 18 décembre 2026 · Précise [ADR-0009](0009-object-detection.md) et remplace la proposition [ADR-0025](0025-local-captions.md).

[Registre](README.md) · [Plan de recherche visuelle](../action-plan/recherche-visuelle.md) · [Protection des originaux](0020-original-files-immutability.md)

[ADR-0035](0035-scene-descriptions-in-search.md) fait du module IA de description de scène un livrable V1. La phrase issue des tags décrite dans cette décision sert de repli et de témoin de qualification.

## Contexte

RT-DETR couvre 80 catégories d’objets et conserve leurs zones. Le [premier vocabulaire de scènes](../../worker/semantic/scene_labels.py) couvre huit catégories. Sur vingt copies indépendantes, le seuil global de 0,08 a omis 12 libellés sur 19. Les seuils par classe ont donné cinq faux positifs, dont « plage » sur un panorama rocheux. Les deux réglages ont été écartés. [Évaluation OBJ-005](../../worker/semantic/evaluation.md#obj-005-b--abstention-sur-des-scènes-photographiques)

## Décision

### Objets et environnements

- Conserver les régions normalisées sur l’image orientée, les classes, scores et versions de RT-DETR R50-vd. Classer les sujets selon la confiance, la surface, la position, la répétition et la qualité de la région. Évaluer ces critères sur des sujets décentrés ou petits. Afficher en priorité les 5 à 12 tags les plus utiles lorsque disponibles, avec accès au détail. Dédupliquer par catégorie et conserver toutes les régions retenues.
- Pour chaque scène, encoder plusieurs formulations françaises, les normaliser, puis comparer leur moyenne renormalisée au vecteur de l’image. Évaluer sur la calibration des formulations concurrentes pour les confusions fréquentes. Figer les formulations, l’agrégation et les seuils avant le test indépendant. Accepter plusieurs scènes ou s’abstenir. Garder les catégories insuffisamment validées accessibles par [recherche libre](0030-hybrid-photo-search.md).
- Versionner identifiant stable, libellé, alias, parents et formulations. Partir des huit concepts existants et ajouter en premier ville, campagne, forêt, forêt tropicale avec l’alias « jungle », et lac. Inclure la montagne dès le premier essai. Étendre par familles validées vers 50 à 80 concepts, puis éventuellement 150 à 300 selon les recherches manquées. Couvrir relief, eau, végétation, habitat, architecture, saisons, météo, lumière, intérieurs, activités, événements et composition.
- Résoudre les alias vers le même identifiant. En recherche libre, étendre « forêt » à ses descendants. Dans les filtres, distinguer la catégorie exacte de l’option incluant les sous-catégories. Une scène « ville » décrit le décor. Le lieu vient du GPS ou d’une saisie. Les suggestions de lieu sans GPS attendent la [V2](../requirements/00-product/scope-v2.md).

Réutiliser les vecteurs compatibles pour modifier le vocabulaire. Invalider les scores dépendants, tags automatiques concernés et descriptions dérivées. Les décisions de l’utilisateur restent attachées à la fiche. Un changement du détecteur relance uniquement ses analyses et les sorties qui en dépendent.

### Description standard et corrections

Pour OBJ-008, produire localement une phrase courte à partir des catégories visuelles actives et suffisamment fiables. Exemple pour « chien », « montagne » et « lac » — « On voit un chien dans un paysage de montagne avec un lac. » Réserver les actions, nombres et relations spatiales aux observations qui les établissent. Les noms de personnes proviennent du parcours Personnes. En cas d’abstention, afficher la cause et permettre une saisie ou une nouvelle analyse.

Enregistrer séparément les suggestions, leur origine, la révision, la version du générateur et les décisions humaines. Une correction de la description prime sur les deux générateurs. Un rejet retire la suggestion du plein texte et demeure applicable après réanalyse. Si un tag change, recalculer la phrase standard et invalider les descriptions automatiques dépendantes. Préserver les ajouts personnels et les champs importés. Publier la fiche et ses textes actifs dans FTS5 en une transaction. Une mention dans une phrase ne crée jamais de tag. [Corrections](0014-non-destructive-annotations.md) · [Exigences](../requirements/05-object-recognition/automatic-tagging.md)

### Enrichissement sélectif

Sur demande détaillée, puis selon les résultats sur favoris ou scènes complexes en période d’inactivité, évaluer deux ou trois régions pertinentes issues d’un aperçu assez défini. Lier chaque vecteur de région à sa zone, sa révision et son modèle. Comparer les gains sur les petits sujets aux coûts de stockage et de calcul.

Évaluer d’abord Qwen2.5-VL-3B pour les descriptions enrichies. Considérer Florence-2 Large ou une variante 7B adaptée à la mémoire disponible si un échec mesuré le justifie. Contrôler notamment les actions inventées, la qualité du français, la durée et la mémoire maximale. Publier une seule description active par fiche, avec provenance, correction et rejet. En cas d’échec de l’enrichissement, conserver la description standard encore valide. Un éventuel classificateur personnel apprend sur les vecteurs et les confirmations ou rejets explicites, après validation sur un lot distinct.

## Options écartées et conséquences

Une légende générative systématique occuperait le GPU pendant le premier passage. Sur sept copies, [Qwen2-VL-2B](../../worker/captions/qualification-qwen.md) donnait deux phrases utilisables et [BLIP avec Marian](../../worker/captions/qualification-blip-marian.md) quatre. Les variantes plus récentes restent à évaluer. La phrase standard décrit moins de relations, mais permet de rechercher immédiatement les concepts validés. Un découpage uniforme de chaque image multiplierait les calculs et les vecteurs à stocker.

## Validation et réexamen

Rejouer les scènes mixtes et les témoins négatifs, mesurer précision et rappel par catégorie, taux d’abstention et coût. Tester le rejet après réanalyse, la conservation d’une correction après changement de modèle et l’effet exact sur FTS5. Qualifier séparément les enrichissements avant activation. Seuls des dérivés locaux sont traités. [OBJ-005 à OBJ-008](../action-plan/implementation-plan.md#obj-005) · [INT-015](../action-plan/implementation-plan.md#int-015) · [INT-006](../action-plan/implementation-plan.md#int-006)
