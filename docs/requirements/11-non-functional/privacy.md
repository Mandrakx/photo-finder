# REQ-NFR-003 — Confidentialité et fonctionnement local

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — QA-013, QA-014, GEO-010
- ADR — ADR-0001, ADR-0010, ADR-0012

Les photos privées et leurs dérivés restent sur le poste et le NAS. Cette règle couvre les miniatures, les photos recadrées ou expurgées, les noms et chemins, les coordonnées GPS, les annotations, les vecteurs d’images, les empreintes faciales et les requêtes. Les originaux et leurs dossiers restent strictement en lecture seule. La recherche, le géocodage GPS et l’inférence de la photothèque réelle s’exécutent localement. Les échanges nécessaires se limitent aux lectures des sources déclarées et à l’installation ou la mise à jour des ressources sur demande.

## Critères d’acceptation

- [ ] Après installation, indexer et rechercher sur disque sans accès réseau. Une source SMB ne génère que les échanges nécessaires à cet accès.
- [ ] Les installations de modèles et de fonds cartographiques ne transmettent aucune donnée du catalogue.
- [ ] L’application ne propose aucun mode d’inférence ou de géocodage distant pour la photothèque réelle.
- [ ] En cas de benchmark GPU externe, vérifier que les seules images et données d’essai reçues proviennent d’un corpus public ou synthétique constitué indépendamment. Vérifier l’absence d’accès au NAS, au catalogue et aux identifiants locaux.
