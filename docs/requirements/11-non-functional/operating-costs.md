# REQ-NFR-008 — Budget de géolocalisation

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — GEO-010, QA-014, DIST-007
- ADR — ADR-0001, ADR-0010

Pour l’intégralité des 60 000 photos, les frais de service de géolocalisation doivent rester strictement inférieurs à 50 €. La V1 vise 0 € avec données géographiques et fonds locaux. Le matériel et l’électricité ne sont pas inclus dans ce calcul.

## Critères d’acceptation

- [ ] Le parcours complet, reprises et réindexations comprises, ne nécessite ni clé de facturation, ni abonnement, ni achat de crédits.
- [ ] Tracer le nombre d’appels de géocodage distants en V1 et confirmer qu’il reste nul sur 60 000 entrées.
- [ ] Documenter les sources et attributions des données cartographiques. Toute évolution payante doit démontrer le respect du plafond global avant activation.
