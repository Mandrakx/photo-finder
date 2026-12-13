use std::ffi::OsStr;
use std::path::Path;

use crate::{windows_access::DirectoryChain, windows_names::is_simple_name, UnsafeDestination};

/// Vérifie une proposition de sortie par rapport à toutes les sources enregistrées.
/// La racine doit être un répertoire existant et le nom de sortie doit être libre.
/// Ce contrôle préliminaire ne crée rien et ne délivre aucune autorisation d’écriture.
pub fn check_output_destination(
    root: &Path,
    name: &str,
    source_roots: &[&Path],
) -> Result<(), UnsafeDestination> {
    if !is_simple_name(name) {
        return Err(UnsafeDestination);
    }

    let root = DirectoryChain::open(root).map_err(|_| UnsafeDestination)?;
    check_separation(&root, source_roots)?;
    root.check_vacant_name(OsStr::new(name))
        .map_err(|_| UnsafeDestination)
}

/// Vérifie une proposition de source par rapport à tous les espaces d’écriture réservés.
/// Le résultat doit encore être confirmé par le contrôle d’identité de la source.
pub fn check_source_registration(
    source_root: &Path,
    writable_roots: &[&Path],
) -> Result<(), UnsafeDestination> {
    let source = DirectoryChain::open(source_root).map_err(|_| UnsafeDestination)?;
    check_separation(&source, writable_roots)
}

fn check_separation(root: &DirectoryChain, others: &[&Path]) -> Result<(), UnsafeDestination> {
    for other in others {
        let other = DirectoryChain::open(other).map_err(|_| UnsafeDestination)?;
        if root.overlaps(&other) {
            return Err(UnsafeDestination);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const FREE_NAME: &str = "sortie-synthetique-inexistante.json";

    fn crate_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    fn keeps_separate_roots_eligible_without_creating_output() {
        let root = crate_path("src");
        let source = crate_path("tests/fixtures");
        assert!(check_output_destination(&root, FREE_NAME, &[&source]).is_ok());
        assert!(check_source_registration(&source, &[&root]).is_ok());
        assert!(!root.join(FREE_NAME).try_exists().unwrap());
    }

    #[test]
    fn denies_equal_and_nested_roots_for_output_and_registration() {
        let outer = crate_path("tests");
        let inner = crate_path("tests/fixtures");
        for (root, source) in [(&outer, &inner), (&inner, &outer), (&inner, &inner)] {
            assert!(check_output_destination(root, FREE_NAME, &[source]).is_err());
            assert!(check_source_registration(source, &[root]).is_err());
        }
    }

    #[test]
    fn denies_unresolved_roots_and_existing_targets() {
        let root = crate_path("src");
        let missing = root.join("destination-applicative-inexistante");
        let file = root.join("lib.rs");
        let source = crate_path("tests/fixtures");
        assert!(check_output_destination(&root, "lib.rs", &[&source]).is_err());
        for unresolved in [Path::new("src"), &missing, &file, &root.join("../src")] {
            assert!(check_output_destination(unresolved, FREE_NAME, &[&source]).is_err());
            assert!(check_output_destination(&root, FREE_NAME, &[unresolved]).is_err());
            assert!(check_source_registration(&source, &[unresolved]).is_err());
        }
        assert!(!missing.try_exists().unwrap());
    }

    #[test]
    fn denies_non_simple_and_reserved_output_names() {
        let root = crate_path("src");
        for name in [
            "",
            ".",
            "..",
            "./result.json",
            "../result.json",
            "d/result.json",
            "d\\result.json",
            "C:result.json",
            "result.json:stream",
            "NUL.txt",
            "LPT².log",
            "COM0.txt",
            "CLOCK$",
            "result.json.",
            "result.json ",
            "x\0.json",
        ] {
            assert!(
                check_output_destination(&root, name, &[]).is_err(),
                "{name:?}"
            );
        }
    }
}
