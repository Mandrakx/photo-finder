# ADR-0003 — Isoler l’inférence dans un processus Python

**Statut** — Superseded · Remplacé le 18 décembre 2026 par [ADR-0029](0029-persistent-visual-inference.md).

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

La RTX 3090 dispose de 24 Go de mémoire vidéo partagés par les modèles. Un échec d’inférence ne doit pas rendre le catalogue inaccessible.

## Décision

Rust pilote un processus Python local utilisant PyTorch et CUDA. Le processus charge les modèles à la demande, limite les lots selon la mémoire disponible et libère les modèles inactifs. Il reçoit des dérivés décodés ou des copies temporaires isolées, sans accès direct aux originaux. Seul Rust valide et persiste les résultats.

## Options écartées

L’intégration de Python dans le processus graphique rendrait une panne native plus difficile à isoler. Convertir immédiatement tous les modèles vers un même moteur imposerait de valider chaque conversion.

## Conséquences

En cas de saturation GPU, réduire le lot puis signaler l’échec si une image seule ne passe pas. Garder les fonctions sans IA disponibles. Une panne répétée suspend la file concernée.

## Validation et réexamen

Mesurer mémoire maximale, débit et reprise après arrêt du processus. Réexaminer le moteur après comparaison de la qualité et du coût de distribution.

[Tâches du plan](../action-plan/implementation-plan.md) — AI-002, AI-003, AI-007, AI-010.
