# REQ-NFR-001 — Temps de réponse et débit

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — QA-003, QA-004, QA-005, QA-011
- ADR — ADR-0003, ADR-0005, ADR-0006, ADR-0013, ADR-0015

Sur le poste cible avec RTX 3090 et catalogue sur SSD, consigner matériel, versions, volumes, état du cache et charge. Mesurer le 95e centile sur au moins 100 requêtes représentatives par catégorie, de la soumission au premier affichage, après préchauffage des modèles. Distinguer les résultats avec et sans indexation active.

## Critères d’acceptation

- [ ] Sur 60 000 photos, viser moins de 100 ms pour le texte, 150 ms pour une personne ou une zone géographique et 500 ms pour une recherche sémantique à chaud.
- [ ] Avec catalogue existant, viser moins de 3 s du lancement à la première interaction, puis 60 images par seconde en défilement sur écran compatible.
- [ ] Mesurer le débit complet en JPEG sur SSD, avec un objectif de 10 à 40 photos/s, sans pénaliser un débit supérieur. Publier séparément les résultats RAW et NAS.
- [ ] Avant la galerie complète, appliquer le [protocole RTX 3090](../../../qa/README.md). Utiliser trois catalogues neufs par support sur un échantillon mixte représentatif et retenir la projection la plus lente pour la cible de 60 000 photos en 12 heures. Agrandir l’échantillon si les résultats sont de part et d’autre du seuil.
