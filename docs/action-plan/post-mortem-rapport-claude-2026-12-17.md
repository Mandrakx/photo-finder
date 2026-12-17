# Vague Claude interrompue au contrôle du rapport

La vague partie de d65bd16 a terminé côté Claude avec le code 0. Le contrôle a échoué ensuite sur la première entrée de JALONS. Le rapport contenait deux identifiants avant le SHA de d9cc143, puis un SHA court annoté pour le commit de réservation 7adb386. Il citait aussi OBJ-002 et IDX-013, alors que les preuves dans la TODO portent les suffixes OBJ-002-A et IDX-013-A.

Les quatre commits d9cc143, 7adb386, 422d081 et aa92015 sont présents sur la branche. La vague interrompue ne constitue pas une validation complète des tâches OBJ-002 et IDX-013. Repartir du HEAD actuel et de leurs notes de reprise, sans rejouer les commits. Les décisions OBJ-001 et SRC-001 concernent l’adoption pour l’usage local.

Le lanceur demande désormais de relire la liste Git finale et de copier une paire ID et SHA complet par commit de jalon. Les réservations sont suivies dans le registre de travail. Le diagnostic affiche la liste des commits en cas d’écart. La recette hors ligne couvre les identifiants multiples, SHA courts et commentaires attachés au SHA.

## Vague 3 · sortie narrative

La vague partie de 6d2b285 a intégré 2ac86c5, 105ee22, 98825a9 et c40e007. Claude a renvoyé un résultat JSON de succès dont le texte résumait seulement le dernier jalon. Le contrôle a échoué sur le champ STATUT.

Pour un résultat Claude réussi sans aucun champ de rapport, reconstruire l’ordre des jalons depuis Git. Vérifier la branche, l’historique linéaire et les titres, puis la case et la note complète dans chaque commit et dans la TODO finale. Journaliser REPRISE_GIT et conserver la sortie brute. Un rapport structuré incomplet, une vague sans commit et des preuves manquantes continuent à arrêter le lanceur. Cette reprise contrôle les preuves enregistrées dans Git. Elle ne rejoue pas les recettes du produit.
