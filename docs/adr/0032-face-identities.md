# ADR-0032 — Conserver les identifications par visage dans le catalogue

**Statut** — Accepted · 18 décembre 2026

[Registre](README.md) · [Groupes de visages](0008-face-recognition.md) · [Corrections humaines](0014-non-destructive-annotations.md) · [Originaux](0020-original-files-immutability.md)

## Contexte

Sur une photo de Léa et Paul, rejeter une proposition concernant Paul doit laisser Léa identifiée. Le [schéma existant](../../crates/catalog/migrations/0001_initial.sql) conserve dans `photo_people` un couple unique par photo et personne. Ce couple suffit à retrouver la photo par nom. Il ne permet pas de désigner le cadre à corriger.

## Décision

Rust est responsable des écritures dans le [catalogue SQLite local](0005-sqlite-catalog.md). Une migration transactionnelle ajoutera les relations suivantes. Les noms physiques des nouvelles tables restent à définir dans la migration.

| Élément | Identité et règle |
|---|---|
| Visage | Identifiant stable relié à une photo et à sa révision. Conserver la zone normalisée dans le repère orienté, son origine et sa qualité. Un cadre peut exister sans empreinte. |
| Personne | Réutiliser `people.person_id`. Renommer la personne conserve ses liens. Deux homonymes peuvent avoir des portraits distincts. |
| Décision humaine | Au plus une personne confirmée par visage. Autoriser plusieurs visages par photo et plusieurs photos par personne. Conserver aussi les refus par couple visage-personne, les séparations, les zones manuelles et les masquages. |
| Résultat calculé | Maintenir séparément les empreintes versionnées, les groupes anonymes et les propositions à vérifier. Les reconstruire sans perdre les décisions. |
| Liens de recherche | Maintenir `photo_people` comme liste dédupliquée des liens confirmés. Conserver séparément la provenance des liens historiques dépourvus de zone. Ils restent consultables et ne fournissent aucune référence faciale. |

### Effet des actions

- **Nommer ou confirmer** lie chaque cadre sélectionné à une personne existante ou à créer. Une sélection multiple affiche les portraits et les nombres de visages et de photos distinctes avant validation. Seuls les choix explicites et exploitables servent de références.
- **Rejeter** interdit la reproposition du même couple jusqu’à annulation explicite. **Réattribuer** retire l’ancienne attribution du cadre, exclut l’ancien couple et confirme le nouveau. Les autres cadres restent intacts.
- **Fusionner ou scinder** conserve la provenance des décisions. En cas de conflit entre une confirmation et un rejet, demander une résolution avant validation. Une annulation laisse le catalogue inchangé.
- **Redétecter** conserve les décisions si les zones correspondent de façon unique et réciproque sur la même révision. En cas d’ambiguïté ou de changement du contenu, conserver la correction initiale pour revue et suspendre son usage comme référence sur la nouvelle zone.

Dans une même transaction, enregistrer les décisions, actualiser les liens et programmer le [rapprochement](0033-face-matching.md). Retirer un couple photo-personne uniquement si sa dernière justification disparaît. Les propositions restent exclues du [plein texte](../../crates/catalog/migrations/0010_search_keyword_exclusions.sql) et de l’[export des confirmations](../../crates/catalog/src/statements/export_annotations.sql).

## Options écartées

Un nom attaché à la photo entière ne distingue pas les personnes d’un groupe. Un lien attaché au seul vecteur disparaîtrait lors du remplacement du modèle. Enregistrer les noms dans les EXIF enfreindrait la protection des originaux.

## Conséquences

La galerie peut compter séparément les photos et les visages. Le catalogue doit maintenir la cohérence des liens lors des migrations et des corrections. Aucune écriture dans les photos ou leurs dossiers.

## Validation et réexamen

Dans le [plan V1](../action-plan/implementation-plan.md#fac-012), FAC-012 vérifie la migration, les homonymes et la double identification après redémarrage. FAC-007 à FAC-010 vérifient la revue par lot, la fusion, la scission, les refus et la réanalyse. Revoir la décision si une reconstruction de l’index modifie une confirmation ou si une suggestion devient recherchable comme identité acquise.
