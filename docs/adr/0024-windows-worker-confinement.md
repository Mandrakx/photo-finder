# ADR-0024 — Confiner le worker Windows avec LPAC

**Statut** — Accepted

[SEC-006](../action-plan/implementation-plan.md#sec-006) · [ADR-0003](0003-python-cuda-worker.md) · [ADR-0020](0020-original-files-immutability.md)

## Décision

Windows lance le worker sous un jeton Less Privileged AppContainer (LPAC) propre à l’application, avec les seuls droits nécessaires au runtime et à son espace applicatif. Rust utilise un chemin d’exécutable issu du déploiement, un répertoire applicatif validé et un environnement minimal. La liste d’héritage contient uniquement les extrémités enfant de `stdin`, `stdout` et `stderr`. Rust conserve les autres extrémités et transmet aux tâches uniquement les données de travail autorisées. Les originaux et leurs chemins restent côté Rust. Toute absence de garantie bloque le démarrage avant traitement avec `UNSAFE_DESTINATION`, sans relance avec le jeton du parent. [Création d’un AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer) · [Liste des handles hérités](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute)

## Historique de la sonde initiale

Le point d’entrée Rust `start_worker` refuse toute ouverture de session dans ce déploiement. Le contrôle `worker_launch` vérifie le code, le message public, l’absence de relance et l’identifiant de corrélation. Le [test du protocole](../../worker/tests/test_protocol_transport.py) exerce `hello`, `VERSION_MISMATCH` et `INVALID_REQUEST` sur des flux binaires en mémoire. L’ancien test lançait Python avec le jeton du parent.

La première version de la sonde dérivait un SID de test sans créer de profil. Elle appelle `CreateProcessW` avec le processus suspendu, sans capacité supplémentaire et avec un environnement réduit à `SystemRoot`. Elle compare la liste des trois handles à une création sans héritage. Lorsqu’une création réussit, elle termine le processus avant l’exécution du code Python.

```powershell
./src-tauri/tests/probe-worker-lpac.ps1 -PythonPath (Get-Command python.exe).Source
```

Le 15 décembre 2026, sous le compte Windows de validation, les attributs natifs ont été acceptés. `CreateProcessW` a renvoyé Win32 2 dans les deux cas avec CPython 3.12.9 et 3.13.4. Un essai avec une copie de l’exécutable 3.13 dans un dossier de travail synthétique et une ACL de lecture et d’exécution pour le SID dédié a également renvoyé 2 dans les deux cas. Aucun processus n’a démarré. L’erreur ne suffit pas à identifier le fichier ou l’élément de provisionnement manquant. Les essais n’ont ouvert aucune photographie originale.

## Conditions de reprise au 15 décembre

Provisionner un profil LPAC et les fichiers Python associés sur le poste de qualification, dans des emplacements applicatifs dont l’identité et les droits sont vérifiés. Qualifier la création sous un compte standard, puis contrôler le jeton et l’héritage des trois flux. Avec le lanceur de production, vérifier sur des dossiers synthétiques le flux autorisé, le refus par Windows de lire et d’écrire hors périmètre et l’échange de protocole de bout en bout. Comparer les noms, contenus, dates et permissions des fixtures avant et après essai. Les tâches dépendantes attendent la revue de ces preuves.

## Qualification du 16 décembre 2026

La sonde crée un profil AppContainer temporaire et demande LPAC. Avec SystemRoot seul, CreateProcessW a échoué avec Win32 203. Avec les variables Windows de profil et de système, la création suspendue réussit avec et sans héritage. La sonde reprend le thread Python dans le cas des trois tubes et exige le marqueur 6006 sur stdout ainsi qu’un code de sortie nul.

CPython 3.13 du poste quitte avec 0xC0000135. Une copie temporaire de python.exe, des DLL Python et Visual C++, de Lib/os.py et de Lib/encodings, accessible en lecture et exécution au groupe des applications restreintes, quitte avec 0xC0000022. Identifier le module ou le chemin refusé avec une trace du chargement Windows sur ce runtime de qualification. Le protocole du worker et le refus d’accès aux fixtures restent à qualifier. Les essais ont utilisé uniquement des fichiers du runtime.

## Validation du lanceur Rust le 16 décembre 2026

La trace du chargement a situé le refus sur python312.dll. La capacité Windows `registryRead` a permis au même interpréteur de démarrer sous LPAC. Le profil temporaire reçoit cette seule capacité. Avant reprise du thread, Rust vérifie le SID du profil et le statut AppContainer. Deux décisions AccessCheck valident le refus des droits du groupe S-1-15-2-1 et la reconnaissance de S-1-15-2-2. Cette vérification fonctionne sur le poste où la requête TokenIsLessPrivilegedAppContainer renvoyait 87.

La [recette Windows](../../src-tauri/tests/qualify-worker.ps1) exécute le point d’entrée de production, contrôle hello, VERSION_MISMATCH et INVALID_REQUEST et traite un flux synthétique avec le même lanceur. Windows refuse la lecture, les ouvertures en écriture et l’énumération de la source synthétique. Le test compare noms, empreintes, dates de modification et permissions. [Déploiement](../../worker/README.md)

La qualification couvre CPython 3.12.9 et le transport. Chaque outil supplémentaire devra emprunter un chemin confiné et valider ses propres dépendances avant utilisation. Le conditionnement du runtime relève de la distribution Windows.
