//! Catalogue SQLite local de Photo Finder.

mod migrations;

pub use migrations::{migrate_snapshot, BackupDestination, MigrationError, SCHEMA_VERSION};
