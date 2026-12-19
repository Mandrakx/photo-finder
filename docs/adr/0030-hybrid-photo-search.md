# ADR-0030 — Combiner recherche exacte sur CPU, plein texte et filtres

**Statut** — Accepted · 18 décembre 2026 · Remplace la proposition [ADR-0006](0006-vector-search.md) pour les vecteurs d’images. Complète [ADR-0007](0007-semantic-search.md) et [ADR-0018](0018-natural-language-search.md).

[Registre](README.md) · [Plan de recherche visuelle](../action-plan/recherche-visuelle.md) · [Protection des originaux](0020-original-files-immutability.md)

[ADR-0035](0035-scene-descriptions-in-search.md) ajoute la correspondance sémantique avec les descriptions actives aux listes de candidats décrites ici.

## Contexte

« Plage au coucher du soleil » doit retrouver une vue sans texte. « Marie et Paul avec un chien en Bretagne durant l’été 2022 » impose les deux personnes, la région et la période. Une détection manquée ne doit pas disqualifier une image pour le simple mot « chien ». Le filtre explicite « chien » exige en revanche un mot-clé actif.

## Décision

### Rechercher dès les premiers vecteurs

Réutiliser SigLIP 2 Base patch16-224 adopté pour l’usage local dans [SRC-001](../action-plan/implementation-plan.md#src-001). Encoder chaque contenu une fois par version compatible. Conserver les vecteurs normalisés dans le stockage applicatif SQLite, avec le lien aux fiches, la révision, le prétraitement, le modèle, la dimension et la métrique. Les copies peuvent partager le calcul et conserver des annotations distinctes.

Construire en RAM une matrice contiguë FP32 de 768 colonnes et une correspondance vers les identifiants stables. À 60 000 lignes, elle occupe 175,8 Mio hors tables auxiliaires, à 500 000 environ 1,43 Gio. Mettre à jour après validation SQLite. Reconstruire par blocs après perte, exclure les fiches retirées et les anciennes révisions. Conserver la génération active pendant une migration et basculer ensemble encodeur et index compatibles. Afficher la couverture partielle. L’index facial suit [ADR-0033](0033-face-matching.md).

Sur CPU, encoder la phrase résiduelle avec le tokenizer et la version associés aux images. Respecter la limite du graphe de 64 jetons et signaler un dépassement. Calculer le produit scalaire sur toutes les lignes admissibles, par blocs si nécessaire. Pour des vecteurs normalisés, il donne la similarité cosinus. Réutiliser le même calcul pour rechercher à partir d’une photo, en écartant la fiche de départ.

### Combiner les preuves

1. Résoudre les personnes confirmées, lieux connus et périodes avec les parseurs français. Présenter les ambiguïtés et les filtres modifiables selon le [contrat de recherche](../requirements/12-interfaces/search-contract.md). Les personnes demandées ensemble doivent toutes figurer sur la photo. Une proposition faciale à vérifier ne vaut pas confirmation.
2. Restreindre les deux recherches aux fiches admissibles avant toute limite de candidats. Pour des filtres seuls, interroger directement le catalogue. Le tag exact utilise les identifiants actifs. Un mot présent uniquement dans une description peut répondre au plein texte.
3. Sur le texte restant, classer les résultats SQLite FTS5 par BM25 et les images par cosinus. Garder les fiches disponibles dans une seule liste, y compris pendant une indexation. Si le modèle charge ou échoue, présenter le résultat lexical et signaler la couverture.
4. Fusionner par rang réciproque (RRF). Pour chaque photo, additionner `1 / (k + rang)` dans les listes où elle figure. Commencer à 1 avec `k = 60` comme paramètre d’essai, à vérifier sur requêtes annotées. Conserver l’ordre d’une liste unique. Dédupliquer par `photo_id` et départager les égalités par cet identifiant.
5. Paginer le classement fusionné stable. Conserver la génération et les critères dans l’état associé au curseur opaque. Repartir de la première page après édition. Élargir les listes si nécessaire pour éviter de perdre les résultats des pages suivantes. Indiquer les filtres, les termes et la proximité visuelle qui expliquent chaque résultat.

## Options écartées et conséquences

Un index HNSW réclame sa propre construction, une politique de mise à jour et une mesure du rappel sous filtres. Réévaluer USearch si, après mesure par phase, le balayage exact fait manquer la cible ou dépasse le budget RAM. Comparer alors les dix premiers voisins, les résultats filtrés, la mémoire et le coût de reconstruction à la référence exhaustive. Un classement sur GPU partagerait la file des analyses d’images. La fusion par rang évite d’assimiler les échelles de BM25 et du cosinus.

## Validation et réexamen

Le 18 décembre, sur le [poste de référence](0029-persistent-visual-inference.md), 100 requêtes à chaud sur 60 000 vecteurs synthétiques normalisés donnent au P95 11,77 ms pour le balayage et la sélection des 100 meilleurs, 97,25 ms avec encodage CPU, puis 123,90 ms encodage compris lors d’un essai simultané avec les deux modèles visuels. Les 20 listes de dix résultats du [corpus de 30 vues](../../worker/semantic/results.json) concordent avec la référence en combinant image DirectML et texte CPU. Ces essais excluent filtres, fusion, pagination et affichage. Les phrases répétées servent à mesurer la latence.

Vérifier SRC-003 à SRC-005 et SRC-010 à SRC-012 sur un corpus indépendant. Comparer FTS5, sémantique et fusion. Mesurer la pertinence et le P95 jusqu’au rendu dans INT-004, QA-004 à QA-006 et QA-011. [Classement et pagination](../requirements/03-search/result-ranking.md) · [Capacité](../requirements/11-non-functional/scalability.md)
