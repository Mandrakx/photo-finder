use std::fmt;
use std::path::Path;

use rusqlite::{params, Connection};
use source_access::{RootRegistry, UnsafeDestination};

use crate::{CatalogReader, CatalogWriter};

#[derive(Debug)]
pub enum SourceRegistrationError {
    UnsafeDestination,
    InvalidSourceId,
    Sqlite(rusqlite::Error),
}

impl fmt::Display for SourceRegistrationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsafeDestination => UnsafeDestination.fmt(formatter),
            Self::InvalidSourceId => formatter.write_str("L’identifiant de source est invalide."),
            Self::Sqlite(_) => {
                formatter.write_str("L’inscription de la source a échoué dans le catalogue.")
            }
        }
    }
}

impl std::error::Error for SourceRegistrationError {}

impl From<UnsafeDestination> for SourceRegistrationError {
    fn from(_: UnsafeDestination) -> Self {
        Self::UnsafeDestination
    }
}

impl From<rusqlite::Error> for SourceRegistrationError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

struct CatalogSource {
    id: String,
    path: String,
    kind: String,
    identity: Option<Vec<u8>>,
}

impl CatalogReader {
    pub fn registered_local_source_ids(&mut self) -> rusqlite::Result<Vec<String>> {
        self.snapshot(|connection| {
            let mut query = connection.prepare(
                "SELECT s.source_id FROM main.sources s
                 JOIN main.local_source_identities i USING(source_id)
                 WHERE s.kind='local' ORDER BY s.source_id",
            )?;
            let rows = query.query_map([], |row| row.get(0))?;
            rows.collect()
        })
    }

    /// Relit uniquement les sources avant la migration d'un profil Windows v11 ou ultérieur.
    pub fn restore_profile_sources(
        connection: Connection,
        reserved: &[&Path],
    ) -> std::io::Result<RootRegistry> {
        let mut reader = Self::configure_since(connection, 11).map_err(std::io::Error::other)?;
        reader.load_source_registry(reserved).map_err(|error| {
            let kind = match error {
                SourceRegistrationError::UnsafeDestination => std::io::ErrorKind::PermissionDenied,
                _ => std::io::ErrorKind::Other,
            };
            std::io::Error::new(kind, error)
        })
    }

    /// Reconstruit le registre commun du moteur avant toute autorisation d’écriture.
    pub fn load_source_registry(
        &mut self,
        reserved: &[&Path],
    ) -> Result<RootRegistry, SourceRegistrationError> {
        let sources = self.snapshot(|connection| read_sources(connection))?;
        let mut registry = RootRegistry::new(reserved, &[])?;
        for source in sources {
            if source.kind != "local" {
                return Err(SourceRegistrationError::UnsafeDestination);
            }
            let registration = registry.prepare_local_source(Path::new(&source.path))?;
            if source
                .identity
                .is_some_and(|key| key != registration.catalog_key())
            {
                return Err(SourceRegistrationError::UnsafeDestination);
            }
            registration.activate();
        }
        Ok(registry)
    }
}

impl CatalogWriter {
    /// Inscrit une source locale autorisée et renvoie son identifiant courant.
    /// Le moteur fournit un identifiant opaque neuf ainsi que son registre commun.
    pub fn register_local_source(
        &mut self,
        registry: &mut RootRegistry,
        proposed_id: &str,
        path: &Path,
    ) -> Result<String, SourceRegistrationError> {
        if proposed_id.is_empty()
            || proposed_id.len() > 64
            || !proposed_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(SourceRegistrationError::InvalidSourceId);
        }
        let path_text = path
            .to_str()
            .ok_or(SourceRegistrationError::UnsafeDestination)?;
        let registration = registry.prepare_local_source(path)?;
        let identity = registration.catalog_key();
        let id = self.write_checked(|transaction| -> Result<_, SourceRegistrationError> {
            let mut existing = None;
            for source in read_sources(transaction)? {
                if source.kind != "local" {
                    return Err(SourceRegistrationError::UnsafeDestination);
                }
                if registration.matches_existing(Path::new(&source.path), source.identity.as_deref())? {
                    if existing.is_some() {
                        return Err(SourceRegistrationError::UnsafeDestination);
                    }
                    existing = Some(source.id);
                }
            }
            let id = if let Some(id) = existing {
                id
            } else {
                transaction.execute(
                    "INSERT INTO main.sources (source_id, root_path, kind) VALUES (?1, ?2, 'local')",
                    params![proposed_id, path_text],
                )?;
                proposed_id.to_owned()
            };
            transaction.execute(
                "INSERT INTO main.local_source_identities (source_id, root_identity) VALUES (?1, ?2)
                 ON CONFLICT (source_id) DO NOTHING",
                params![id, identity],
            )?;
            Ok(id)
        })?;
        registration.activate();
        Ok(id)
    }
}

fn read_sources(connection: &Connection) -> rusqlite::Result<Vec<CatalogSource>> {
    let mut statement = connection.prepare(
        "SELECT s.source_id, s.root_path, s.kind, i.root_identity FROM main.sources s
         LEFT JOIN main.local_source_identities i ON i.source_id = s.source_id ORDER BY s.source_id",
    )?;
    let sources = statement
        .query_map([], |row| {
            Ok(CatalogSource {
                id: row.get(0)?,
                path: row.get(1)?,
                kind: row.get(2)?,
                identity: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use std::{fs, io::Write};

    use rusqlite::OpenFlags;
    use source_access::create_output;

    use super::*;
    use crate::{migrate_snapshot, test_support::test_directory};

    #[test]
    fn registers_local_sources_by_identity_and_keeps_failures_out_of_the_registry() {
        let directory = test_directory();
        let application = directory.join("app");
        let first = directory.join("source");
        let second = directory.join("autre");
        for path in [&application, &first, &second] {
            fs::create_dir(path).unwrap();
        }
        let before = fs::metadata(&first).unwrap();
        let mut registry = RootRegistry::new(&[&application], &[]).unwrap();
        {
            let root = registry.writable_root(&application).unwrap();
            let mut catalog = create_output(&root, "catalogue.sqlite3").unwrap();
            catalog
                .write_all(&migrate_snapshot(None, None).unwrap())
                .unwrap();
            catalog.sync_all().unwrap();
        }

        let catalog = application.join("catalogue.sqlite3");
        let mut writer = CatalogWriter::configure(
            Connection::open_with_flags(&catalog, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap(),
        )
        .unwrap();
        let mut reader = CatalogReader::configure(
            Connection::open_with_flags(catalog, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
        )
        .unwrap();
        assert_eq!(
            writer
                .register_local_source(&mut registry, "source-1", &first)
                .unwrap(),
            "source-1"
        );
        let alias = directory.join("SOURCE");
        assert_eq!(
            writer
                .register_local_source(&mut registry, "source-2", &alias)
                .unwrap(),
            "source-1"
        );
        assert!(registry.writable_root(&first).is_err());
        assert!(matches!(
            writer.register_local_source(&mut registry, "source-1", &second),
            Err(SourceRegistrationError::Sqlite(_))
        ));
        assert!(registry.writable_root(&second).is_ok());

        for rejected in [
            &application,
            &directory,
            &directory.join("absent"),
            Path::new(r"\\fictif\photos"),
        ] {
            assert!(matches!(
                writer.register_local_source(&mut registry, "autre", rejected),
                Err(SourceRegistrationError::UnsafeDestination)
            ));
        }

        let sources = reader
            .snapshot(|connection| read_sources(connection))
            .unwrap();
        assert_eq!(sources.len(), 1);
        assert!(sources[0].identity.is_some());
        let mut registry = reader.load_source_registry(&[&application]).unwrap();
        assert!(registry.writable_root(&first).is_err());
        assert_eq!(
            writer
                .register_local_source(&mut registry, "redemarrage", &alias)
                .unwrap(),
            "source-1"
        );
        writer
            .write(|connection| {
                connection.execute(
                "INSERT INTO sources (source_id, root_path, kind) VALUES ('ancienne', ?1, 'local')",
                [second.to_str().unwrap()],
            )
            })
            .unwrap();
        assert_eq!(
            writer
                .register_local_source(&mut registry, "seconde", &second)
                .unwrap(),
            "ancienne"
        );
        assert!(registry.writable_root(&second).is_err());
        writer.write(|connection| {
            connection.execute(
                "UPDATE local_source_identities SET root_identity = X'00' WHERE source_id = 'ancienne'",
                [],
            )
        }).unwrap();
        assert!(matches!(
            reader.load_source_registry(&[&application]),
            Err(SourceRegistrationError::UnsafeDestination)
        ));

        let after = fs::metadata(&first).unwrap();
        assert_eq!(after.modified().unwrap(), before.modified().unwrap());
        assert_eq!(after.permissions(), before.permissions());
        assert!(fs::read_dir(first).unwrap().next().is_none());
        assert!(fs::read_dir(second).unwrap().next().is_none());
    }
}
