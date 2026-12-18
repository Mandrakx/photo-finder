# ADR-0025 — Décrire les photos localement et indexer les descriptions

**Statut** — Superseded · Remplacé le 18 décembre 2026 par [ADR-0031](0031-visual-tags-captions.md).

## Contexte

[ADR-0007](0007-semantic-search.md) relevait le coût des légendes systématiques. La priorité du 16 décembre 2026 exige une phrase consultable et recherchable pour chaque photo analysable. Les vecteurs de similarité et les catégories d’[ADR-0009](0009-object-detection.md) ne fournissent pas cette phrase.

## Décision proposée

Traiter les aperçus orientés en arrière-plan sur le poste, après publication des métadonnées. Évaluer un modèle de description en français sur des images annotées. Conserver séparément le texte généré, la version du modèle et la révision analysée. Une correction humaine remplace le texte automatique dans la recherche et survit aux réanalyses. Un rejet retire la suggestion de l’index. Les mots-clés proviennent des classifications ou de la saisie explicite. Une mention dans une phrase ne crée aucun tag.

Publier les textes actifs dans FTS5 avec la fiche. Une panne laisse les autres champs consultables. Réutiliser les résultats valides par contenu et version. Appliquer [ADR-0020](0020-original-files-immutability.md) à chaque étape.

## Validation et réexamen

Comparer à une phrase construite à partir des catégories. Mesurer la couverture, les détails inventés, les omissions, la mémoire et le temps additionnel sur SSD et NAS. Vérifier la licence, le fonctionnement hors ligne et la cible de 60 000 photos en 12 heures avant adoption. Si le coût dépasse la cible, documenter l’écart et réexaminer le modèle.

[Tâches du plan](../action-plan/implementation-plan.md) — OBJ-008, INT-015, QA-003.

## Essais du 16 décembre 2026

Écarter SmolVLM-256M-Instruct pour la production de phrases françaises. Sur sept copies isolées, deux consignes différentes donnent chacune zéro phrase française fidèle. Les sorties brutes restent disponibles pour comparer d’autres candidats. [Rapport, référence par catégories et mesures](../../worker/captions/qualification.md)

Écarter également Qwen2-VL-2B-Instruct pour ce parcours. Les sept sujets sont reconnaissables en français, mais seules deux phrases sur sept sont utilisables sans correction pour chaque consigne. Les descriptions seules demanderaient 24,1 à 24,4 heures pour 60 000 photos sur la RTX 3090 évaluée. La description automatique reste absente en attendant un candidat plus rapide et plus fidèle. [Rapport Qwen2-VL](../../worker/captions/qualification-qwen.md)
