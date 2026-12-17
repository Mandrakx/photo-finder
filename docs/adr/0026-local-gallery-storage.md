# ADR-0026 — Ouvrir le catalogue local sur des handles vérifiés

**Statut** — Accepted pour les nouveaux profils locaux Windows.

## Contexte

L’import publie des lots pendant que la galerie lit les résultats précédents. SQLite en mode WAL répond à ce besoin. Son VFS Windows ordinaire ouvre les fichiers auxiliaires par nom, alors que le moteur doit conserver la preuve de l’identité de chaque cible jusqu’à la fin des écritures. [Protection des originaux](0020-original-files-immutability.md)

## Décision

Le moteur réserve le répertoire applicatif et crée une génération de trois fichiers sous des noms exclusifs. Il publie en dernier un marqueur associant ces fichiers et le répertoire à leurs identités Windows. Un seul processus détient ce marqueur. À la réouverture, trois handles physiquement limités à la lecture permettent de reconstruire le registre des sources depuis le catalogue, WAL compris. Le moteur vérifie la séparation des racines et les identités avant de rouvrir les membres en écriture. Une cible à liens multiples, un point de redirection ou une identité incertaine font échouer l’ouverture.

Le VFS reçoit uniquement les trois handles. Il conserve en mémoire les verrous et les régions partagées de l’index WAL. Chaque lecture utilise une connexion distincte, et les imports partagent un verrou de rédaction. Les répertoires et les sources sont épinglés durant les opérations qui autorisent l’écriture.

## Conséquences

Une interruption précédant la publication du marqueur peut laisser une génération applicative orpheline. Un ancien profil au nom classique ou présentant une identité incompatible exige une migration dédiée avec sauvegarde. Un second processus doit attendre la fermeture du premier. Le périmètre qualifié porte sur des volumes locaux Windows à identité vérifiable.

Les tests couvrent la lecture concurrente, la fin brutale d’un processus, la reconstruction de l’index WAL, la substitution d’un membre et les liens physiques. Une coupure électrique sur matériel réel reste à qualifier. [Tests VFS](../../crates/catalog-storage/tests/wal.rs) · [Tests d’identité](../../crates/source-access/tests/catalog_files.rs)
