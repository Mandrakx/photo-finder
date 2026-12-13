//! Types d’accès aux fichiers de Photo Finder.

mod destination;
mod original;
#[cfg(windows)]
mod root_registry;
#[cfg(windows)]
mod windows_access;
mod windows_names;

pub use destination::{check_output_destination, check_source_registration};
pub use original::{open_original, OriginalReader, SourceRef};
#[cfg(windows)]
pub use root_registry::{create_output, OutputFile, RootRegistry, WritableRoot};

/// La destination n’a pas pu être établie comme sûre.
#[derive(Debug)]
pub struct UnsafeDestination;

impl std::fmt::Display for UnsafeDestination {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Impossible de confirmer la sûreté de la destination.")
    }
}

impl std::error::Error for UnsafeDestination {}
