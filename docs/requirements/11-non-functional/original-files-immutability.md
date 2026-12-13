# REQ-SEC-001 — Immutabilité absolue des originaux

**Priorité** MUST · **Cible** V1 · **Statut** Spécifié

- Tâches — SEC-001, SEC-002, SEC-003, SEC-004, SEC-005, SEC-006, SEC-007, SEC-008, SEC-009, SEC-010, SEC-011, SEC-012, SEC-013, SEC-014, SEC-015, QA-012
- ADR — ADR-0001, ADR-0012, ADR-0014, ADR-0017, ADR-0020

**Exigence impérative et permanente, applicable à toutes les versions.** Photo Finder et ses composants ne doivent jamais modifier, supprimer, remplacer, déplacer ou renommer une photographie originale. Aucun réglage, confirmation ou mécanisme de maintenance ne peut lever cette interdiction. Un doute sur la destination bloque l’écriture.

Les sources, locales et réseau, sont exclusivement lisibles. Seuls la lecture du contenu et des métadonnées, le calcul d’empreintes, l’analyse et la consultation dans l’Explorateur sont autorisés. Interdire toute modification du contenu, de l’orientation physique, des EXIF/IPTC/XMP, des dates, des permissions ou des noms, toute conversion sur place et toute mise à la corbeille. Aucun fichier annexe ou temporaire ne peut être créé dans les sources.

Appliquer le [contrat d’accès aux fichiers](../12-interfaces/filesystem-access-contract.md) aux composants internes, outils tiers, migrations, scripts, procédures de test et opérations de maintenance. Utiliser uniquement des fichiers synthétiques ou des copies dédiées lors des essais de mutation.

## Critères d’acceptation

- [ ] Sur une source synthétique inscriptible, comparer les noms, empreintes, métadonnées, dates de modification et permissions avant et après chaque parcours. Relever aussi toute ouverture en écriture ou tentative de suppression, même sans changement final.
- [ ] L’analyse, la consultation, les annotations et la détection des doublons fonctionnent sur un partage en lecture seule. La suppression d’une entrée du catalogue ne touche jamais au fichier.
- [ ] Une panne de l’analyse, une restauration et une désinstallation préservent les originaux et leurs dossiers.
- [ ] Aucune commande de suppression physique, réécriture des métadonnées ou mise à la corbeille des originaux n’est exposée, y compris pour un doublon.
- [ ] Tout écart constaté bloque la livraison.
