use std::fmt;
use std::io::{self, Write};

use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, OptionalExtension, MAIN_DB};
use source_access::{create_output, WritableRoot};

use crate::statements::catalog_statements;

pub(crate) const APPLICATION_ID: i32 = 0x5046_4341;
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_initial.sql"),
    include_str!("../migrations/0002_catalog_indexes.sql"),
    include_str!("../migrations/0003_annotation_fts.sql"),
    include_str!("../migrations/0004_background_jobs.sql"),
    include_str!("../migrations/0005_local_source_identities.sql"),
    include_str!("../migrations/0006_virtual_albums.sql"),
    include_str!("../migrations/0007_catalog_exclusions.sql"),
    include_str!("../migrations/0008_catalog_text.sql"),
    include_str!("../migrations/0009_region_notes.sql"),
    include_str!("../migrations/0010_search_keyword_exclusions.sql"),
    include_str!("../migrations/0011_gallery_search.sql"),
    include_str!("../migrations/0012_legacy_photo_people.sql"),
    include_str!("../migrations/0013_face_regions.sql"),
    include_str!("../migrations/0014_backfill_cached_face_regions.sql"),
    include_str!("../migrations/0015_face_confirmation.sql"),
    include_str!("../migrations/0016_rejected_face_people.sql"),
    include_str!("../migrations/0017_face_job_stage.sql"),
    include_str!("../migrations/0018_face_embeddings.sql"),
    include_str!("../migrations/0019_backfill_sface_jobs.sql"),
    include_str!("../migrations/0020_sface_index.sql"),
    include_str!("../migrations/0021_face_separations.sql"),
    include_str!("../migrations/0022_unknown_group_progress.sql"),
    include_str!("../migrations/0023_unknown_groups.sql"),
    include_str!("../migrations/0024_face_run_now.sql"),
    include_str!("../migrations/0025_scheduled_run_now.sql"),
    include_str!("../migrations/0026_backfill_face_match_jobs.sql"),
    include_str!("../migrations/0027_face_match_scores.sql"),
    include_str!("../migrations/0028_hidden_face_regions.sql"),
    include_str!("../migrations/0029_reviewed_face_masks.sql"),
    include_str!("../migrations/0030_arcface_embeddings.sql"),
];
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

/// Applies the bundled migrations to the exclusively held application catalog.
pub fn migrate_profile_catalog(
    connection: &mut Connection,
    backup: BackupDestination<'_, '_>,
) -> Result<(), MigrationError> {
    connection.pragma_update(None, "foreign_keys", true)?;
    migrate(connection, MIGRATIONS, |previous| {
        save_backup(previous, backup)
    })
}

fn migrate(
    connection: &mut Connection,
    migrations: &[&str],
    backup: impl FnOnce(&Connection) -> Result<(), MigrationError>,
) -> Result<(), MigrationError> {
    crate::keywords::register_keyword_key(connection)?;
    let (application_id, version) = catalog_version(connection)?;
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
    catalog_statements(&transaction, || {
        migrations[start..]
            .iter()
            .try_for_each(|sql| transaction.execute_batch(sql))
    })?;
    check_integrity(&transaction)?;
    transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
    transaction.pragma_update(None, "user_version", supported)?;
    transaction.commit()?;
    Ok(())
}

pub(crate) fn catalog_version(connection: &Connection) -> rusqlite::Result<(i32, i32)> {
    let application_id = connection.pragma_query_value(None, "application_id", |row| row.get(0))?;
    let version = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    Ok((application_id, version))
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

pub(crate) fn copy_database(connection: &Connection) -> Result<Connection, MigrationError> {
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
    // SQLite's backup API has copied all committed WAL pages. Publish this
    // standalone snapshot in rollback mode so read-only restore needs no WAL.
    file.write_all(&bytes[..18])
        .and_then(|_| file.write_all(&[1, 1]))
        .and_then(|_| file.write_all(&bytes[20..]))
        .map_err(MigrationError::BackupIo)?;
    file.sync_all().map_err(MigrationError::BackupIo)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::test_directory;
    use source_access::RootRegistry;
    use std::fs;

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

    #[test]
    fn opens_a_new_catalog_and_reopens_a_current_snapshot_without_backup() {
        let fresh = migrate_snapshot(None, None).unwrap();
        let current = reopen(&fresh);
        assert_eq!(version(&current), SCHEMA_VERSION);
        assert_eq!(migrate_snapshot(Some(&fresh), None).unwrap(), fresh);
    }

    #[test]
    fn arcface_publication_preserves_version_29_confirmations_and_sface_vectors() {
        use crate::CatalogWriter;

        let mut db = prototype();
        migrate(&mut db, &MIGRATIONS[..29], |_| Ok(())).unwrap();
        db.execute_batch(
            "INSERT INTO face_regions VALUES
               ('old','p1','f1',1,'c1','yunet','2023mar',0,0.1,0.2,0.3,0.4,0.95),
               ('new','p1','f1',1,'c1','scrfd','fixture-v1',0,0.1,0.2,0.3,0.4,0.94),
               ('hidden','p1','f1',1,'c1','scrfd','fixture-v1',1,0.6,0.2,0.3,0.4,0.95);
             INSERT INTO hidden_face_regions(face_id) VALUES ('hidden');
             INSERT INTO people VALUES ('one','Camille');
             INSERT INTO confirmed_face_people VALUES ('old','one');",
        )
        .unwrap();
        let original = [0.25f32.to_le_bytes(); 128].concat();
        db.execute(
            "INSERT INTO face_embeddings VALUES ('old',?1,?2)",
            (crate::SFACE_GENERATION, &original),
        )
        .unwrap();
        migrate(&mut db, MIGRATIONS, |_| Ok(())).unwrap();
        let path = test_directory().join("catalogue.sqlite3");
        fs::write(&path, db.serialize(MAIN_DB).unwrap().as_ref()).unwrap();
        let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
        let digest = [7; 32];
        assert!(writer
            .store_arcface_embedding("hidden", "fixture-v1", &digest, "align-v1", &[1.; 512])
            .is_err());
        assert!(writer
            .store_arcface_embedding("old", "fixture-v1", &digest, "align-v1", &[1.; 512])
            .is_err());
        assert!(writer
            .store_arcface_embedding("new", "obsolete", &digest, "align-v1", &[1.; 512])
            .is_err());
        writer
            .store_arcface_embedding("new", "fixture-v1", &digest, "align-v1", &[1.; 512])
            .unwrap();
        writer
            .store_arcface_embedding("new", "fixture-v1", &digest, "align-v1", &[2.; 512])
            .unwrap();
        let next_digest = [8; 32];
        writer
            .store_arcface_embedding("new", "fixture-v1", &next_digest, "align-v1", &[3.; 512])
            .unwrap();
        drop(writer);

        let db = Connection::open(path).unwrap();
        let (person, vector): (String, Vec<u8>) = db
            .query_row(
                "SELECT display_name,vector FROM confirmed_face_people JOIN people USING(person_id)
             JOIN face_embeddings USING(face_id) WHERE face_id='old' AND generation=?1",
                [crate::SFACE_GENERATION],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!((person.as_str(), vector), ("Camille", original));
        let vector: Vec<u8> = db.query_row(
            "SELECT vector FROM arcface_embeddings JOIN face_regions USING(face_id)
             WHERE face_id='new' AND model_version='fixture-v1' AND weights_sha256=?1 AND alignment_version='align-v1'",
            [&digest[..]], |row| row.get(0),
        ).unwrap();
        assert_eq!(vector, [1f32.to_le_bytes(); 512].concat());
        let next: Vec<u8> = db.query_row(
            "SELECT vector FROM arcface_embeddings WHERE face_id='new' AND weights_sha256=?1 AND alignment_version='align-v1'",
            [&next_digest[..]], |row| row.get(0),
        ).unwrap();
        assert_eq!(next, [3f32.to_le_bytes(); 512].concat());
    }

    #[test]
    fn upgrades_face_progress_and_preserves_a_manual_pause() {
        use crate::{CatalogReader, CatalogWriter, JobSpec, JobStage, JobState};

        let mut db = prototype();
        migrate(&mut db, &MIGRATIONS[..16], |_| Ok(())).unwrap();
        db.execute_batch(
            "INSERT INTO background_jobs
             (job_id, source_id, operation, target_id, target_revision, configuration,
              state, completed, total, sequence, attempts) VALUES
             ('paused','s1','faces','f1',1,'cpu','paused',0,NULL,3,1),
             ('done','s1','faces','f2',1,'cpu','completed',1,1,6,2),
             ('index','s1','indexation','source',1,'v1','queued',0,NULL,1,0);",
        )
        .unwrap();
        migrate(&mut db, MIGRATIONS, |_| Ok(())).unwrap();
        let directory = test_directory();
        let path = directory.join("migrated.sqlite3");
        fs::write(&path, db.serialize(MAIN_DB).unwrap().as_ref()).unwrap();
        let mut writer = CatalogWriter::configure(Connection::open(&path).unwrap()).unwrap();
        let mut reader = CatalogReader::configure(
            Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
        )
        .unwrap();
        let paused = reader.job("paused").unwrap().unwrap();
        assert_eq!(paused.checkpoint.state, JobState::Paused);
        assert_eq!(paused.checkpoint.stage, JobStage::Analysis);
        assert_eq!(paused.checkpoint.total, Some(1));
        assert_eq!((paused.sequence, paused.attempts), (4, 1));
        let done = reader.job("done").unwrap().unwrap();
        assert_eq!(done.checkpoint.state, JobState::Completed);
        assert_eq!(done.checkpoint.stage, JobStage::Analysis);
        assert_eq!(
            (done.checkpoint.completed, done.checkpoint.total),
            (1, Some(1))
        );
        assert_eq!((done.sequence, done.attempts), (7, 2));
        let index = reader.job("index").unwrap().unwrap();
        assert_eq!(index.checkpoint.stage, JobStage::Discovery);
        assert_eq!((index.sequence, index.checkpoint.total), (1, None));

        assert_eq!(writer.enqueue_job(&paused.spec).unwrap(), paused);
        let next = writer
            .enqueue_job(&JobSpec {
                job_id: "new".into(),
                target_revision: 2,
                ..paused.spec
            })
            .unwrap();
        assert_eq!(next.checkpoint.state, JobState::Queued);
        assert_eq!(next.checkpoint.stage, JobStage::Analysis);
        assert_eq!(
            (next.checkpoint.completed, next.checkpoint.total),
            (0, Some(1))
        );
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
    fn adds_indexes_to_a_version_one_catalog_without_losing_associations() {
        let previous = prototype();
        previous
            .pragma_update(None, "application_id", APPLICATION_ID)
            .unwrap();
        previous.pragma_update(None, "user_version", 1).unwrap();
        let bytes = previous.serialize(MAIN_DB).unwrap();

        let directory = test_directory();
        let registry = RootRegistry::new(&[&directory], &[]).unwrap();
        let root = registry.writable_root(&directory).unwrap();
        let name = "catalog-v1.sqlite3";
        let migrated =
            migrate_snapshot(Some(&bytes), Some(BackupDestination { root: &root, name })).unwrap();
        let current = reopen(&migrated);
        let new = reopen(&migrate_snapshot(None, None).unwrap());
        let backup = reopen(&fs::read(directory.join(name)).unwrap());

        assert_eq!(version(&current), SCHEMA_VERSION);
        assert_eq!(
            schema_objects(&current).unwrap(),
            schema_objects(&new).unwrap()
        );
        assert_eq!(version(&backup), 1);
        assert_eq!(
            schema_objects(&backup).unwrap(),
            schema_objects(&previous).unwrap()
        );
        assert_eq!(correction(&current), correction(&previous));
        assert_eq!(correction(&backup), correction(&previous));
    }

    #[test]
    fn preserves_legacy_photo_links_by_person_id_across_v11_upgrade() {
        let mut previous = prototype();
        migrate(&mut previous, &MIGRATIONS[..11], |_| Ok(())).unwrap();
        previous
            .execute_batch(
                "INSERT INTO people VALUES ('one', 'Camille'), ('two', 'Camille');
                 INSERT INTO photo_people VALUES ('p1', 'one'), ('p1', 'two');",
            )
            .unwrap();

        let mut backup = None;
        migrate(&mut previous, &MIGRATIONS[..12], |connection| {
            backup = Some(copy_database(connection)?);
            Ok(())
        })
        .unwrap();
        let restored = reopen(&previous.serialize(MAIN_DB).unwrap());
        let backup = backup.unwrap();
        assert_eq!(version(&backup), 11);
        assert_eq!(version(&restored), 12);
        let links = "SELECT pp.person_id FROM photo_people pp JOIN people USING (person_id)
                     WHERE photo_id = 'p1' AND display_name = 'Camille' ORDER BY pp.person_id";
        let historical = "SELECT person_id FROM legacy_photo_people WHERE photo_id = 'p1'
                          ORDER BY person_id";
        for (database, query) in [
            (&backup, links),
            (&restored, links),
            (&restored, historical),
        ] {
            let ids = database
                .prepare(query)
                .unwrap()
                .query_map([], |row| row.get::<_, String>(0))
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap();
            assert_eq!(ids, ["one", "two"]);
        }
    }

    #[test]
    fn assigns_persistent_ids_to_cached_yunet_regions_on_v12_upgrade() {
        let mut previous = prototype();
        migrate(&mut previous, &MIGRATIONS[..12], |_| Ok(())).unwrap();
        previous
            .execute_batch(
                r#"
            UPDATE files SET file_revision = 3 WHERE file_id = 'f1';
            INSERT INTO analyses VALUES ('a1','c1','faces','yunet','2023mar',
                '{"faces":[{"x":0.1,"y":0.2,"width":0.3,"height":0.4,"score":0.95},
                           {"x":0.6,"y":0.3,"width":0.2,"height":0.5,"score":0.75}]}');
        "#,
            )
            .unwrap();
        migrate(&mut previous, MIGRATIONS, |backup| {
            assert_eq!(version(backup), 12);
            Ok(())
        })
        .unwrap();

        let regions = |db: &Connection| {
            db.prepare(
                "SELECT face_id, detection_index, x, y, width, height, score FROM face_regions
                 WHERE photo_id='p1' AND file_id='f1' AND file_revision=3 AND content_id='c1'
                   AND model_id='yunet' AND model_version='2023mar' ORDER BY detection_index",
            )
            .unwrap()
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    [
                        row.get::<_, f64>(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ],
                ))
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
        };
        let before = regions(&previous);
        assert_eq!(before.len(), 2);
        assert_ne!(before[0].0, before[1].0);
        assert_eq!((before[0].1, before[0].2), (0, [0.1, 0.2, 0.3, 0.4, 0.95]));
        assert_eq!((before[1].1, before[1].2), (1, [0.6, 0.3, 0.2, 0.5, 0.75]));
        let snapshot = previous.serialize(MAIN_DB).unwrap();
        assert_eq!(
            regions(&reopen(&migrate_snapshot(Some(&snapshot), None).unwrap())),
            before
        );
    }

    #[test]
    fn backfills_cached_regions_for_a_v13_copy_and_keeps_existing_ids() {
        let mut db = prototype();
        migrate(&mut db, &MIGRATIONS[..12], |_| Ok(())).unwrap();
        db.execute_batch(
            r#"INSERT INTO analyses VALUES ('a1','c1','faces','yunet','2023mar',
                '{"faces":[{"x":0.1,"y":0.2,"width":0.3,"height":0.4,"score":0.95}]}');"#,
        )
        .unwrap();
        migrate(&mut db, &MIGRATIONS[..13], |_| Ok(())).unwrap();
        let regions = |db: &Connection| {
            db.prepare("SELECT file_id, file_revision, face_id FROM face_regions ORDER BY file_id")
                .unwrap()
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        };
        let existing = regions(&db);
        assert_eq!(existing.len(), 1);
        db.execute_batch(
            "INSERT INTO photos VALUES ('p2', 1);
             INSERT INTO files VALUES ('f2','p2','s1','c1','copie.jpg','copie.jpg',4);",
        )
        .unwrap();
        migrate(&mut db, MIGRATIONS, |backup| {
            assert_eq!(version(backup), 13);
            assert_eq!(regions(backup), existing);
            Ok(())
        })
        .unwrap();
        let repaired = regions(&db);
        assert_eq!(repaired.len(), 2);
        assert_eq!(repaired[0], existing[0]);
        assert_eq!((&*repaired[1].0, repaired[1].1), ("f2", 4));
        assert_ne!(repaired[1].2, existing[0].2);
        let snapshot = db.serialize(MAIN_DB).unwrap();
        assert_eq!(
            regions(&reopen(&migrate_snapshot(Some(&snapshot), None).unwrap())),
            repaired
        );
    }

    #[test]
    fn backfills_only_missing_sface_work_from_v18() {
        let mut db = prototype();
        migrate(&mut db, &MIGRATIONS[..12], |_| Ok(())).unwrap();
        let point = serde_json::json!({"x": 0.3, "y": 0.4});
        let face = serde_json::json!({"x":0.1,"y":0.1,"width":0.2,"height":0.3,"score":0.95,
            "landmarks":{"right_eye":point,"left_eye":point,"nose":point,
                         "right_mouth":point,"left_mouth":point}});
        let mut incomplete = face.clone();
        incomplete["landmarks"]["nose"]["y"] = serde_json::Value::Null;
        let payload = serde_json::json!({"faces":[face, face, incomplete]}).to_string();
        db.execute(
            "INSERT INTO analyses VALUES ('a1','c1','faces','yunet','2023mar',?1)",
            [payload],
        )
        .unwrap();
        db.execute_batch(
            "INSERT INTO photos VALUES ('p2', 1);
            INSERT INTO files VALUES ('f2','p2','s1','c1','copie.jpg','copie.jpg',4);",
        )
        .unwrap();
        migrate(&mut db, &MIGRATIONS[..18], |_| Ok(())).unwrap();
        let generation = crate::face_embeddings::GENERATION;
        db.execute(
            "INSERT INTO face_embeddings SELECT face_id, ?1, zeroblob(512) FROM face_regions
                    WHERE file_id='f1' AND detection_index=0",
            [generation],
        )
        .unwrap();
        db.execute(
            "INSERT INTO background_jobs
            (job_id,source_id,operation,target_id,target_revision,configuration,state,stage,total)
            VALUES ('paused','s1','sface','f2',4,?1,'paused','analysis',2)",
            [generation],
        )
        .unwrap();
        migrate(&mut db, MIGRATIONS, |previous| {
            assert_eq!(version(previous), 18);
            Ok(())
        })
        .unwrap();
        let bytes = db.serialize(MAIN_DB).unwrap();
        let reopened = reopen(&migrate_snapshot(Some(&bytes), None).unwrap());
        let mut jobs = reopened
            .prepare(
                "SELECT target_id, target_revision, state, total FROM background_jobs
            WHERE operation='sface' AND configuration=?1 ORDER BY target_id",
            )
            .unwrap();
        let rows = jobs
            .query_map([generation], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(
            rows,
            [
                ("f1".into(), 1, "queued".into(), 1),
                ("f2".into(), 4, "paused".into(), 2)
            ]
        );
    }

    #[test]
    fn backfills_missing_face_match_jobs_from_v25() {
        let mut db = prototype();
        migrate(&mut db, &MIGRATIONS[..25], |_| Ok(())).unwrap();
        db.execute_batch(
            "INSERT INTO people VALUES ('camille','Camille');
             UPDATE photos SET annotation_revision=4 WHERE photo_id='p1';
             INSERT INTO face_regions VALUES
               ('legacy','p1','f1',1,'c1','yunet','2023mar',0,0,0,.2,.2,1),
               ('existing','p1','f1',1,'c1','yunet','2023mar',1,0,0,.2,.2,1),
               ('unknown','p1','f1',1,'c1','yunet','2023mar',2,0,0,.2,.2,1),
               ('obsolete','p1','f1',2,'c1','yunet','2023mar',0,0,0,.2,.2,1);
             INSERT INTO confirmed_face_people VALUES
               ('legacy','camille'),('existing','camille'),('obsolete','camille');",
        )
        .unwrap();
        db.execute(
            "INSERT INTO background_jobs
             (job_id,source_id,operation,target_id,target_revision,configuration,state,sequence)
             VALUES ('keep','s1','face-match','existing',3,?1,'paused',7)",
            [crate::SFACE_GENERATION],
        )
        .unwrap();
        migrate(&mut db, MIGRATIONS, |previous| {
            assert_eq!(version(previous), 25);
            Ok(())
        })
        .unwrap();
        let bytes = db.serialize(MAIN_DB).unwrap();
        let reopened = reopen(&migrate_snapshot(Some(&bytes), None).unwrap());
        let (total, added, preserved): (i64, i64, i64) = reopened
            .query_row(
                "SELECT count(*),
                    sum(target_id='legacy' AND target_revision=4 AND configuration=?1
                        AND source_id='s1' AND state='queued' AND attempts=0),
                    sum(job_id='keep' AND target_id='existing' AND target_revision=3
                        AND state='paused' AND sequence=7)
                 FROM background_jobs WHERE operation='face-match'",
                [crate::SFACE_GENERATION],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!((total, added, preserved), (2, 1, 1));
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
    fn creates_the_search_index_for_a_populated_version_two_catalog() {
        let mut previous = prototype();
        migrate(&mut previous, &MIGRATIONS[..2], |_| Ok(())).unwrap();
        migrate(&mut previous, MIGRATIONS, |backup| {
            assert_eq!(version(backup), 2);
            assert_eq!(correction(backup).1, "Titre à préserver");
            Ok(())
        })
        .unwrap();
        let photo_id: String = previous
            .query_row(
                "SELECT d.photo_id FROM photo_annotation_fts AS f
                 JOIN photo_annotation_text AS d ON d.document_id = f.rowid
                 WHERE f.text_value MATCH ?1",
                ["preserver"],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(photo_id, "p1");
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
    #[test]
    fn v10_upgrade_indexes_existing_camera_and_confirmed_keywords() {
        let mut connection = prototype();
        migrate(&mut connection, &MIGRATIONS[..10], |_| Ok(())).unwrap();
        connection
            .execute(
                "INSERT INTO file_metadata(file_id,file_revision,extracted_json)
            VALUES('f1',1,?1)",
                [r#"{"model":"Éclair","keywords":["Été","Rejeté"]}"#],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO corrections VALUES('ex','p1','keyword_exclusions',?1)",
                [r#"["Rejeté"]"#],
            )
            .unwrap();
        let original = connection.serialize(MAIN_DB).unwrap().to_vec();
        let dir = test_directory();
        let registry = RootRegistry::new(&[], &[]).unwrap();
        let root = registry.writable_root(&dir).unwrap();
        assert!(matches!(
            migrate_snapshot(Some(&original), None),
            Err(MigrationError::BackupRequired)
        ));
        let upgraded = migrate_snapshot(
            Some(&original),
            Some(BackupDestination {
                root: &root,
                name: "v10.sqlite",
            }),
        )
        .unwrap();
        let backup = reopen(&fs::read(dir.join("v10.sqlite")).unwrap());
        assert_eq!(version(&backup), 10);
        let current = reopen(&upgraded);
        assert_eq!(correction(&current), correction(&backup));
        let found:i64=current.query_row("SELECT count(*) FROM photo_annotation_fts WHERE photo_annotation_fts MATCH 'eclair'",[],|r|r.get(0)).unwrap();
        assert_eq!(found, 1);
        let labels: Vec<String> = current
            .prepare("SELECT label FROM gallery_keywords WHERE photo_id='p1'")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(labels, ["Été"]);
    }
}
