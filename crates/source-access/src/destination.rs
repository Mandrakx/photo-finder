use std::io;
use std::path::{Component, Path, PathBuf};

use crate::{identity::overlaps, windows_names::is_simple_name, UnsafeDestination};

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

    let root = resolve_directory(root)?;
    check_separation(&root, source_roots)?;
    match root.join(name).symlink_metadata() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(UnsafeDestination),
    }
}

/// Vérifie une proposition de source par rapport à tous les espaces d’écriture réservés.
/// Le résultat doit encore être confirmé par le contrôle d’identité de la source.
pub fn check_source_registration(
    source_root: &Path,
    writable_roots: &[&Path],
) -> Result<(), UnsafeDestination> {
    check_separation(&resolve_directory(source_root)?, writable_roots)
}

pub(crate) fn check_separation(
    root: &Path,
    other_roots: &[&Path],
) -> Result<(), UnsafeDestination> {
    let root_cmp = comparison_path(root)?;
    for other in other_roots {
        let other = resolve_directory(other)?;
        let other_cmp = comparison_path(&other)?;
        if root_cmp.starts_with(&other_cmp) || other_cmp.starts_with(&root_cmp) {
            return Err(UnsafeDestination);
        }
        // Les chemins peuvent différer pour une même cible (alias SMB, jonction).
        if overlaps(root, &other)? {
            return Err(UnsafeDestination);
        }
    }
    Ok(())
}

pub(crate) fn resolve_directory(path: &Path) -> Result<PathBuf, UnsafeDestination> {
    if !path.is_absolute()
        || !has_supported_prefix(path)
        || path.components().any(|component| match component {
            Component::ParentDir => true,
            Component::Normal(name) => !name.to_str().is_some_and(is_simple_name),
            _ => false,
        })
    {
        return Err(UnsafeDestination);
    }

    let resolved = path.canonicalize().map_err(|_| UnsafeDestination)?;
    let metadata = resolved.metadata().map_err(|_| UnsafeDestination)?;
    if metadata.is_dir() {
        Ok(resolved)
    } else {
        Err(UnsafeDestination)
    }
}

fn has_supported_prefix(path: &Path) -> bool {
    use std::path::Prefix;

    match path.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::Disk(_) => true,
            Prefix::UNC(server, share) => {
                server.to_str().is_some_and(is_simple_name)
                    && share.to_str().is_some_and(|share| {
                        is_simple_name(share)
                            && !share.eq_ignore_ascii_case("IPC$")
                            && !share.eq_ignore_ascii_case("PIPE")
                    })
            }
            _ => false,
        },
        _ => false,
    }
}

fn comparison_path(path: &Path) -> Result<PathBuf, UnsafeDestination> {
    let path = path.to_str().ok_or(UnsafeDestination)?;
    Ok(PathBuf::from(path.to_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn windows_comparison_ignores_case_and_respects_component_boundaries() {
        let source = comparison_path(Path::new(r"\\?\F:\Photos")).unwrap();
        let child = comparison_path(Path::new(r"\\?\f:\photos\export")).unwrap();
        let sibling = comparison_path(Path::new(r"\\?\F:\Photos-archives")).unwrap();
        assert!(child.starts_with(&source));
        assert!(!sibling.starts_with(&source));
    }
}
