# ADR-0036 — Pilotage local du lanceur de développement

**Statut** — Retenu pour PLAN-EXEC-PILOTAGE.

Le lanceur doit rester consultable depuis une autre console et recevoir des demandes sans modifier le checkout contrôlé par une vague. PowerShell sert d’interface commune aux opérateurs et aux sessions Codex ou Claude.

Le lanceur publie un état JSON par remplacement atomique et conserve les transitions par exécution. Chaque demande, avis et décision finale possède son propre fichier. Le lanceur publie les décisions finales sous son verrou, à la frontière entre deux lots. Au redémarrage, la présence de la décision suffit pour éviter un second traitement. Les journaux du contrôle restent dans le checkout testé.

A0 conserve la responsabilité de la revue et des modifications du plan. L’ajout d’un critère requiert donc son inscription dans Git avant acceptation. La décision sur une priorité modifie l’ordre des critères éligibles dans le jalon actif. L’ordre des jalons et les réservations en cours sont préservés.

Un marqueur distinct de la pause permet d’interrompre les enfants et de conserver les worktrees. La reprise reste explicite après inspection du travail interrompu.

[Spécification du lanceur](../requirements/lanceur-plan-unique.md#9-consultation-et-pilotage-pendant-lexécution)
