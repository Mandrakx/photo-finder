# Alternatives pour la vitesse et la pertinence de la recherche

**Statut** — Proposition, non validée. Aucune décision n’est prise. Les ADR concernés restent « Proposed » ou « Accepted » jusqu’à mesure.

[Plan](../action-plan/implementation-plan.md) · [ADR-0006](../adr/0006-vector-search.md) · [ADR-0007](../adr/0007-semantic-search.md) · [ADR-0018](../adr/0018-natural-language-search.md)

## Contexte

Le plan prévoit USearch HNSW (SRC-004), SigLIP 2 Base 224 px (SRC-001) et un worker Python pour l’encodage des requêtes. Le lot Recherche est à 0/12. Les chiffres ci-dessous sont des ordres de grandeur estimés, non mesurés sur le poste cible (RTX 3090, 60 000 photos).

## Vitesse

| Sujet | Prévu | Alternative | Pourquoi |
|---|---|---|---|
| Index vectoriel | USearch HNSW | Balayage exhaustif SIMD en Rust, vecteurs en BLOB SQLite chargés en mémoire | 60 000 × 768 dimensions ≈ 180 Mo en f32, quelques dizaines de ms au pire. Rappel exact. Supprime bascule atomique, reconstruction et dépendance. |
| Filtres et similarité | Filtrer les candidats HNSW, élargir si insuffisant | SQLite donne un ensemble d’identifiants, puis balayage exact du sous-ensemble | Traite nativement le cas « sous-ensemble rare » de REQ-SRC-004. Plus le filtre est sélectif, plus c’est rapide. |
| Encodage des requêtes | Worker Python, GPU partagé avec l’indexation | Tour texte SigLIP exportée en ONNX, exécutée en Rust sur CPU, avec cache des requêtes | Le budget de 500 ms est menacé par la contention GPU et le chargement du modèle. La recherche reste disponible si le worker est arrêté. Coût : valider la parité ONNX et PyTorch. |
| FTS5 (CAT-006) | Non précisé | `unicode61 remove_diacritics 2`, index de préfixes, jetons entre guillemets | Couvre « ete » → « Été », la saisie progressive et la ponctuation sans erreur de syntaxe. |
| Pagination | Recalcul à chaque page | Liste classée mise en cache par requête | Pages stables sans recalcul de fusion. |

HNSW reste en réserve : à adopter seulement si QA-005 (500 000 entrées) échoue en exact. Étape intermédiaire : quantification int8 puis rescoring.

## Pertinence

« Actuel » vient des ADR-0007 et ADR-0018, de REQ-SRC-002 et REQ-SRC-006, et du plan. Les gains sont des hypothèses à confirmer par mesure.

| Levier | Actuel (documenté) | Proposé | Gain attendu |
|---|---|---|---|
| Modèle image et texte | SigLIP 2 Base, patch 16, 224 px. Statut « Proposed », à évaluer en SRC-001. | Comparer aussi SigLIP 2 So400m, 384 px, dans SRC-001. La RTX 3090 le permet. | Meilleur rappel sur les requêtes détaillées (petits objets, scènes chargées). Coût : indexation plus lente, vecteurs de 1152 dimensions au lieu de 768 (environ 50 % de mémoire en plus). Ampleur inconnue tant que SRC-001 n’est pas fait. |
| Seuil de pertinence | Aucun seuil documenté. Les scores ordonnent les candidats, donc la recherche renvoie toujours des résultats. | Couper la queue sous un score minimal calibré sur le jeu annoté. | Précision@10 inchangée. Les requêtes sans bonne réponse renvoient peu ou pas de résultats au lieu de photos au hasard. |
| Texte extrait des images (OCR) | Non prévu. ADR-0007 écarte les légendes générées systématiquement. L’OCR n’est pas mentionné. | Passe de fond optionnelle : OCR seul, résultat versionné dans `analyses`, indexé en FTS5. | Retrouve panneaux, affiches, tickets et noms écrits, cas où SigLIP est faible. Coût : une inférence par photo en arrière-plan, sans génération de légendes. |
| Fusion texte et visuel | REQ-SRC-006 : fusion des rangs, dédoublonnage, départage par identifiant. Pas de pondération. | Même fusion par rangs, avec poids réglable ou rang réciproque pondéré (RRF). | Évite qu’une liste faible dégrade la fusion. Utile quand la requête est surtout textuelle (nom, légende) ou surtout visuelle. |
| Évaluation | QA-006 compare à une référence lexicale, après les tâches de recherche. | Jeu de requêtes françaises annotées d’abord, avec nDCG@10 et précision@10 contre la recherche exacte. | Chaque choix ci-dessus se tranche sur chiffres. Supprime le risque de choisir un modèle ou un seuil à l’aveugle. |

### Ce qui ne change pas

- Les filtres confirmés restent contraignants (ADR-0018). Aucun score ne les contourne.
- Les scores indiquent une proximité, pas une identité (ADR-0007).

## Ordre proposé

1. Jeu d’évaluation français annoté (QA-006, avancé).
2. SRC-001 : comparer SigLIP 2 Base et So400m.
3. Réviser ADR-0006 (exact d’abord) et ADR-0007 (modèle, ONNX pour le texte).
4. CAT-006 avec le tokenizer FTS5 ci-dessus.

## Limites

- Aucun benchmark exécuté. Aucun gain n’est mesuré.
- Licences et poids de So400m non vérifiés.
- Parité ONNX et débit d’indexation So400m à prouver sur la RTX 3090.
- `crates/search` n’existe pas encore : analyse fondée sur la documentation seule.

## Décision attendue

Valider l’ordre proposé, puis ouvrir les révisions d’ADR-0006 et ADR-0007 après le jeu d’évaluation.
