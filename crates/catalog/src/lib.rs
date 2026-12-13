//! Catalogue SQLite local de Photo Finder.

mod connections;
mod migrations;
mod repository;
mod statements;
#[cfg(test)]
mod test_support;

pub use connections::{CatalogConnectionError, CatalogReader, CatalogWriter};
pub use migrations::{migrate_snapshot, BackupDestination, MigrationError, SCHEMA_VERSION};
pub use repository::{
    Analysis, CatalogChange, Correction, FileLocation, FileMetadata, PhotoDetails, PhotoEntry,
    PhotoPage, SourceKind,
};
