//! Types d’accès aux fichiers de Photo Finder.

use std::fs::File;

/// Référence opaque à un original, destinée aux opérations de lecture.
///
/// ```compile_fail,E0451
/// use source_access::SourceRef;
/// let _ = SourceRef { _private: () };
/// ```
pub struct SourceRef {
    _private: (),
}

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
/// Toute création est refusée tant que la validation des racines et des noms
/// n’est pas disponible. Aucun constructeur public ne délivre ces autorisations.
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
    fn output_is_denied_until_root_validation_exists() {
        let root = WritableRoot { _private: () };
        let error = create_output(&root, "export.json").unwrap_err();
        assert_eq!(
            error.to_string(),
            "Impossible de confirmer la sûreté de la destination."
        );
    }
}
