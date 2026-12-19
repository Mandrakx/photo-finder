//! Types d’accès aux fichiers de Photo Finder.

#[cfg(not(windows))]
compile_error!("Photo Finder cible Windows uniquement.");

mod application_file;
mod catalog_files;
mod destination;
mod inventory;
mod network;
mod original;
pub use original::{open_catalog_original, verify_catalog_root};
mod root_registry;
mod windows_access;
mod windows_names;

pub use application_file::ApplicationRoot;
pub use catalog_files::{CatalogFile, CatalogFiles};
pub use destination::{check_output_destination, check_source_registration};
pub use inventory::{InventoryEntry, SourceInventory};
pub use network::{NetworkPath, SmbRoot, SmbRootIdentity};
pub use original::{open_original, OriginalReader, SourceRef};
pub use root_registry::{
    create_output, LocalSourceRegistration, OutputFile, RootRegistry, WritableRoot,
};

/// La destination n’a pas pu être établie comme sûre.
#[derive(Debug)]
pub struct UnsafeDestination;

impl std::fmt::Display for UnsafeDestination {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Impossible de confirmer la sûreté de la destination.")
    }
}

impl std::error::Error for UnsafeDestination {}
