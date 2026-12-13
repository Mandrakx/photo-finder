# ADR-0008 — Proposer des groupes de visages à nommer

**Statut** — Accepted

[Registre](README.md) · [Protection des originaux](0020-original-files-immutability.md)

## Contexte

Les visages changent selon l’âge, la pose et l’éclairage. Une fusion erronée peut contaminer un groupe entier.

## Décision

Évaluer YuNet pour les zones et repères du visage, puis SFace pour l’empreinte après alignement. Regrouper les voisins compatibles de manière prudente. Distinguer observation, suggestion de groupe et identité attribuée par l’utilisateur. Conserver les séparations, exclusions et ajouts manuels lors des recalculs.

Utiliser les empreintes des visages nommés manuellement comme références des personnes connues. Une correspondance fiable et suffisamment distincte des autres candidats crée une association automatique à vérifier. Les propositions restent traçables par zone et par version du modèle. La vue de la personne permet de confirmer, rejeter ou réattribuer les associations sélectionnées.

## Moteur interchangeable

Isoler la détection et l’empreinte derrière une interface unique : `detect(image) → zones + repères` et `embed(visage aligné) → vecteur`. Deux moteurs au choix par configuration : `opencv` (YuNet + SFace, licence permissive, défaut) et `insightface` (SCRFD + ArcFace, usage non commercial, poids sous licence restrictive). Chaque empreinte stocke l’identifiant et la version du moteur. Des empreintes de moteurs différents ne se comparent pas : changer de moteur déclenche un recalcul complet, en conservant les noms, séparations, exclusions et ajouts manuels (ancrés sur la zone, pas sur le vecteur). Le moteur `insightface` n’est jamais livré dans une distribution commerciale.

## Modèle de données du visage

Une ligne par visage détecté (inspiré de Lap, étendu) : photo, zone normalisée sur l’image orientée, origine (`auto` ou `manuel`), score, qualité (flou, taille), empreinte optionnelle avec moteur et version, statut (`détecté`, `à vérifier`, `confirmé`, `rejeté`, `masqué`) et clé de personne optionnelle. Le nom est porté par la personne, jamais par la photo : un tag de personne est donc toujours lié à une zone. Deux visages d’une même photo ne sont jamais fusionnés automatiquement en une seule personne. Un visage sous les seuils de qualité reste affiché sans empreinte et peut être nommé à la main. Le recalcul ne supprime aucune personne ni correction humaine, contrairement au regroupement global de Lap.

## Modes d’analyse

Proposer trois modes, inspirés de digiKam : analyser les nouvelles photos, rescanner tout le périmètre choisi après un changement de réglage, rapprocher seulement les visages sans identité des personnes nommées sans redétecter. Une action distincte reconstruit les références depuis les visages confirmés. Aucun mode n’efface une identité confirmée, un rejet ni une zone manuelle.

## Options écartées

Nommer automatiquement chaque nouveau visage accélérerait le traitement au prix d’erreurs difficiles à repérer. Un regroupement exhaustif par paires serait coûteux à grande échelle.

## Conséquences

Un visage ambigu peut rester isolé. Présenter les candidats douteux à l’utilisateur. Restreindre les empreintes et portraits dérivés au stockage local.

## Validation et réexamen

Sur un corpus autorisé, mesurer notamment les regroupements de personnes différentes, puis rejouer les corrections après réindexation. Vérifier les licences des poids avant adoption.

[Tâches du plan](../action-plan/implementation-plan.md) — FAC-001, FAC-003, FAC-006, QA-007.
