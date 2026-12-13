//! Types d’accès aux fichiers de Photo Finder.

#[cfg(not(windows))]
compile_error!("Photo Finder cible Windows uniquement.");

use std::fs::File;

mod destination;
mod original;
mod windows_names;

pub use destination::{check_output_destination, check_source_registration};
pub use original::{open_original, OriginalReader, SourceRef};

/// Autorisation opaque réservée à une racine d’écriture validée.
///
/// ```compile_fail,E0451
/// use source_access::WritableRoot;
/// let _ = WritableRoot { _private: () };
/// ```
pub struct WritableRoot {
    _private: (),
}

/// La destination n’a pas pu être établie comme sûre.
#[derive(Debug)]
pub struct UnsafeDestination;

impl std::fmt::Display for UnsafeDestination {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Impossible de confirmer la sûreté de la destination.")
    }
}

impl std::error::Error for UnsafeDestination {}

/// Point d’entrée pour créer une sortie dans une racine validée.
///
/// Toute création reste bloquée jusqu’au contrôle de l’identité de la racine
/// par handle et au maintien de cette identité pendant la création (SEC-005).
///
/// ```compile_fail,E0308
/// use source_access::{create_output, SourceRef};
/// fn write_to_source(source: &SourceRef) {
///     let _ = create_output(source, "export.json");
/// }
/// ```
///
/// ```compile_fail,E0308
/// use source_access::create_output;
/// let _ = create_output("destination", "export.json");
/// ```
///
/// ```compile_fail,E0308
/// use std::path::Path;
/// use source_access::create_output;
/// let _ = create_output(Path::new("destination"), "export.json");
/// ```
pub fn create_output(_root: &WritableRoot, _name: &str) -> Result<File, UnsafeDestination> {
    Err(UnsafeDestination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_is_denied_until_root_identity_can_be_held() {
        let root = WritableRoot { _private: () };
        let error = create_output(&root, "export.json").unwrap_err();
        assert_eq!(
            error.to_string(),
            "Impossible de confirmer la sûreté de la destination."
        );
    }
}
