# REQ-OBJ-004 — Description de scène par IA locale

**V1 · MUST** · Spécifié

Un module IA local reçoit un aperçu orienté et produit une description courte en français de ce qui est visible. Il décrit, lorsqu’ils sont discernables, les sujets, le décor et les actions ou relations dans la scène. Les tags visuels peuvent aider à contextualiser la génération. Une phrase assemblée à partir des tags peut servir de repli, avec sa provenance. Les identités provenant de visages confirmés et les lieux connus enrichissent la recherche via leurs associations au catalogue.

Le catalogue conserve la description de scène active, sa provenance, la révision de la photo et la version du modèle et du prétraitement. Elle est distincte des tags et des annotations personnelles. Une correction humaine de la description prime sur la génération et reste en vigueur après réanalyse. L’index de recherche utilise la description active pour les correspondances textuelles et les paraphrases en français.

## Critères d’acceptation

- [ ] Sur une copie annotée montrant une personne qui lance un bâton à un chien, les tags peuvent se limiter à « chien » et « lac ». Le module décrit aussi l’action visible. Une requête telle que « quelqu’un joue à faire rapporter un bâton » retrouve la fiche grâce à la description. Vérifier ce rapprochement en isolant l’index des descriptions et en comparant avec le plein texte seul.
- [ ] La description s’abstient sur les détails insuffisamment observables. L’IA de description ne déduit ni nom de personne, ni lieu précis, ni date de prise de vue.
- [ ] Corriger ou rejeter la description met à jour le plein texte et invalide sa représentation sémantique précédente. Les termes supprimés cessent de correspondre via cette description et les nouveaux termes deviennent recherchables. Une réanalyse identique conserve le rejet.
- [ ] Traiter les nouveaux imports et les fiches existantes en arrière-plan, avec reprise après interruption. En cas d’échec ou d’indisponibilité, les tags et personnes restent recherchables et la description peut être relancée.
- [ ] La génération, la persistance et la recherche fonctionnent hors ligne. Les originaux et leurs dossiers restent en lecture seule.

## Traçabilité

- [OBJ-008](../../action-plan/implementation-plan.md#obj-008) · [INT-015](../../action-plan/implementation-plan.md#int-015) · [SRC-010](../../action-plan/implementation-plan.md#src-010) · [QA-006](../../action-plan/implementation-plan.md#qa-006)
- [ADR-0035](../../adr/0035-scene-descriptions-in-search.md) · [REQ-SRC-001](../03-search/natural-language-search.md) · [REQ-SEC-001](../11-non-functional/original-files-immutability.md)
