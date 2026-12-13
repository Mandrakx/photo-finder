# Configuration et stockage local sous Windows

[Modules](modules.md) · [ARCH-010](../action-plan/implementation-plan.md#arch-010) · [Contrat de fichiers](../requirements/12-interfaces/filesystem-access-contract.md)

## Emplacements

La racine applicative est le dossier Windows `FOLDERID_LocalAppData` du profil courant, suivi de l’identifiant Tauri `io.github.mandrakx.photofinder`. Cette convention correspond à `app_local_data_dir()` avec la [configuration Tauri](../../src-tauri/tauri.conf.json) actuelle. La racine doit être sur un volume local dont l’identité est vérifiable. Les chemins ci-dessous sont relatifs à cette racine et réservés à l’application.

| Sous-dossier | Contenu |
|---|---|
| `config/` | Préférences locales versionnées dans `settings.json` |
| `catalog/` | Base `catalog.sqlite3`, fichiers SQLite WAL et SHM, index locaux du catalogue |
| `models/` | Modèles installés et leurs manifestes versionnés |
| `logs/` | Journaux expurgés et diagnostics locaux |
| `cache/` | Miniatures et dérivés régénérables |
| `work/` | Espaces temporaires isolés par travail, dont les entrées et sorties du worker |
| `backups/` | Sauvegardes locales validées du catalogue et des réglages utiles |

Le profil WebView2 fait aussi partie du périmètre applicatif à protéger. Si son emplacement diffère de la racine applicative, Rust le réserve séparément avant la création du profil. Les binaires installés et les données de l’utilisateur suivent des cycles de vie distincts. La désinstallation standard conserve le catalogue et les sauvegardes. [Distribution Windows](../adr/0019-windows-distribution.md)

## Configuration et destinations

Rust charge et valide les préférences locales. Elles portent sur les limites de lecture réseau, la taille du cache, le choix du périphérique d’inférence et les réglages de sauvegarde. Un document absent utilise les valeurs par défaut. Un document illisible ou de version inconnue bloque les changements de configuration et laisse le document intact. Le refus d’un changement conserve les valeurs précédentes. Les emplacements applicatifs constituent des chemins internes stables de la V1. La liste des sources enregistrées reste sous la responsabilité du catalogue et leurs chemins privés restent dans Rust. [Réglages](../requirements/08-user-interface/settings.md) · [Gestion des sources](../requirements/01-indexing/source-management.md)

Les sources sont des racines locales ou UNC enregistrées pour la lecture. Une exportation demande une destination externe choisie explicitement. Les chemins choisis sont des candidats soumis au contrôle de `source-access`. Chaque nouvelle source est comparée aux espaces d’écriture réservés et chaque mutation exige une destination validée. La validation couvre les recouvrements dans les deux sens et les identités réelles, y compris les alias. Un emplacement proposé par Windows ne constitue pas à lui seul une autorisation d’écriture. [Protection des originaux](../adr/0020-original-files-immutability.md)

La preuve d’isolation précède toute création, y compris les parents, le profil WebView2, les fichiers de démarrage et le dossier de travail d’un sous-processus. Si l’état des sources existantes est nécessaire à la décision, il doit être obtenu sans écriture préalable. Si cet état ou l’identité d’une destination ne peut être établi, Rust refuse l’opération avec `UNSAFE_DESTINATION`. Sur une installation existante, un catalogue inaccessible ne permet pas de présumer que la liste des sources est vide. En cas de NAS indisponible, les écritures locales sont permises lorsque l’isolation reste démontrée. [Validation des destinations](../action-plan/implementation-plan.md#sec-004) · [Contrôle des identités](../action-plan/implementation-plan.md#sec-005)

Le worker reçoit uniquement l’espace de travail validé et les dérivés qui lui sont destinés. La validation de la cible d’un export est liée à l’opération et ne persiste pas comme permission réutilisable. [Confinement du worker](../action-plan/implementation-plan.md#sec-006) · [Exports](../action-plan/implementation-plan.md#sec-008)
