# ADR-0027 — Proportionner la sécurité à un usage personnel local

**Statut** — Accepted le 17 décembre 2026 sur décision de l’utilisateur. Précise [ADR-0020](0020-original-files-immutability.md). Pour les travaux à venir, remplace les exigences de [ADR-0024](0024-windows-worker-confinement.md) et [ADR-0026](0026-local-gallery-storage.md) qui vont au-delà de cette décision.

## Contexte

La seule exigence de sécurité exprimée est de ne jamais modifier les photographies originales. Le projet y a ajouté de nombreux mécanismes :

- identité de volume et handles vérifiés pour chaque écriture ;
- refus des liens physiques, jonctions et alias UNC ;
- confinement LPAC obligatoire du worker ;
- VFS SQLite sur handles ;
- campagnes de contournement et de pannes ;
- suite CI bloquante.

Ces ajouts ralentissent chaque raccordement. Cinq lots attendent ainsi depuis le 15 décembre. Ils font aussi échouer des recettes dans le bac à sable des agents.

## Décision

L’invariant est conservé. Aucun composant ne modifie, supprime, remplace, déplace ou renomme un original. Aucun composant n’écrit dans un dossier source. Les moyens suivants suffisent.

- Ouvrir les originaux en lecture seule. N’exposer aucune commande de suppression, de déplacement ni de réécriture des métadonnées.
- Écrire uniquement dans le profil applicatif ou dans un dossier d’export choisi par l’utilisateur. Une comparaison simple des chemins canoniques garantit que ce dossier est distinct des sources.
- Transmettre au worker des aperçus ou des flux, jamais des chemins.
- Faire tourner dans la CI un test qui compare le manifeste d’un dossier de copies avant et après les parcours.

Pour les nouveaux travaux, les éléments suivants ne sont plus exigés :

- preuves d’identité par handles pour chaque écriture ;
- cas adverses : liens physiques, jonctions, alias réseau, substitution entre contrôle et écriture ;
- confinement LPAC comme condition de lancement ;
- campagnes de contournement et de pannes.

Le code existant reste en place tant qu’il fonctionne. On le simplifie dès qu’il bloque un raccordement ou une recette. Par exemple, le worker peut démarrer sans LPAC si le profil ne peut pas être créé, puisqu’il ne reçoit aucun chemin.

Effets sur le plan : SEC-012 et le contrôle CI de SEC-015 sont fusionnés dans SEC-011. SEC-014, SEC-015 et QA-012 sont retirées. SEC-013 se limite au fonctionnement sur un partage en lecture seule.

## Conséquences

Les garanties contre un processus local malveillant et contre les montages de fichiers inhabituels sont réduites. Ces cas sortent du périmètre d’un usage personnel. La V1 passe de 164 à 160 tâches. Les recettes n’exigent plus LPAC. La protection des originaux reste vérifiée à chaque parcours par le test de manifeste.
