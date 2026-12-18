# ADR-0033 — Déclencher la recherche locale dès la confirmation d’un visage

**Statut** — Accepted · 18 décembre 2026

[Registre](README.md) · [Identifications par visage](0032-face-identities.md) · [Tâches de fond](0015-background-jobs.md) · [Protocole de qualification proposé](0028-face-retrieval.md)

## Contexte

L’utilisateur doit retrouver d’autres photos d’une personne dès sa première identification, y compris dans les albums déjà importés. Les photos à venir doivent aussi être comparées. Le regroupement de toute la photothèque demande davantage de calcul et peut se poursuivre en arrière-plan.

## Décision

### Exécution locale

Rust fournit au worker Python un aperçu orienté et conserve la responsabilité des écritures. L’interface sépare détection, alignement, puis encodage par visage exploitable. Afficher les cadres dès leur détection. Le calcul fonctionne sur CPU sans dépendre de la présence du GPU. Prévoir une accélération optionnelle sur RTX 3090 et un repli CPU visible en cas d’indisponibilité ou de saturation persistante.

Commencer par OpenCV avec YuNet et SFace pour la référence CPU. Évaluer ONNX Runtime CUDA sur les mêmes poids et entrées. Le choix définitif des modèles, l’intérêt de SCRFD ou d’ArcFace, les tailles de lots, la résolution et les seuils restent soumis aux essais de [l’ADR-0028](0028-face-retrieval.md#choisir-sur-mesures). Changer de périphérique exige de vérifier la compatibilité des résultats. Isoler toute génération incompatible selon [ADR-0016](0016-model-versioning.md).

### Travail à programmer

L’enregistrement de la demande est immédiat. [ADR-0034](0034-background-scheduling.md) régit le moment où son calcul peut démarrer et reprendre.

| Événement | Action |
|---|---|
| Première analyse ou reprise | Recenser les révisions sans résultat valide, y compris dans les anciens imports. Donner priorité à la photo ouverte. Reprendre par lots sans doubler les résultats. |
| Confirmation manuelle | Programmer le rapprochement dans la transaction de confirmation. Encoder au besoin, puis chercher dans les autres photos déjà analysées. Si le portrait est inexploitable, garder le nom, expliquer la limite et exploiter les autres références disponibles. |
| Nouveau visage encodé | Comparer aux personnes disposant de références compatibles. Rattraper aussi les photos qui étaient encore en attente au moment de la confirmation. |
| Rejet, réattribution, fusion ou scission | Invalider les propositions affectées et reconsidérer les personnes concurrentes. Avant publication, vérifier les révisions des photos, des références, des décisions et de l’index. Écarter toute réponse périmée. |

### Recherche et regroupement

1. Maintenir un index facial dédié, reconstructible et indépendant de SRC-004. Commencer par le cosinus exact sur vecteurs normalisés, en blocs bornés sur CPU. Utiliser NumPy comme référence de mesure. Le [microbenchmark local](0028-face-retrieval.md#mesure-exploratoire-locale-du-18-décembre) motive cet ordre d’essai pour une requête individuelle.
2. Conserver plusieurs portraits confirmés, variés et exploitables par identité. Limiter l’effet des rafales. Comparer les deux meilleures **personnes distinctes** après agrégation des scores par personne. Avec une seule identité disponible, utiliser le seuil absolu calibré pour ce cas. En cas d’ambiguïté, laisser le visage sans attribution. Une proposition reste « À vérifier » jusqu’à décision humaine.
3. Afficher progressivement les résultats, leur couverture et les erreurs. Paginer les propositions admissibles. Laisser la recherche interactive passer avant le prochain lot de regroupement.
4. Regrouper les inconnus séparément. Respecter les exclusions et interdire la fusion automatique de deux visages d’une même photo, y compris par transitivité. Tester les voisins réciproques et la cohérence du groupe. Évaluer [USearch/HNSW](0006-vector-search.md) si le coût le justifie, avec comparaison aux voisins exacts.

## Options écartées

Attendre un regroupement global retarde le premier résultat. Recalculer les photos à chaque nomination gaspille les empreintes déjà disponibles. Promouvoir une suggestion sans revue propagerait les erreurs. Une dépendance obligatoire à CUDA empêcherait l’utilisation sur CPU.

## Conséquences

Les résultats peuvent arriver en plusieurs temps. L’interface doit distinguer une recherche en cours d’une recherche terminée sans résultat. Les index et les dérivés restent dans le profil applicatif. Les [originaux](0020-original-files-immutability.md) restent en lecture seule.

## Validation et réexamen

[FAC-004 à FAC-006](../action-plan/implementation-plan.md#fac-004) vérifient la reprise, les deux sens de recherche et les corrections concurrentes. FAC-011 et FAC-013 vérifient les changements de moteur et les modes de réanalyse. QA-007 mesure les erreurs et les délais de bout en bout. Réexaminer le choix de l’index ou du périphérique si les mesures sur le poste le justifient.
