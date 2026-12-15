//! Accès aux deux bases SQLite recalculables du stockage applicatif.
mod reader;
mod rebuild;

pub use rebuild::{DerivedRows, RebuildOutcome};

use std::fmt;
use std::io::{self, Write};

use rusqlite::{Connection, MAIN_DB};
use source_access::{create_output, WritableRoot};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DerivedDatabase {
    PerceptualHashes,
    SerializedIndexes,
}

impl DerivedDatabase {
    pub fn file_name(self) -> &'static str {
        match self {
            Self::PerceptualHashes => "perceptual-hashes.sqlite3",
            Self::SerializedIndexes => "serialized-indexes.sqlite3",
        }
    }

    fn schema(self) -> &'static str {
        match self {
            Self::PerceptualHashes => include_str!("../derived/perceptual-hashes.sql"),
            Self::SerializedIndexes => include_str!("../derived/serialized-indexes.sql"),
        }
    }

    /// Initialise une base absente dans la racine applicative validée par le moteur.
    /// Un fichier déjà présent, même incomplet, reste réservé au parcours de récupération.
    pub fn create(self, root: &WritableRoot<'_>) -> Result<(), DerivedDatabaseError> {
        let connection = Connection::open_in_memory()?;
        connection.execute_batch(self.schema())?;
        let image = connection.serialize(MAIN_DB)?;
        let mut output = create_output(root, self.file_name())
            .map_err(|_| DerivedDatabaseError::UnsafeDestination)?;
        output.write_all(&image)?;
        output.sync_all()?;
        Ok(())
    }
}

#[derive(Debug)]
pub enum DerivedDatabaseError {
    ReadOnlyRequired,
    InvalidDatabase,
    UnsupportedVersion { schema: i64, minimum_reader: i64 },
    ExistingDatabaseRequiresRecovery,
    UnsafeDestination,
    Sqlite(rusqlite::Error),
    Io(io::Error),
}

impl fmt::Display for DerivedDatabaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion { schema, minimum_reader } => write!(
                formatter, "La base dérivée exige une application plus récente (schéma {schema}, lecteur minimal {minimum_reader}, version prise en charge {}).", reader::READER_VERSION
            ),
            Self::ReadOnlyRequired => formatter.write_str("La vérification exige une connexion en lecture seule."),
            Self::InvalidDatabase => formatter.write_str("La base dérivée est illisible ou son schéma est incompatible."),
            Self::ExistingDatabaseRequiresRecovery => formatter.write_str("La base dérivée existante doit être récupérée par un parcours qui garantit son identité jusqu’au remplacement."),
            Self::UnsafeDestination => formatter.write_str("Impossible de créer la base dérivée à cette destination."),
            Self::Sqlite(_) => formatter.write_str("SQLite ne peut pas accéder à la base dérivée."),
            Self::Io(_) => formatter.write_str("L’écriture de la base dérivée est incomplète."),
        }
    }
}

impl std::error::Error for DerivedDatabaseError {}

impl From<rusqlite::Error> for DerivedDatabaseError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase) => {
                Self::InvalidDatabase
            }
            _ => Self::Sqlite(error),
        }
    }
}

impl From<io::Error> for DerivedDatabaseError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{migrate_snapshot, test_support::test_directory};
    use source_access::RootRegistry;
    use std::fs;

    #[test]
    fn keeps_derived_data_in_independent_files_and_preserves_existing_files() {
        let directory = test_directory();
        let registry = RootRegistry::new(&[&directory], &[]).unwrap();
        let root = registry.writable_root(&directory).unwrap();
        let catalog = migrate_snapshot(None, None).unwrap();
        let mut reference = create_output(&root, "catalog.sqlite3").unwrap();
        reference.write_all(&catalog).unwrap();
        drop(reference);

        for (database, table, other_table) in [
            (
                DerivedDatabase::PerceptualHashes,
                "perceptual_hashes",
                "serialized_indexes",
            ),
            (
                DerivedDatabase::SerializedIndexes,
                "serialized_indexes",
                "perceptual_hashes",
            ),
        ] {
            database.create(&root).unwrap();
            let path = directory.join(database.file_name());
            let bytes = fs::read(&path).unwrap();
            let mut reader = Connection::open_in_memory().unwrap();
            reader
                .deserialize_read_exact(MAIN_DB, bytes.as_slice(), bytes.len(), true)
                .unwrap();
            assert!(reader.table_exists(None, table).unwrap());
            for absent in [other_table, "corrections", "photos"] {
                assert!(!reader.table_exists(None, absent).unwrap());
            }
            assert!(matches!(
                database.create(&root),
                Err(DerivedDatabaseError::UnsafeDestination)
            ));
            assert_eq!(fs::read(path).unwrap(), bytes);
        }
        assert_eq!(
            fs::read(directory.join("catalog.sqlite3")).unwrap(),
            catalog
        );
    }
}
