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

## Flux du premier parcours Personnes

1. **Détecter avant de reconnaître.** Sur import ou réanalyse, Tauri transmet un aperçu orienté au worker local. Le détecteur renvoie une zone et des repères par visage. Le worker aligne chaque visage exploitable et produit son vecteur. Le catalogue conserve les observations par photo et révision, même quand aucun vecteur fiable ne peut être produit.
2. **Séparer les groupes des personnes.** Le moteur de similarité recherche des voisins de même version. Les groupes de visages sans identité restent des propositions révisables. Une personne possède un identifiant stable. Une attribution concerne une zone de visage précise. La relation photo-personne se déduit des attributions par visage, ce qui autorise plusieurs personnes par photo sans dupliquer la fiche.
3. **Réagir à la confirmation manuelle.** Depuis la photo, choisir un cadre puis une personne existante ou créer une personne. Une transaction enregistre la confirmation et programme un rapprochement pour cette personne. Réutiliser les vecteurs déjà calculés des autres photos. Si le nouveau visage n’a pas encore de vecteur, l’encoder avant la recherche lorsqu’il est exploitable. Les photos nouvellement analysées passent également par la comparaison avec les références confirmées.
4. **Présenter les résultats à vérifier.** Retourner la miniature, la zone, le score, la référence utilisée et la version du modèle. En cas d’ambiguïté ou de score insuffisant, conserver le visage sans attribution. Une suggestion acceptée devient une référence. Les rejets bloquent la reproposition de la même association et restent associés au visage et à la personne.
5. **Publier de façon reproductible.** Les tâches se reprennent par photo et révision. Une publication périmée est écartée. La confirmation, le rejet et les corrections sont conservés dans le catalogue local. Les empreintes et les miniatures restent dans les espaces applicatifs prévus. Les originaux et leurs dossiers restent en lecture seule.

Pour fixer les seuils, séparer les images de calibration et de validation, puis mesurer les correspondances correctes, les confusions et les abstentions. Tester notamment les regards de profil, les petits visages et les personnes qui se ressemblent.

## Options écartées

Nommer automatiquement chaque nouveau visage accélérerait le traitement au prix d’erreurs difficiles à repérer. Un regroupement exhaustif par paires serait coûteux à grande échelle.

## Conséquences

Un visage ambigu peut rester isolé. Présenter les candidats douteux à l’utilisateur. Restreindre les empreintes et portraits dérivés au stockage local.

## Validation et réexamen

Sur un corpus autorisé, mesurer notamment les regroupements de personnes différentes, puis rejouer les corrections après réindexation. Vérifier les licences des poids avant adoption.

[Tâches du plan](../action-plan/implementation-plan.md) — FAC-001, FAC-003, FAC-006, QA-007.
