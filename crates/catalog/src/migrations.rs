use std::fmt;
use std::io::{self, Write};

use rusqlite::backup::{Backup, StepResult};
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::{Connection, OptionalExtension, MAIN_DB};
use source_access::{create_output, WritableRoot};

const APPLICATION_ID: i32 = 0x5046_4341;
const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001_initial.sql")];
pub const SCHEMA_VERSION: i32 = MIGRATIONS.len() as i32;

/// Emplacement applicatif validé et nom libre de la sauvegarde du catalogue.
pub struct BackupDestination<'a, 'registry> {
    pub root: &'a WritableRoot<'registry>,
    pub name: &'a str,
}

#[derive(Debug)]
pub enum MigrationError {
    InvalidCatalog,
    UnsupportedVersion { found: i32, supported: i32 },
    BackupRequired,
    UnsafeDestination,
    IncompleteBackup,
    BackupIo(io::Error),
    Sqlite(rusqlite::Error),
}

impl fmt::Display for MigrationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCatalog => formatter.write_str("Le document ne correspond pas à un catalogue valide."),
            Self::UnsupportedVersion { found, supported } => write!(formatter, "Le catalogue utilise la version {found} du schéma. Cette application prend en charge les versions jusqu’à {supported}."),
            Self::BackupRequired => formatter.write_str("La migration du catalogue exige une sauvegarde préalable."),
            Self::UnsafeDestination => formatter.write_str("Impossible de confirmer la sûreté de la destination de la sauvegarde."),
            Self::IncompleteBackup | Self::BackupIo(_) => formatter.write_str("La sauvegarde préalable du catalogue est incomplète."),
            Self::Sqlite(_) => formatter.write_str("La migration SQLite du catalogue a échoué."),
        }
    }
}

impl std::error::Error for MigrationError {}

impl From<rusqlite::Error> for MigrationError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

/// Migre un instantané SQLite autonome en mémoire. `None` crée un catalogue neuf.
/// Pour un instantané à mettre à niveau, synchronise d’abord une sauvegarde sous
/// un nom libre. Renvoie le nouvel instantané après la validation de la transaction.
pub fn migrate_snapshot(
    snapshot: Option<&[u8]>,
    backup: Option<BackupDestination<'_, '_>>,
) -> Result<Vec<u8>, MigrationError> {
    let mut connection = Connection::open_in_memory()?;
    if let Some(snapshot) = snapshot {
        if snapshot.len() < 100
            || snapshot.len() > i32::MAX as usize
            || !snapshot.starts_with(b"SQLite format 3\0")
        {
            return Err(MigrationError::InvalidCatalog);
        }
        connection.deserialize_read_exact(MAIN_DB, snapshot, snapshot.len(), false)?;
    }
    connection.execute_batch(
        "PRAGMA trusted_schema = OFF; PRAGMA temp_store = MEMORY; PRAGMA foreign_keys = ON;",
    )?;
    migrate(&mut connection, MIGRATIONS, |previous| {
        save_backup(previous, backup.ok_or(MigrationError::BackupRequired)?)
    })?;
    Ok(connection.serialize(MAIN_DB)?.to_vec())
}

fn migrate(
    connection: &mut Connection,
    migrations: &[&str],
    backup: impl FnOnce(&Connection) -> Result<(), MigrationError>,
) -> Result<(), MigrationError> {
    let application_id: i32 =
        connection.pragma_query_value(None, "application_id", |row| row.get(0))?;
    let version: i32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let supported = migrations.len() as i32;
    if version < 0
        || (version == 0 && application_id != 0)
        || (version > 0 && application_id != APPLICATION_ID)
    {
        return Err(MigrationError::InvalidCatalog);
    }
    if version > supported {
        return Err(MigrationError::UnsupportedVersion {
            found: version,
            supported,
        });
    }
    if version == supported {
        return Ok(());
    }

    let mut start = version as usize;
    if version == 0 {
        let current = schema_objects(connection)?;
        if !current.is_empty() {
            let baseline = Connection::open_in_memory()?;
            baseline.execute_batch(migrations[0])?;
            if current != schema_objects(&baseline)? {
                return Err(MigrationError::InvalidCatalog);
            }
            start = 1;
        }
    }
    if start > 0 {
        check_integrity(connection)?;
        backup(connection)?;
    }

    let transaction = connection.transaction()?;
    transaction.authorizer(Some(migration_statement));
    let applied = migrations[start..]
        .iter()
        .try_for_each(|sql| transaction.execute_batch(sql));
    transaction.authorizer(None::<fn(AuthContext<'_>) -> Authorization>);
    applied?;
    check_integrity(&transaction)?;
    transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
    transaction.pragma_update(None, "user_version", supported)?;
    transaction.commit()?;
    Ok(())
}

fn migration_statement(context: AuthContext<'_>) -> Authorization {
    match context.action {
        AuthAction::Attach { .. }
        | AuthAction::Detach { .. }
        | AuthAction::Pragma { .. }
        | AuthAction::Savepoint { .. }
        | AuthAction::Transaction { .. } => Authorization::Deny,
        _ => Authorization::Allow,
    }
}

fn schema_objects(connection: &Connection) -> Result<Vec<String>, rusqlite::Error> {
    let mut query = connection.prepare(
        "SELECT sql FROM sqlite_schema WHERE substr(name, 1, 7) <> 'sqlite_' ORDER BY type, name",
    )?;
    let rows = query.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|sql| sql.map(|sql| sql.replace("\r\n", "\n")))
        .collect()
}

fn check_integrity(connection: &Connection) -> Result<(), MigrationError> {
    let status: String = connection.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    let invalid_reference = connection
        .query_row("PRAGMA foreign_key_check", [], |_| Ok(()))
        .optional()?
        .is_some();
    if status != "ok" || invalid_reference {
        return Err(MigrationError::InvalidCatalog);
    }
    Ok(())
}

fn copy_database(connection: &Connection) -> Result<Connection, MigrationError> {
    let mut snapshot = Connection::open_in_memory()?;
    let status = Backup::new(connection, &mut snapshot)?.step(-1)?;
    if !matches!(status, StepResult::Done) {
        return Err(MigrationError::IncompleteBackup);
    }
    Ok(snapshot)
}

fn save_backup(
    connection: &Connection,
    destination: BackupDestination<'_, '_>,
) -> Result<(), MigrationError> {
    let snapshot = copy_database(connection)?;
    let bytes = snapshot.serialize(MAIN_DB)?;
    let mut file = create_output(destination.root, destination.name)
        .map_err(|_| MigrationError::UnsafeDestination)?;
    file.write_all(&bytes).map_err(MigrationError::BackupIo)?;
    file.sync_all().map_err(MigrationError::BackupIo)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use source_access::RootRegistry;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    const CONTENTS: &str = "
        INSERT INTO sources VALUES ('s1', 'D:/Source-fictive', 'local');
        INSERT INTO photos VALUES ('p1', 1);
        INSERT INTO contents VALUES ('c1', 12, NULL);
        INSERT INTO files VALUES ('f1', 'p1', 's1', 'c1', 'synthetique.jpg', 'synthetique.jpg', 1);
        INSERT INTO corrections VALUES ('u1', 'p1', 'title', json_quote('Titre à préserver'));
    ";

    fn prototype() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch("PRAGMA foreign_keys = ON")
            .unwrap();
        connection.execute_batch(MIGRATIONS[0]).unwrap();
        connection.execute_batch(CONTENTS).unwrap();
        connection
    }

    fn reopen(bytes: &[u8]) -> Connection {
        let mut connection = Connection::open_in_memory().unwrap();
        connection
            .deserialize_read_exact(MAIN_DB, bytes, bytes.len(), false)
            .unwrap();
        connection
    }

    fn version(connection: &Connection) -> i32 {
        connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap()
    }

    fn correction(connection: &Connection) -> (String, String) {
        connection.query_row(
            "SELECT files.file_id, json_extract(value_json, '$') FROM files JOIN corrections USING (photo_id)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap()
    }

    fn test_directory() -> PathBuf {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let target = manifest.join("target");
        let registry = RootRegistry::new(&[], &[]).unwrap();
        let _manifest_root = registry.writable_root(manifest).unwrap();
        match fs::create_dir(&target) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => panic!("cannot prepare test workspace: {error}"),
        }
        let _target_root = registry.writable_root(&target).unwrap();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = target.join(format!("cat-002-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn opens_a_new_catalog_and_reopens_a_current_snapshot_without_backup() {
        let fresh = migrate_snapshot(None, None).unwrap();
        let current = reopen(&fresh);
        assert_eq!(version(&current), SCHEMA_VERSION);
        assert_eq!(migrate_snapshot(Some(&fresh), None).unwrap(), fresh);
    }

    #[test]
    fn adopts_the_populated_prototype_only_after_creating_a_restorable_backup() {
        let old = prototype();
        let input = old.serialize(MAIN_DB).unwrap();
        assert!(matches!(
            migrate_snapshot(Some(&input), None),
            Err(MigrationError::BackupRequired)
        ));

        let directory = test_directory();
        let registry = RootRegistry::new(&[&directory], &[]).unwrap();
        let root = registry.writable_root(&directory).unwrap();
        let name = "catalog-v0.sqlite3";
        let destination = || BackupDestination { root: &root, name };

        let migrated = migrate_snapshot(Some(&input), Some(destination())).unwrap();
        let current = reopen(&migrated);
        let new = reopen(&migrate_snapshot(None, None).unwrap());
        let backup_bytes = fs::read(directory.join(name)).unwrap();
        let backup = reopen(&backup_bytes);
        assert_eq!(
            schema_objects(&current).unwrap(),
            schema_objects(&new).unwrap()
        );
        assert_eq!(version(&current), SCHEMA_VERSION);
        assert_eq!(version(&backup), 0);
        assert_eq!(correction(&current), correction(&old));
        assert_eq!(correction(&backup), correction(&old));

        assert!(matches!(
            migrate_snapshot(Some(&input), Some(destination())),
            Err(MigrationError::UnsafeDestination)
        ));
        assert_eq!(fs::read(directory.join(name)).unwrap(), backup_bytes);
        assert_eq!(version(&old), 0);
    }

    #[test]
    fn rejects_newer_and_unrelated_snapshots() {
        let newer = reopen(&migrate_snapshot(None, None).unwrap());
        newer
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        let snapshot = newer.serialize(MAIN_DB).unwrap();
        assert!(
            matches!(migrate_snapshot(Some(&snapshot), None), Err(MigrationError::UnsupportedVersion { found, supported }) if found == SCHEMA_VERSION + 1 && supported == SCHEMA_VERSION)
        );
        let unrelated = Connection::open_in_memory().unwrap();
        unrelated
            .execute_batch("CREATE TABLE other (id TEXT)")
            .unwrap();
        assert!(matches!(
            migrate_snapshot(Some(&unrelated.serialize(MAIN_DB).unwrap()), None),
            Err(MigrationError::InvalidCatalog)
        ));
        assert!(matches!(
            migrate_snapshot(Some(b"not a catalog"), None),
            Err(MigrationError::InvalidCatalog)
        ));
    }

    #[test]
    fn rolls_back_a_partial_migration_after_the_previous_version_is_backed_up() {
        let mut previous = prototype();
        previous
            .pragma_update(None, "application_id", APPLICATION_ID)
            .unwrap();
        previous.pragma_update(None, "user_version", 1).unwrap();
        let expected = correction(&previous);
        for invalid_statement in [
            "SELECT * FROM missing;",
            "COMMIT;",
            "ATTACH ':memory:' AS other;",
        ] {
            let script = format!(
                "CREATE TABLE partial (id INTEGER); DELETE FROM corrections; {invalid_statement}"
            );
            let migrations = [MIGRATIONS[0], script.as_str()];
            let mut backup = None;
            let outcome = migrate(&mut previous, &migrations, |connection| {
                backup = Some(copy_database(connection)?);
                Ok(())
            });
            assert!(matches!(outcome, Err(MigrationError::Sqlite(_))));
            assert_eq!(version(&previous), 1);
            assert_eq!(correction(&previous), expected);
            assert!(previous.prepare("SELECT * FROM partial").is_err());
            assert_eq!(correction(&backup.unwrap()), expected);
        }
    }
}
