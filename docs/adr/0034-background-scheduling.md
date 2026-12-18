# ADR-0034 — Planifier les calculs lourds selon la disponibilité du poste

**Statut** — Accepted · 18 décembre 2026

[Registre](README.md) · [Travaux persistants](0015-background-jobs.md) · [Rapprochement des visages](0033-face-matching.md) · [Plan AI-011](../action-plan/implementation-plan.md#ai-011)

## Contexte

Une recherche par visage peut démarrer à la suite d’un simple clic. Le rattrapage de milliers de photos, l’inférence et le regroupement risquent alors de monopoliser le CPU ou le GPU pendant que l’utilisateur travaille. Le [planificateur actuel](../../src-tauri/src/worker/scheduler.rs) donne la priorité aux requêtes interactives entre deux lots. Il faut aussi décider quand autoriser chaque lot de fond.

## Décision

Dans **Paramètres → Performances → Calculs en arrière-plan**, proposer un interrupteur « Planifier les calculs lourds ». Conserver les réglages dans le profil local et les appliquer dès validation, sans redémarrage. L’interrupteur désactivé lève les restrictions temporelles et de charge. Il conserve les plages enregistrées, les limites de ressources et toute pause manuelle. Pour les profils sans réglage, proposer la planification désactivée afin de conserver le comportement immédiat.

| Mode une fois activé | Condition de démarrage et de poursuite |
|---|---|
| Faible utilisation | Absence d’interaction depuis la durée configurée et charge extérieure CPU et GPU durablement sous les seuils choisis pour les ressources utilisées. |
| Horaires | L’heure locale est dans au moins une des plages hebdomadaires choisies. L’activité du poste ne modifie pas cette règle. |
| Horaires et faible utilisation | Les deux conditions sont réunies. Une reprise d’activité ou la fin du créneau suspend le traitement. |

Permettre plusieurs plages par jour, le choix des jours et le franchissement de minuit. Une plage du lundi de 22 h à 7 h inclut le mardi avant 7 h. Début inclus, fin exclue. Refuser les plages vides ou de durée nulle et conserver le dernier réglage valide. Réévaluer l’heure locale après veille, changement d’heure ou de fuseau. Un créneau répété ne répète aucun lot déjà publié.

En mode faible utilisation, afficher les seuils réglables, la durée d’inactivité et la raison de l’attente. Utiliser une mesure lissée et deux seuils distincts de reprise et de suspension pour éviter les oscillations. Écarter la consommation de Photo Finder et de ses workers de la charge extérieure. Si elle ne peut être isolée, mesurer entre lots pendant une courte période au repos. Une mesure requise indisponible suspend le mode automatique avec un motif visible et propose le mode horaire. Un poste CPU seul ne requiert aucune mesure GPU.

### Périmètre et priorité

- **Toujours disponibles** — navigation, affichage des résultats déjà indexés, recherche courante sur le catalogue, nomination, corrections et enregistrement des demandes.
- **Planifiables** — détection et identification faciales, encodage, rapprochement massif, regroupement des inconnus, objets, scènes, descriptions, calcul massif de miniatures ou d’empreintes et reconstruction des index. Appliquer la même règle sur CPU et GPU, même hors du worker Python.
- **Après identification** — confirmer le nom et programmer immédiatement la recherche. Si le calcul est différé, afficher par exemple « Léa enregistrée · recherche prévue à 22 h » ou « En attente de faible utilisation ». Une demande manuelle d’analyse affiche la même règle. Un bouton « Exécuter maintenant » peut autoriser explicitement cette seule demande, sans modifier la configuration ni débloquer les autres lots.
- **Priorité aux arrêts** — une pause manuelle, un manque de ressources ou un défaut de disponibilité de la source reste prioritaire sur les horaires et les dérogations. Une reprise manuelle réévalue les règles.

### Exécution et reprise

Rust évalue une politique commune avant le chargement coûteux d’un modèle et avant chaque lot borné, y compris les reprises et le repli GPU vers CPU. Ne pas occuper le worker ni consommer de délai d’inférence en attendant. À la fermeture d’une plage ou au retour de l’activité en mode faible utilisation, terminer le lot engagé, enregistrer sa progression, libérer les ressources inutilisées puis suspendre. Les décisions utilisateur et la file restent dans SQLite. Réévaluer les règles au prochain événement ou à la prochaine échéance, sans boucle active.

Afficher les états en attente, en cours, suspension après le lot, pause manuelle, terminé et erreur, ainsi que l’avancement et la prochaine condition de reprise. Si le poste est en veille ou l’application fermée, reprendre à la prochaine ouverture admissible. La V1 suppose Photo Finder ouvert et le poste éveillé. Aucun réveil du PC ni lancement automatique du programme.

## Options écartées

Un démarrage à heure fixe sans contrôle entre les lots pourrait prolonger le calcul toute la journée. L’inactivité clavier seule laisserait démarrer une analyse pendant un rendu GPU. Arrêter brutalement le worker entraînerait des recalculs évitables.

## Conséquences

La disponibilité des nouvelles suggestions dépend des créneaux choisis. Mesurer séparément la durée d’attente volontaire, le délai de suspension et le temps de calcul effectif. Un créneau trop court peut retarder le rattrapage. Les sources restent en [lecture seule](0020-original-files-immutability.md).

## Validation et réexamen

[AI-011](../action-plan/implementation-plan.md#ai-011) utilise une horloge et des mesures de charge simulées, puis une recette Windows CPU et RTX 3090. Vérifier les changements de mode en cours de travail, minuit, veille, activité concurrente, redémarrage et absence de doublons. Mesurer la restitution des ressources en fin de lot. Ajuster durée des lots et seuils après observation sur le poste.
