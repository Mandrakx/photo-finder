//! Types d’accès aux fichiers de Photo Finder.

#[cfg(not(windows))]
compile_error!("Photo Finder cible Windows uniquement.");

use std::fs::File;

mod destination;
mod identity;
mod original;
mod windows_names;

pub use destination::{check_output_destination, check_source_registration};
pub use original::{open_original, OriginalReader, SourceRef};

/// Autorisation opaque pour une racine d’écriture validée.
/// Le handle du dossier reste ouvert sans partage de suppression ni de renommage :
/// la racine ne peut pas être substituée entre le contrôle et la création.
///
/// ```compile_fail,E0451
/// use source_access::WritableRoot;
/// let _ = WritableRoot { root: todo!() };
/// ```
pub struct WritableRoot {
    path: std::path::PathBuf,
    _held: identity::HeldDirectory,
}

impl WritableRoot {
    /// Valide la racine contre toutes les sources enregistrées, puis la verrouille.
    /// shortcut: parents verrouillés par le partage du handle enfant, pas par handle relatif ; à revoir si une API NT relative est adoptée.
    pub fn new(
        root: &std::path::Path,
        source_roots: &[&std::path::Path],
    ) -> Result<Self, UnsafeDestination> {
        let path = destination::resolve_directory(root)?;
        let held = identity::HeldDirectory::open(&path)?;
        destination::check_separation(&path, source_roots)?;
        // Seconde lecture : l’identité n’a pas changé pendant le contrôle.
        if identity::HeldDirectory::open(&path)?.id() != held.id() {
            return Err(UnsafeDestination);
        }
        Ok(Self { path, _held: held })
    }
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

/// Crée un nouveau fichier sous un nom libre dans une racine validée.
/// Ne remplace ni ne suit jamais une cible existante.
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
pub fn create_output(root: &WritableRoot, name: &str) -> Result<File, UnsafeDestination> {
    if !windows_names::is_simple_name(name) {
        return Err(UnsafeDestination);
    }
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.path.join(name))
        .map_err(|_| UnsafeDestination)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("source-access-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn creates_new_output_and_never_overwrites() {
        let (out, src) = (scratch("out"), scratch("src"));
        let root = WritableRoot::new(&out, &[&src]).unwrap();
        create_output(&root, "export.json").unwrap();
        assert!(create_output(&root, "export.json").is_err());
        assert!(create_output(&root, "..\\x.json").is_err());
        drop(root);
        std::fs::remove_dir_all(out).unwrap();
        std::fs::remove_dir_all(src).unwrap();
    }

    #[test]
    fn refuses_junction_into_a_source() {
        let (out, src) = (scratch("jout"), scratch("jsrc"));
        let junction = out.join("alias");
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(&src)
            .output()
            .unwrap();
        assert!(status.status.success());
        // Le dossier visé par la jonction est la source : refus par identité.
        assert!(WritableRoot::new(&junction, &[&src]).is_err());
        // Une racine parente de la source via la jonction reste séparée par chemin.
        assert!(WritableRoot::new(&out, &[&src]).is_ok());
        let _ = std::process::Command::new("cmd")
            .args(["/C", "rmdir"])
            .arg(&junction)
            .output();
        std::fs::remove_dir_all(out).unwrap();
        std::fs::remove_dir_all(src).unwrap();
    }

    #[test]
    fn root_cannot_be_renamed_while_held() {
        let (out, src) = (scratch("held"), scratch("hsrc"));
        let root = WritableRoot::new(&out, &[&src]).unwrap();
        assert!(std::fs::rename(&out, Path::new(&out).with_extension("moved")).is_err());
        drop(root);
        std::fs::remove_dir_all(out).unwrap();
        std::fs::remove_dir_all(src).unwrap();
    }
}
