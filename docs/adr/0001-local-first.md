# ADR-0001 — Garder les données sur le poste

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

L’index des personnes, des lieux et des photos de famille doit fonctionner sans accès Internet, même en présence de sources sur NAS.

## Décision

Exécuter recherche, inférence et géocodage sur le PC. Stocker le catalogue et ses dérivés hors des sources. Distinguer les lectures SMB vers les dossiers choisis du trafic Internet. Isoler l’acquisition des modèles et des données géographiques de leur usage quotidien. Aucun envoi de contenu, d’empreintes, de requêtes, de chemins ou de télémétrie.

Les photos privées et leurs dérivés restent sur le poste et le NAS, y compris les miniatures, les images recadrées ou expurgées, les coordonnées GPS, les annotations, les vecteurs d’images et les empreintes faciales. Les originaux et leurs dossiers restent en lecture seule.

## Options écartées

L’inférence et le géocodage distants de la photothèque sont exclus. Un essai GPU externe est autorisé avec un corpus public ou synthétique préparé indépendamment, dans un environnement sans accès aux sources, au catalogue ou aux identifiants locaux. Si la RTX 3090 reste limitante après optimisation, comparer les GPU sur ce corpus pour choisir le matériel du poste.

## Conséquences

Les modèles occupent de l’espace local. En cas de modèle absent, signaler la fonction indisponible et laisser la recherche dans le catalogue opérationnelle.

## Validation et réexamen

Vérifier après installation que l’indexation et la recherche fonctionnent sans Internet et que les seules communications NAS correspondent aux lectures SMB. En cas d’essai externe, vérifier le périmètre des données reçues. Le [protocole de benchmark](../../qa/README.md) décrit les mesures, le repli matériel et la vérification du corpus.

[Tâches du plan](../action-plan/implementation-plan.md) — QA-013, QA-014.
