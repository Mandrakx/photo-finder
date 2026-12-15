//! Contrôle d’une base dérivée existante sur la connexion de lecture du moteur.
use rusqlite::{Connection, OptionalExtension, Transaction, MAIN_DB};

use super::{DerivedDatabase, DerivedDatabaseError};

pub(super) const READER_VERSION: i64 = 1;

impl DerivedDatabase {
    /// Valide un instantané et garde sa transaction ouverte pendant la lecture. Le moteur fournit
    /// une connexion dédiée ouverte sur le fichier applicatif dont il a validé
    /// l’identité. Une erreur de lecture ne donne aucun droit de remplacement.
    pub fn read_snapshot(
        self,
        connection: &mut Connection,
    ) -> Result<Transaction<'_>, DerivedDatabaseError> {
        if !connection.is_readonly(MAIN_DB)? {
            return Err(DerivedDatabaseError::ReadOnlyRequired);
        }
        self.validate_snapshot(connection)
    }

    // Utilisé aussi pour l'image désérialisée avec SQLITE_DESERIALIZE_READONLY.
    // SQLite indique le mode du btree, pas le drapeau de désérialisation.
    pub(super) fn validate_snapshot(
        self,
        connection: &mut Connection,
    ) -> Result<Transaction<'_>, DerivedDatabaseError> {
        connection.execute_batch(
            "PRAGMA trusted_schema = OFF; PRAGMA temp_store = MEMORY; PRAGMA query_only = ON;",
        )?;
        let tx = connection.transaction()?;
        // Lire les versions avant toute interprétation du schéma de cette version.
        let settings: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_list WHERE schema='main' AND name='settings' AND type='table')",
            [], |row| row.get(0),
        )?;
        if !settings {
            return Err(DerivedDatabaseError::InvalidDatabase);
        }
        let (schema, minimum_reader): (i64, i64) = tx.query_row(
            "SELECT schema_version, minimum_reader_version FROM main.settings WHERE singleton = 1",
            [], |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?.ok_or(DerivedDatabaseError::InvalidDatabase)?;
        if schema > READER_VERSION || minimum_reader > READER_VERSION {
            return Err(DerivedDatabaseError::UnsupportedVersion {
                schema,
                minimum_reader,
            });
        }
        if schema != 1 || minimum_reader != 1 {
            return Err(DerivedDatabaseError::InvalidDatabase);
        }

        // Les deux bases ont les mêmes versions. Vérifier également leur fonction
        // et les contraintes avant de remettre la connexion au consommateur.
        let reference = Connection::open_in_memory()?;
        reference.execute_batch(self.schema())?;
        if definitions(&tx)? != definitions(&reference)? {
            return Err(DerivedDatabaseError::InvalidDatabase);
        }
        Ok(tx)
    }
}

fn definitions(connection: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut query = connection.prepare(
        "SELECT sql FROM main.sqlite_schema WHERE sql IS NOT NULL AND name NOT GLOB 'sqlite_*' ORDER BY type, name",
    )?;
    let definitions = query
        .query_map([], |row| {
            let sql: String = row.get(0)?;
            Ok(sql.replace("\r\n", "\n"))
        })?
        .collect();
    definitions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::test_directory;
    use rusqlite::OpenFlags;
    use source_access::{create_output, RootRegistry};
    use std::{fs, io::Write};

    #[test]
    fn refuses_writable_connections() {
        let mut connection = Connection::open_in_memory().unwrap();
        let result = DerivedDatabase::PerceptualHashes.read_snapshot(&mut connection);
        assert!(matches!(
            result,
            Err(DerivedDatabaseError::ReadOnlyRequired)
        ));
    }

    #[test]
    fn rejects_a_truncated_database_without_changing_it() {
        let directory = test_directory();
        let registry = RootRegistry::new(&[&directory], &[]).unwrap();
        let root = registry.writable_root(&directory).unwrap();
        let hashes = DerivedDatabase::PerceptualHashes;
        let mut output = create_output(&root, hashes.file_name()).unwrap();
        let bytes = b"SQLite format 3\0truncated";
        output.write_all(bytes).unwrap();
        drop(output);
        let path = directory.join(hashes.file_name());
        let mut connection =
            Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert!(matches!(
            hashes.read_snapshot(&mut connection),
            Err(DerivedDatabaseError::InvalidDatabase)
        ));
        assert_eq!(fs::read(path).unwrap(), bytes);
    }

    #[test]
    fn checks_kind_and_both_versions_without_mutating_the_file() {
        let directory = test_directory();
        let registry = RootRegistry::new(&[&directory], &[]).unwrap();
        let root = registry.writable_root(&directory).unwrap();
        let hashes = DerivedDatabase::PerceptualHashes;
        for (schema, minimum) in [(1_i64, 1_i64), (2, 1), (1, 2), (0, 1)] {
            let input = Connection::open_in_memory().unwrap();
            input.execute_batch(hashes.schema()).unwrap();
            input
                .execute(
                    "UPDATE settings SET schema_version=?1, minimum_reader_version=?2",
                    [schema, minimum],
                )
                .unwrap();
            let bytes = input.serialize(MAIN_DB).unwrap();
            let name = format!("derived-{schema}-{minimum}.sqlite3");
            let path = directory.join(&name);
            let mut file = create_output(&root, &name).unwrap();
            file.write_all(&bytes).unwrap();
            drop(file);
            let open =
                || Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
            let mut connection = open();
            let result = hashes.read_snapshot(&mut connection);
            if schema > 1 || minimum > 1 {
                assert!(
                    matches!(result, Err(DerivedDatabaseError::UnsupportedVersion { schema: s, minimum_reader: m }) if (s,m)==(schema,minimum))
                );
            } else if schema == 0 {
                assert!(matches!(result, Err(DerivedDatabaseError::InvalidDatabase)));
            } else {
                let reader = result.unwrap();
                assert!(reader.execute("DELETE FROM settings", []).is_err());
                assert!(matches!(
                    DerivedDatabase::SerializedIndexes.read_snapshot(&mut open()),
                    Err(DerivedDatabaseError::InvalidDatabase)
                ));
            }
            assert_eq!(fs::read(path).unwrap().as_slice(), &*bytes);
        }
    }
}
