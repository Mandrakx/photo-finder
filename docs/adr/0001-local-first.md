# ADR-0001 — Garder les données sur le poste

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

L’index des personnes, des lieux et des photos de famille doit fonctionner sans accès Internet, même en présence de sources sur NAS.

## Décision

Exécuter recherche, inférence et géocodage sur le PC. Stocker le catalogue et ses dérivés hors des sources. Distinguer les lectures SMB vers les dossiers choisis du trafic Internet. Isoler l’acquisition des modèles et des données géographiques de leur usage quotidien. Aucun envoi de contenu, d’empreintes, de requêtes, de chemins ou de télémétrie.

## Options écartées

Un service IA distant simplifierait la configuration GPU mais exposerait la photothèque. Un service de cartographie pourrait recevoir les seules coordonnées GPS avec activation explicite. Ce recours est inutile en V1.

## Conséquences

Les modèles occupent de l’espace local. En cas de modèle absent, signaler la fonction indisponible et laisser la recherche dans le catalogue opérationnelle.

## Validation et réexamen

Vérifier après installation le fonctionnement sans Internet et l’absence de trafic sortant vers des tiers. Réexaminer toute nouvelle dépendance à un service externe.

[Tâches du plan](../action-plan/implementation-plan.md) — QA-013, QA-014.
