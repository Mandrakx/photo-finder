use rusqlite::{params, Connection, OptionalExtension, Transaction, MAIN_DB};
use source_access::ApplicationRoot;

use super::{DerivedDatabase, DerivedDatabaseError};

const MAX_IMAGE_BYTES: usize = i32::MAX as usize;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RebuildOutcome {
    AlreadyAvailable,
    Published,
}

/// Écrit uniquement dans la base en mémoire préparée pour le producteur.
pub struct DerivedRows<'a>(&'a Transaction<'a>);

impl DerivedRows<'_> {
    pub fn insert_fingerprint(
        &mut self,
        content_id: &str,
        algorithm_version: &str,
        fingerprint: &[u8],
    ) -> rusqlite::Result<()> {
        self.0.execute(
            "INSERT INTO perceptual_hashes VALUES (?1, ?2, ?3)",
            params![content_id, algorithm_version, fingerprint],
        )?;
        Ok(())
    }

    pub fn insert_index(
        &mut self,
        index_id: &str,
        model_version: &str,
        generation: i64,
        payload: &[u8],
    ) -> rusqlite::Result<()> {
        self.0.execute(
            "INSERT INTO serialized_indexes VALUES (?1, ?2, ?3, ?4)",
            params![index_id, model_version, generation, payload],
        )?;
        Ok(())
    }

    pub fn insert_member(
        &mut self,
        index_id: &str,
        vector_key: i64,
        entity_id: &str,
        revision: i64,
    ) -> rusqlite::Result<()> {
        self.0.execute(
            "INSERT INTO index_members VALUES (?1, ?2, ?3, ?4)",
            params![index_id, vector_key, entity_id, revision],
        )?;
        Ok(())
    }
}

impl DerivedDatabase {
    /// Reconstruit une base absente depuis un producteur appelé par le traitement de fond.
    /// Le producteur peut lire le catalogue par son propre lecteur. Il ne reçoit
    /// qu’un accès aux lignes de dérivé en mémoire.
    pub fn rebuild_missing(
        self,
        root: &ApplicationRoot<'_>,
        produce: impl FnOnce(&mut DerivedRows<'_>) -> rusqlite::Result<()>,
    ) -> Result<RebuildOutcome, DerivedDatabaseError> {
        let name = self.file_name();
        check_sidecars(root, name)?;
        if let Some(bytes) =
            root.read_file(name, MAX_IMAGE_BYTES)
                .map_err(|error| match error.kind() {
                    std::io::ErrorKind::FileTooLarge => {
                        DerivedDatabaseError::ExistingDatabaseRequiresRecovery
                    }
                    _ => DerivedDatabaseError::UnsafeDestination,
                })?
        {
            return match self.verify_image(&bytes) {
                Ok(()) => Ok(RebuildOutcome::AlreadyAvailable),
                Err(DerivedDatabaseError::InvalidDatabase) => {
                    Err(DerivedDatabaseError::ExistingDatabaseRequiresRecovery)
                }
                Err(error) => Err(error),
            };
        }

        let mut connection = Connection::open_in_memory()?;
        connection.pragma_update(None, "foreign_keys", true)?;
        connection.execute_batch(self.schema())?;
        let transaction = connection.transaction()?;
        produce(&mut DerivedRows(&transaction))?;
        transaction.commit()?;
        let image = connection.serialize(MAIN_DB)?;
        self.verify_image(&image)?;
        check_sidecars(root, name)?;
        root.publish_new(name, &image).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                DerivedDatabaseError::UnsafeDestination
            } else {
                DerivedDatabaseError::Io(error)
            }
        })?;
        Ok(RebuildOutcome::Published)
    }

    fn verify_image(self, bytes: &[u8]) -> Result<(), DerivedDatabaseError> {
        if bytes.len() < 100
            || bytes.len() > MAX_IMAGE_BYTES
            || !bytes.starts_with(b"SQLite format 3\0")
            || bytes.get(18..20) != Some(&[1, 1])
        {
            return Err(DerivedDatabaseError::InvalidDatabase);
        }
        let mut reader = Connection::open_in_memory()?;
        reader.deserialize_read_exact(MAIN_DB, bytes, bytes.len(), true)?;
        let snapshot = self.validate_snapshot(&mut reader)?;
        let integrity: String =
            snapshot.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))?;
        let invalid_reference = snapshot
            .query_row("PRAGMA foreign_key_check", [], |_| Ok(()))
            .optional()?
            .is_some();
        if integrity != "ok" || invalid_reference {
            return Err(DerivedDatabaseError::InvalidDatabase);
        }
        Ok(())
    }
}

fn check_sidecars(root: &ApplicationRoot<'_>, name: &str) -> Result<(), DerivedDatabaseError> {
    for suffix in ["-wal", "-shm", "-journal"] {
        root.check_vacant_name(&format!("{name}{suffix}"))
            .map_err(|_| DerivedDatabaseError::UnsafeDestination)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{migrate_snapshot, test_support::test_directory};
    use source_access::{create_output, RootRegistry};
    use std::{fs, io::Write};

    #[test]
    fn limits_existing_application_file_reads_without_changing_the_file() {
        let directory = test_directory();
        let registry = RootRegistry::new(&[&directory], &[]).unwrap();
        let root = registry.application_root(&directory).unwrap();
        let name = "synthetic-derived.sqlite3";
        assert!(root.read_file(name, 3).unwrap().is_none());
        root.publish_new(name, b"data").unwrap();
        assert_eq!(
            root.read_file(name, 3).unwrap_err().kind(),
            std::io::ErrorKind::FileTooLarge
        );
        assert_eq!(
            root.read_file(name, 4).unwrap().as_deref(),
            Some(&b"data"[..])
        );
        assert_eq!(fs::read(directory.join(name)).unwrap(), b"data");
    }

    #[test]
    fn publishes_both_derived_databases_and_preserves_catalog_and_sources() {
        let directory = test_directory();
        let source = test_directory();
        let original = source.join("synthetique.jpg");
        fs::write(&original, b"photo synthetique").unwrap();
        let metadata = original.metadata().unwrap();
        let registry = RootRegistry::new(&[&directory], &[&source]).unwrap();
        assert!(registry.application_root(&source).is_err());
        assert!(registry.application_root(&test_directory()).is_err());
        let writable = registry.writable_root(&directory).unwrap();
        let root = registry.application_root(&directory).unwrap();
        let catalog = migrate_snapshot(None, None).unwrap();
        create_output(&writable, "catalog.sqlite3")
            .unwrap()
            .write_all(&catalog)
            .unwrap();

        use DerivedDatabase::{PerceptualHashes, SerializedIndexes};
        assert_eq!(
            PerceptualHashes
                .rebuild_missing(&root, |rows| rows.insert_fingerprint("c1", "test", &[1, 2]))
                .unwrap(),
            RebuildOutcome::Published
        );
        assert_eq!(
            SerializedIndexes
                .rebuild_missing(&root, |rows| {
                    rows.insert_index("i1", "test", 1, &[3, 4])?;
                    rows.insert_member("i1", 0, "p1", 1)
                })
                .unwrap(),
            RebuildOutcome::Published
        );

        for (database, query, expected) in [
            (
                PerceptualHashes,
                "SELECT hex(fingerprint) FROM perceptual_hashes",
                "0102",
            ),
            (
                SerializedIndexes,
                "SELECT entity_id FROM index_members",
                "p1",
            ),
        ] {
            let path = directory.join(database.file_name());
            let bytes = fs::read(&path).unwrap();
            let mut reader =
                Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .unwrap();
            let snapshot = database.read_snapshot(&mut reader).unwrap();
            assert_eq!(
                snapshot
                    .query_row(query, [], |row| row.get::<_, String>(0))
                    .unwrap(),
                expected
            );
            assert_eq!(
                database
                    .rebuild_missing(&root, |_| panic!("déjà disponible"))
                    .unwrap(),
                RebuildOutcome::AlreadyAvailable
            );
            assert_eq!(fs::read(path).unwrap(), bytes);
        }
        assert_eq!(
            fs::read(directory.join("catalog.sqlite3")).unwrap(),
            catalog
        );
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 3);
        assert_eq!(fs::read_dir(&source).unwrap().count(), 1);
        assert_eq!(fs::read(&original).unwrap(), b"photo synthetique");
        let after = original.metadata().unwrap();
        assert_eq!(metadata.modified().unwrap(), after.modified().unwrap());
        assert_eq!(metadata.permissions(), after.permissions());
    }

    #[test]
    fn failed_producer_leaves_no_file_and_a_concurrent_winner_is_preserved() {
        let directory = test_directory();
        let registry = RootRegistry::new(&[&directory], &[]).unwrap();
        let root = registry.application_root(&directory).unwrap();
        let database = DerivedDatabase::SerializedIndexes;
        assert!(database
            .rebuild_missing(&root, |rows| {
                rows.insert_index("partial", "test", 1, &[1])?;
                rows.insert_member("absent", 1, "p1", 1)
            })
            .is_err());
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);

        let writable = registry.writable_root(&directory).unwrap();
        assert!(matches!(
            database.rebuild_missing(&root, |rows| {
                rows.insert_index("losing", "test", 1, &[1])?;
                let mut winner = create_output(&writable, database.file_name()).unwrap();
                winner.write_all(b"concurrent").unwrap();
                Ok(())
            }),
            Err(DerivedDatabaseError::UnsafeDestination)
        ));
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        assert_eq!(
            fs::read(directory.join(database.file_name())).unwrap(),
            b"concurrent"
        );
    }

    #[test]
    fn refuses_unsafe_or_incompatible_existing_files_before_calling_producer() {
        let database = DerivedDatabase::PerceptualHashes;
        for (bytes, expected) in [
            (b"SQLite format 3\0truncated".to_vec(), "recover"),
            (
                {
                    let connection = Connection::open_in_memory().unwrap();
                    connection.execute_batch(database.schema()).unwrap();
                    connection
                        .execute("UPDATE settings SET minimum_reader_version = 2", [])
                        .unwrap();
                    let image = connection.serialize(MAIN_DB).unwrap().to_vec();
                    image
                },
                "upgrade",
            ),
        ] {
            let directory = test_directory();
            let registry = RootRegistry::new(&[&directory], &[]).unwrap();
            let root = registry.application_root(&directory).unwrap();
            let path = directory.join(database.file_name());
            fs::write(&path, &bytes).unwrap();
            let result = database.rebuild_missing(&root, |_| panic!("fichier occupé"));
            match expected {
                "recover" => assert!(matches!(
                    result,
                    Err(DerivedDatabaseError::ExistingDatabaseRequiresRecovery)
                )),
                _ => assert!(matches!(
                    result,
                    Err(DerivedDatabaseError::UnsupportedVersion {
                        minimum_reader: 2,
                        ..
                    })
                )),
            }
            assert_eq!(fs::read(path).unwrap(), bytes);
            assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        }

        let directory = test_directory();
        let source = test_directory();
        let path = source.join("synthetique.jpg");
        fs::write(&path, b"photo synthetique").unwrap();
        fs::hard_link(&path, directory.join(database.file_name())).unwrap();
        let registry = RootRegistry::new(&[&directory], &[&source]).unwrap();
        let root = registry.application_root(&directory).unwrap();
        assert!(matches!(
            database.rebuild_missing(&root, |_| panic!("lien physique")),
            Err(DerivedDatabaseError::UnsafeDestination)
        ));
        assert_eq!(fs::read(path).unwrap(), b"photo synthetique");
    }
}
