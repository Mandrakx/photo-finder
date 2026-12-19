use std::fmt;
use std::time::Duration;

use rusqlite::{Connection, Transaction, TransactionBehavior, MAIN_DB};

use crate::migrations::{catalog_version, APPLICATION_ID, SCHEMA_VERSION};
use crate::statements::catalog_statements;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub enum CatalogConnectionError {
    InvalidCatalog,
    InvalidAccessMode,
    WalUnavailable,
    Sqlite(rusqlite::Error),
}

impl fmt::Display for CatalogConnectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidCatalog => "La connexion ne correspond pas au catalogue courant.",
            Self::InvalidAccessMode => "Le mode d’accès au catalogue est incorrect.",
            Self::WalUnavailable => "Le journal WAL du catalogue est indisponible.",
            Self::Sqlite(_) => "La configuration du catalogue SQLite a échoué.",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for CatalogConnectionError {}

impl From<rusqlite::Error> for CatalogConnectionError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub struct CatalogWriter(Connection);

impl CatalogWriter {
    /// Configure une connexion ouverte par le moteur sur son catalogue local validé.
    /// Cette fonction ne choisit aucun chemin. Le moteur vérifie l’identité de la base
    /// et de ses fichiers auxiliaires avant d’ouvrir la connexion.
    pub fn configure(connection: Connection) -> Result<Self, CatalogConnectionError> {
        configure_common(&connection, false, SCHEMA_VERSION)?;
        let mode: String =
            connection.query_row("PRAGMA main.journal_mode = WAL", [], |row| row.get(0))?;
        require_wal(&mode)?;
        connection.pragma_update(None, "synchronous", "FULL")?;
        Ok(Self(connection))
    }

    /// Exécute une écriture courte dans une transaction qui réserve le verrou d’écriture.
    pub fn write<T>(
        &mut self,
        change: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T>,
    ) -> rusqlite::Result<T> {
        self.write_checked(change)
    }

    pub(crate) fn write_checked<T, E: From<rusqlite::Error>>(
        &mut self,
        change: impl FnOnce(&Transaction<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let value = catalog_statements(&transaction, || {
            let value = change(&transaction)?;
            transaction.execute_batch(include_str!("statements/refresh_photo_context.sql"))?;
            Ok::<T, E>(value)
        })?;
        transaction.commit()?;
        Ok(value)
    }
}

pub struct CatalogReader(Connection);

impl CatalogReader {
    pub(crate) fn backup_connection(&self) -> Result<Connection, crate::MigrationError> {
        crate::migrations::copy_database(&self.0)
    }

    /// Configure une connexion ouverte en lecture seule sur le catalogue local validé.
    pub fn configure(connection: Connection) -> Result<Self, CatalogConnectionError> {
        Self::configure_since(connection, SCHEMA_VERSION)
    }

    pub(crate) fn configure_since(
        connection: Connection,
        minimum_version: i32,
    ) -> Result<Self, CatalogConnectionError> {
        configure_common(&connection, true, minimum_version)?;
        let mode: String = connection.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
        require_wal(&mode)?;
        connection.pragma_update(None, "query_only", true)?;
        Ok(Self(connection))
    }

    /// Exécute plusieurs lectures sur le même état validé du catalogue.
    pub fn snapshot<T>(
        &mut self,
        read: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T>,
    ) -> rusqlite::Result<T> {
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Deferred)?;
        let value = catalog_statements(&transaction, || read(&transaction))?;
        transaction.commit()?;
        Ok(value)
    }
}

fn configure_common(
    connection: &Connection,
    readonly: bool,
    minimum_version: i32,
) -> Result<(), CatalogConnectionError> {
    if !connection.is_autocommit() || connection.is_readonly(MAIN_DB)? != readonly {
        return Err(CatalogConnectionError::InvalidAccessMode);
    }
    let external_databases: i64 = connection.query_row(
        "SELECT count(*) FROM pragma_database_list WHERE name NOT IN ('main', 'temp')",
        [],
        |row| row.get(0),
    )?;
    let (id, version) = catalog_version(connection)?;
    if external_databases != 0
        || id != APPLICATION_ID
        || !(minimum_version..=SCHEMA_VERSION).contains(&version)
    {
        return Err(CatalogConnectionError::InvalidCatalog);
    }
    connection.busy_timeout(BUSY_TIMEOUT)?;
    crate::keywords::register_keyword_key(connection)?;
    crate::face_embeddings::register_cosine(connection)?;
    connection.execute_batch(
        "PRAGMA trusted_schema = OFF; PRAGMA temp_store = MEMORY; PRAGMA foreign_keys = ON; PRAGMA read_uncommitted = OFF;",
    )?;
    Ok(())
}

fn require_wal(mode: &str) -> Result<(), CatalogConnectionError> {
    if mode.eq_ignore_ascii_case("wal") {
        Ok(())
    } else {
        Err(CatalogConnectionError::WalUnavailable)
    }
}

#[cfg(test)]
mod tests;
