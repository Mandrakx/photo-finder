# Post-mortem — analyse d’objets et de visages indisponible

## Symptôme

Dans la visionneuse, l’analyse d’objets et l’analyse de visages affichent un message générique lorsque l’appel Tauri échoue. La promesse rejetée était ignorée par l’interface : aucun code public ni identifiant ne permettait de rapprocher le message d’une erreur Rust.

## Constat

Les deux traitements partagent la chaîne d’accès à la photo, de rendu d’un aperçu, de démarrage du worker Python voisin de l’exécutable et de publication au catalogue. Le lanceur attend `worker-runtime/python.exe` à côté de l’exécutable. Les erreurs Rust sont déjà expurgées et portent un `correlation_id`, mais la visionneuse ne les présentait pas. Le worker vide `stderr` sans le conserver.

Le binaire Tauri compilé pour cette vérification se trouve sous `target/codex-diag-errors/debug/photo-finder.exe` et n’a pas de `worker-runtime` voisin. Aucun autre exécutable installé Photo Finder n’a été trouvé sous `target`; cela confirme que ce binaire de développement ne peut pas lancer le worker, sans prouver que c’est celui de l’application déjà ouverte.

Le runtime isolé DIST-004 a passé `worker/distribution/verify-runtime.ps1` et négocie le protocole V1 sans Python système. Le runtime de qualification FAC-001-B contient aussi le modèle YuNet et OpenCV, mais il se trouve dans `target/priorites/fac-001-b/worker-runtime`, séparé de l’exécutable de développement. La recette confirme ainsi la détection dans son environnement dédié, pas son installation auprès de l’application. L’emplacement ou le runtime de l’application déjà lancée ne peut donc pas être confirmé depuis ce workspace.

Le plan confirme que FAC-001 est encore TODO avec des preuves partielles seulement. Le raccordement testé dans une recette ne garantit pas que la version exécutée possède son runtime ou que son installation est celle qui a été qualifiée.

## Correctif apporté

- La visionneuse présente le code d’erreur public et son identifiant de corrélation pour les échecs de lecture et d’analyse d’objets et de visages.
- Tauri consigne chaque échec de ces quatre opérations dans le journal unique `logs/photo-finder.log` du profil applicatif, partagé avec les jalons de démarrage WebView2. Une ligne `ANALYSIS_ERROR` contient l’heure Unix, le type d’opération, le code public et l’identifiant. Aucun chemin source, identifiant de photo, nom de personne ou contenu de `stderr` n’est écrit.
- Au démarrage, le journal passe en `photo-finder.log.1` lorsqu’il dépasse 1 Mio.

## Vérifications à effectuer sur l’application

1. Reproduire une erreur et relever le code ainsi que l’identifiant affichés.
2. Ouvrir `logs/photo-finder.log` dans le dossier de données locales de Photo Finder et vérifier la ligne de même identifiant.
3. Vérifier à côté de l’exécutable réellement lancé la présence de `worker-runtime/python.exe`, puis comparer ce runtime au dossier préparé par `worker/distribution/prepare-runtime.ps1`.
4. Réessayer les deux traitements sur une copie de test et confirmer le résultat ou utiliser le code/corrélation pour poursuivre le diagnostic.

Les originaux n’ont pas été ouverts ni modifiés pendant ce diagnostic. Aucun traitement d’image n’a été relancé dans le dossier utilisateur.
