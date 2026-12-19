# Plan d’action — Visages et personnes

**Priorité absolue · 18 décembre 2026 · À implémenter**

**Scénario de référence.** J’ouvre une photo de Léa et Paul. Je nomme Léa en cliquant sur son visage. Ses autres photos apparaissent dans « À vérifier ». Je peux ensuite nommer Paul, retrouver la photo commune depuis les deux fiches et corriger une erreur sans perdre les autres identifications.

**Commencer par [FAC-001](implementation-plan.md#fac-001).** AI-008 et QA-001 sont validées. Le premier résultat à montrer est une photo orientée avec des cadres sélectionnables dans la visionneuse actuelle. La première recherche automatique arrive à l’étape 4. Le parcours de groupe arrive à l’étape 5.

[Plan V1 et statuts](implementation-plan.md#fac-001) · [Dépendances](dependencies.md) · [File des vagues](todo-priorites.md#vagues-parallèles) · [Réservations](agent-coordination.md)

## Décisions applicables

| Sujet | Règle de mise en œuvre |
|---|---|
| [ADR-0008](../adr/0008-face-recognition.md) | Détecter chaque visage avant de reconnaître une personne. La validation humaine reste obligatoire. |
| [ADR-0032](../adr/0032-face-identities.md) | Conserver les confirmations, rejets et corrections par cadre. Déduire les photos de chaque personne sans doublons. |
| [ADR-0033](../adr/0033-face-matching.md) | Déclencher le rapprochement dès la confirmation et à chaque import. Commencer par le calcul exact sur CPU, séparé du regroupement de fond. |
| [ADR-0028](../adr/0028-face-retrieval.md#choisir-sur-mesures) | Qualifier les modèles, les seuils et le gain de la RTX 3090. Les cibles du pilote restent proposées. |
| [ADR-0020](../adr/0020-original-files-immutability.md) | Lire les sources exclusivement. Écrire dans le profil applicatif. Pour les essais, comparer le manifeste des copies isolées avant et après le parcours. |

## Planification des calculs lourds

**[AI-011](implementation-plan.md#ai-011) · P0 · À lancer en parallèle de FAC-001.** A3 réalise la politique de calcul, A8 les paramètres et A0 le raccordement. Appliquer [ADR-0034](../adr/0034-background-scheduling.md) avant de généraliser l’analyse de fond aux anciens albums. Le premier affichage sur une photo reste indépendant.

- [x] Ajouter dans Paramètres → Performances l’interrupteur « Planifier les calculs lourds ». Conserver les préférences désactivées et afficher la prochaine condition de reprise.
- [x] Implémenter les trois modes avec horloge et mesures de charge remplaçables en test. Permettre plusieurs plages hebdomadaires, les créneaux nocturnes et des seuils d’inactivité, de charge CPU et GPU.
- [ ] Vérifier la règle avant le chargement du modèle et chaque lot, y compris les reprises sur CPU. Appliquer aux analyses faciales, aux autres modèles et aux calculs massifs hors worker. Finir le lot en cours puis rendre les ressources disponibles.
- [ ] Distinguer « demande enregistrée », « en attente », « en cours » et « terminé ». Afficher le motif et permettre « Exécuter maintenant » pour une seule demande. Une pause manuelle garde la priorité.

| Recette avec horloge simulée | Résultat attendu |
|---|---|
| Lundi 21 h 59, plage de 22 h à 7 h. Nommer Léa. | Nom enregistré immédiatement, calcul en attente. Démarrage à 22 h. Mardi à 7 h, aucun nouveau lot. |
| PC sans interaction mais GPU occupé, mode faible utilisation. | Attendre la baisse durable de charge. Reprendre puis suspendre au retour de l’utilisateur. Vérifier également sur CPU seul. |
| Mode combiné, PC libre hors plage puis PC occupé dans la plage. | Attendre que les deux conditions soient réunies. Une analyse ponctuelle autorisée ne lance aucun autre travail. |
| Modifier ou désactiver la planification pendant l’attente. | Réévaluer immédiatement. Les règles désactivées ne bloquent plus les lots. Une pause manuelle reste active. |
| Veille, changement d’heure et redémarrage. | Relire les préférences et la file. Ne publier aucun résultat en double. |

Rejouer sur Windows avec des copies isolées, pour les visages et un second traitement intensif. Vérifier que la recherche courante reste utilisable. Mesurer séparément attente planifiée, temps de calcul et délai de suspension. Le scénario de réception ci-dessous suppose une exécution autorisée.

### Revue A0 du 19 décembre · U06-K

| Critère de recette | Décision et preuve sur Windows |
|---|---|
| Plage du lundi 22 h au mardi 7 h | Bornes, plusieurs plages et prochaine ouverture vérifiées par les tests de politique. U03-AV et AX couvrent l’ouverture et la fermeture sur la file YuNet. Reste à observer la nomination de Léa hors créneau et le report du rapprochement qui en découle. |
| Faible utilisation | U03-BA et BB couvrent le repos puis le retour de l’activité sur CPU. U06-B observe sur RTX 3090 le motif GPU puis la publication. U06-C à G mesurent recherche, attente, calcul, suspension et restitution des ressources entre lots. |
| Mode combiné et dérogation | U03-BC vérifie les deux conditions sur CPU. U06-H à J vérifient la dérogation sur YuNet et sur le calcul matriciel CUDA. Le travail voisin reste en attente, la pause manuelle et les réglages sont conservés. |
| Modification pendant l’attente | U03-AS et U06-A/I vérifient la réévaluation et la pause. U06-L vérifie sur un ancien profil combiné la levée des deux restrictions par l’interrupteur général, la conservation de la pause et le retour du motif horaire après redémarrage et réactivation. |
| Veille, changement d’heure et redémarrage | Le test d’horloge revient sur une heure antérieure. U03-BN retrouve la pause et la publication précédente après redémarrage. U06-M réunit veille simulée, heure répétée et file YuNet persistante sur deux copies. Le répartiteur publie une seule analyse et conserve la pause après réouverture. U06-N vérifie le même réveil sur le calcul matriciel CUDA. Le catalogue conserve son unique achèvement, le lot témoin en file et la demande faciale en pause après réouverture. |

Les 18 tests de politique, horaires, réveil et préférences du journal `target/plan-unique/u06-k-policy.log` ont réussi. Les [preuves U06](plan-action-unique.md) identifient les journaux CPU et GPU. Le second traitement intensif qualifié est le calcul matriciel du pilote CUDA. La couverture des autres producteurs applicatifs reste à établir.

### Admission par opération · U06-W

Dans `library/image_analysis.rs`, le répartiteur facial consulte la politique du profil avant de prendre un lot. La dérogation individuelle porte sur la demande sélectionnée. Les preuves suivantes couvrent les quatre branches du répartiteur.

| Opération CPU | Preuve au point d’exécution |
|---|---|
| Détection YuNet | U06-M retrouve deux demandes après réouverture hors créneau. Au retour dans la plage, une seule publie et la pause de l’autre persiste. |
| Encodage SFace | U06-O observe trois demandes à zéro tentative avant l’ouverture, puis trois encodages. |
| Rapprochement | U06-S à V suivent les demandes jusqu’aux scores publiés puis à la proposition visible dans la liste déjà ouverte. |
| Regroupement des inconnus | U06-W exerce `advance_unknown_face_groups` via le répartiteur ordinaire. Sur 129 cadres synthétiques, un bloc termine avant 7 h. Le curseur (0, 1) reste identique à la fermeture puis après réouverture du profil hors plage. À l’ouverture suivante, le curseur atteint (2, 2) et les 128 groupes attendus sont publiés. |

U06-X a raccordé RT-DETR à la file persistante. Le répartiteur applique la politique du fournisseur configuré (CPU ou DirectML). La recette Windows observe les régions publiées dans la visionneuse après ouverture du créneau sur DirectML. U06-Y couvre la commande SigLIP CPU et la persistance des vecteurs après réouverture. Le frontend reste à raccorder pour proposer cette commande. La recette matricielle CUDA qualifie un second calcul intensif du pilote.

U06-Z expose la décision du répartiteur pour le regroupement dans Indexation. Le panneau peut ainsi afficher sa prochaine ouverture même quand la file des demandes individuelles est vide. [Preuves U06](plan-action-unique.md)

## Ordre de livraison

Les numéros donnent l’ordre de livraison de ce scénario. Les identifiants renvoient aux tâches V1 existantes. Les étapes 1 à 5 passent avant les objets, descriptions et travaux de distribution. L’audit des licences reste en pause.

### 1. Afficher les visages sur les photos existantes

**[FAC-001](implementation-plan.md#fac-001) puis [FAC-002](implementation-plan.md#fac-002)** · A5 détection, A10 corpus, A0 visionneuse et protocole.

- [ ] Préparer en parallèle un jeu de copies autorisées et annotées. Réserver des personnes et événements distincts pour le test final. Les trois PNG de [QA-001](../../qa/README.md) servent aux tests fonctionnels avec résultats injectés.
- [ ] Brancher « Analyser la photo » sur l’aperçu orienté fourni par Rust. Détecter avec YuNet sur CPU. Retourner pour chaque visage une zone normalisée, cinq repères et un score.
- [ ] Tracer les cadres dans la visionneuse, préserver leur position au zoom et les rendre sélectionnables. Distinguer analyse en attente, en cours, terminée sans visage, incomplète et en erreur.
- [ ] Programmer le rattrapage des anciennes photos et le traitement des nouveaux imports. Afficher photos traitées/total, visages détectés, erreurs et vitesse. Donner priorité à la photo ouverte.
- [ ] Mesurer les détections manquées et parasites à deux résolutions. Vérifier ensuite l’alignement sur portraits inclinés, profils et petits visages.

**Recette.** Ouvrir un paysage, un portrait et une photo de groupe avec rotation EXIF. Vérifier chaque cadre entre miniature et plein écran. Interrompre le rattrapage et le reprendre sans doubler les cadres. Un décodage échoué doit rester identifiable.

### 2. Nommer les visages et mesurer la pertinence en parallèle

**Après FAC-002** · Deux voies indépendantes, à réunir avant FAC-004.

**Voie catalogue et interface · [FAC-012](implementation-plan.md#fac-012) · A1 et A0**

- [ ] Migrer le catalogue en conservant les liens historiques. Conserver par visage sa zone, son origine, sa révision, sa qualité et les décisions humaines.
- [ ] Sur le cadre sélectionné, proposer une personne existante avec son portrait ou « Créer une personne ». Accepter les homonymes et les visages sans empreinte exploitable.
- [ ] Enregistrer ensemble la confirmation, la mise à jour des liens de recherche et le travail de rapprochement à reprendre. Expliquer quand un meilleur portrait est nécessaire.

**Voie modèles · [FAC-003](implementation-plan.md#fac-003) · A5 et A10**

- [ ] Mesurer OpenCV et SFace sur CPU puis ONNX Runtime CUDA sur RTX 3090 à entrées et poids identiques. Vérifier le périphérique effectif, la cohérence des résultats et le repli CPU.
- [ ] Comparer une référence à plusieurs portraits confirmés par personne. Calibrer seuil et marge avec inconnus, proches ressemblants, écarts d’âge et profils. Distinguer erreurs de détection et erreurs d’identité.
- [ ] Si le rappel de détection est insuffisant, comparer SCRFD. Si les confusions persistent à cadres identiques, comparer un encodeur ArcFace. Documenter le gain et le coût de chaque variante disponible.

**Recette.** Créer Léa, choisir Paul parmi deux homonymes et redémarrer. Retrouver la photo par chaque nom. Sur la voie modèles, fournir les effectifs, erreurs, délais et limites des configurations évaluées. Si les copies annotées manquent, consigner le blocage de la qualification et poursuivre les essais indépendants sur données injectées.

### 3. Construire un index facial local et reprenable

**[FAC-004](implementation-plan.md#fac-004)** après FAC-003, FAC-012, CAT-007 et AI-011, puis **[FAC-005](implementation-plan.md#fac-005)** · A5 et A1.

- [ ] Encoder uniquement les zones exploitables. Valider chaque réponse par identifiant, dimension, révision, poids et prétraitement. Respecter les [trames de 64 Kio](../requirements/12-interfaces/rust-python-contract.md), y compris pour les foules.
- [ ] Persister la progression, les empreintes utilisables et les échecs. Reprendre uniquement le travail manquant et écarter les réponses périmées.
- [ ] Recharger les vecteurs compatibles et comparer par cosinus exact en blocs bornés. Mesurer mémoire, latence et reconstruction indépendamment de SRC-004. Paginer les résultats.

**Recette.** Vérifier trois empreintes pour trois visages exploitables et aucune empreinte artificielle pour un visage flou. Couper puis relancer le worker. Reconstruire l’index dans le profil de test. Vérifier les résultats au-delà du vingtième voisin et la conservation des noms.

### 4. Retrouver automatiquement les autres photos

**[FAC-006-A](implementation-plan.md#fac-006)** après FAC-005 · A5 pour les scores, A0 pour la première vue Personnes.

- [ ] Après nomination, rechercher dans les autres photos déjà encodées. Reprendre les confirmations enregistrées à l’étape 2. Comparer aussi les nouveaux visages aux personnes connues.
- [ ] Comparer les meilleurs scores par identité distincte. Traiter le cas d’une seule personne connue. Laisser les cas incertains sans attribution et signaler deux cadres concurrents sur une même photo.
- [ ] Afficher les premiers candidats, le cadre concerné, la référence utilisée et la progression. Séparer « À vérifier » des photos confirmées. Proposer confirmation, rejet ou réattribution par visage.
- [ ] Invalider les propositions périmées après correction, y compris pendant une recherche. Exclure les suggestions du plein texte, des exports et des références.

**Recette manuelle du 19 décembre 2026.**

- [x] Associer manuellement un visage à une personne depuis une photo dans le profil de recette Windows.
- [x] Observer dans « À vérifier » des propositions qui désignent la bonne personne sur les autres visages examinés. L’utilisateur confirme la qualité des propositions dans son essai.
- [ ] Documenter séparément les résultats sur des photos déjà indexées et sur des nouveaux imports, puis vérifier un visage inconnu ou ambigu, le rejet et sa persistance après réouverture.

**Recette.** Exécuter le scénario ci-dessous avant de lancer le regroupement global. Mesurer le délai entre confirmation et premiers résultats, puis le temps total. Conserver FAC-006 ouverte jusqu’à validation de la partie B.

### 5. Regrouper les inconnus et identifier un groupe

**[FAC-006-B](implementation-plan.md#fac-006)** après A, puis **[FAC-007](implementation-plan.md#fac-007)** après validation des deux parties · A5 et A0.

- [ ] Regrouper en arrière-plan par voisinages réciproques. Vérifier la cohérence de chaque groupe et les exclusions. Garder les visages isolés accessibles.
- [ ] Si le volume le justifie, mesurer USearch/HNSW contre la recherche exacte sur un échantillon. Comparer rappel, erreurs de groupes, mémoire et durée.
- [ ] Présenter les portraits et les nombres de visages et de photos distinctes. Autoriser la sélection partielle, la création d’une personne, le rattachement à une personne existante et l’annulation.

**Recette.** A ressemble à B, B ressemble à C, A et C sont incompatibles. Les trois ne doivent pas fusionner automatiquement. Tester aussi deux visages d’un même cliché. Retirer un intrus du groupe et vérifier que seuls les portraits sélectionnés alimentent le rapprochement.

### 6. Corriger, réanalyser et qualifier la livraison

- [ ] **[FAC-008](implementation-plan.md#fac-008) → [FAC-009](implementation-plan.md#fac-009) → [FAC-010](implementation-plan.md#fac-010)** · Fusionner deux fiches avec aperçu et annulation, scinder un groupe, masquer une fausse détection et tracer un visage oublié. Vérifier toutes les décisions après réanalyse.
- [ ] **[FAC-011](implementation-plan.md#fac-011) puis [FAC-013](implementation-plan.md#fac-013)** · Isoler les moteurs et tester les générations incompatibles. FAC-011 est possible après FAC-002. FAC-013 exige aussi FAC-006. Vérifier nouveaux imports, réanalyse d’une sélection, rapprochement seul et reconstruction des références.
- [ ] **[INT-005](implementation-plan.md#int-005)** · Finaliser les vues Personnes, les photos communes et les corrections en lot. Attendre INT-004, FAC-010 et INT-002 pour clôturer cette tâche. Les recettes des étapes 1 à 5 utilisent la galerie existante.
- [ ] **[QA-007](implementation-plan.md#qa-007)** · Après INT-005 et QA-001, rejouer sur le jeu indépendant avec les réglages figés. Comparer erreurs, temps et ressources sur CPU et RTX 3090, avec et sans import actif. Publier la décision et les limites dans le plan V1.

**Recette.** Rejouer la migration, une annulation de fusion, une scission, un changement de génération et un redémarrage. Vérifier la recherche par nom, les effectifs et le manifeste des copies. Conserver les zones ambiguës pour revue.

## Scénario de réception du premier parcours

Utiliser des données injectées pour les cas déterministes et des copies annotées séparées pour mesurer les modèles. Les noms ci-dessous sont fictifs.

| Action | Résultat vérifiable |
|---|---|
| Importer P1 avec Léa et Paul, P2 avec Léa, P3 avec Paul, P4 avec un sosie ambigu et P5 avec un inconnu. | Les cadres sur P1 sont indépendants. Les personnes restent anonymes. |
| Nommer Léa sur P1. | P1 apparaît dans ses confirmations. P2 est proposée sans relance manuelle. P4 et P5 restent sans identité. |
| Confirmer P2, puis sélectionner Paul sur P1 et confirmer sa proposition sur P3. | Léa a P1 et P2, Paul a P1 et P3. Leur recherche commune donne P1 une seule fois. |
| Importer P6 avec Léa pendant le rattrapage. | P6 apparaît dans les propositions sans nouveau marquage de P1. |
| Injecter une proposition erronée sur P4, la rejeter pendant le calcul, puis redémarrer et réanalyser. | Aucun résultat tardif ne rétablit le couple rejeté. Les autres décisions sont conservées. |
| Comparer les manifestes des copies. | Noms, tailles, dates et empreintes inchangés. Aucun fichier ajouté. |

## Mesures et suivi

Cibles du pilote à confirmer selon [ADR-0028](../adr/0028-face-retrieval.md#choisir-sur-mesures) — au moins 98 % de suggestions correctes, au moins 80 % des occurrences connues retrouvées, au plus 1 % des inconnus proposés, premiers résultats en 2 s au 95e centile sur index chaud. Publier numérateurs, dénominateurs et incertitude. Une absence de propositions ne valide pas la précision. Distinguer le délai d’ouverture d’une fiche déjà indexée, dont la [cible V1](../requirements/11-non-functional/performance.md) est inférieure à 150 ms.

A0 réserve les chemins et coordonne les contrats partagés. Une seule qualification GPU à la fois. À chaque jalon, faire un commit atomique avec son identifiant, consigner les tests, les limites et la reprise, puis cocher uniquement les résultats revus. Les sous-jalons A et B de FAC-006 comptent pour une seule tâche V1. Le [tableau de bord](implementation-plan.md) conserve les statuts et compteurs officiels.
