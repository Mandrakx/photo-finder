use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::windows_access::{DirectoryChain, DirectoryIdentity};
use crate::UnsafeDestination;

struct RegisteredRoot {
    path: PathBuf,
    identity: DirectoryIdentity,
}

impl RegisteredRoot {
    fn open(&self) -> Result<DirectoryChain, UnsafeDestination> {
        let current = DirectoryChain::open(&self.path).map_err(|_| UnsafeDestination)?;
        if current.identity() != &self.identity {
            return Err(UnsafeDestination);
        }
        Ok(current)
    }
}

/// Registre des sources et espaces applicatifs du moteur local.
/// Le moteur conserve un registre commun et lui transmet toutes les racines
/// réservées et toutes les sources inscrites au démarrage.
/// Les identités sont comparables sur des volumes fixes NTFS ou ReFS ouverts
/// directement. Les racines réseau dont l’identité ne peut être démontrée sont refusées.
pub struct RootRegistry {
    reserved: Vec<RegisteredRoot>,
    sources: Vec<RegisteredRoot>,
}

impl RootRegistry {
    /// Vérifie les racines déjà inscrites, sans création ni changement du disque.
    pub fn new(reserved: &[&Path], sources: &[&Path]) -> Result<Self, UnsafeDestination> {
        let mut registry = Self {
            reserved: reserved
                .iter()
                .map(|&path| identify(path))
                .collect::<Result<_, _>>()?,
            sources: Vec::new(),
        };
        for &path in sources {
            registry.add_source(path)?;
        }
        Ok(registry)
    }

    /// Inscrit une source séparée des racines applicatives réservées.
    pub fn add_source(&mut self, path: &Path) -> Result<(), UnsafeDestination> {
        let proposed = DirectoryChain::open(path).map_err(|_| UnsafeDestination)?;
        let _reserved = ensure_separate(&proposed, &self.reserved)?;
        self.sources.push(RegisteredRoot {
            path: path.into(),
            identity: proposed.identity().clone(),
        });
        Ok(())
    }

    /// Vérifie la destination et conserve les handles de la destination et des sources.
    pub fn writable_root(&self, path: &Path) -> Result<WritableRoot<'_>, UnsafeDestination> {
        let directory = DirectoryChain::open(path).map_err(|_| UnsafeDestination)?;
        let sources = ensure_separate(&directory, &self.sources)?;
        Ok(WritableRoot {
            directory,
            _sources: sources,
            _registry: self,
        })
    }
}

fn identify(path: &Path) -> Result<RegisteredRoot, UnsafeDestination> {
    let root = DirectoryChain::open(path).map_err(|_| UnsafeDestination)?;
    Ok(RegisteredRoot {
        path: path.into(),
        identity: root.identity().clone(),
    })
}

fn ensure_separate(
    candidate: &DirectoryChain,
    roots: &[RegisteredRoot],
) -> Result<Vec<DirectoryChain>, UnsafeDestination> {
    roots
        .iter()
        .map(|root| {
            let pinned = root.open()?;
            if candidate.overlaps(&pinned) {
                return Err(UnsafeDestination);
            }
            Ok(pinned)
        })
        .collect()
}

/// Autorisation opaque qui garde les identités ouvertes le temps de l’écriture.
///
/// ```compile_fail,E0451
/// use source_access::{RootRegistry, WritableRoot};
/// let registry = RootRegistry::new(&[], &[]).unwrap();
/// let _ = WritableRoot { directory: unreachable!(), _sources: Vec::new(), _registry: &registry };
/// ```
pub struct WritableRoot<'a> {
    directory: DirectoryChain,
    _sources: Vec<DirectoryChain>,
    _registry: &'a RootRegistry,
}

/// Flux créé exclusivement, dont la durée de vie reste liée à la validation.
pub struct OutputFile<'a> {
    file: File,
    _root: &'a WritableRoot<'a>,
}

impl OutputFile<'_> {
    /// Synchronise le contenu et les métadonnées du nouveau fichier.
    pub fn sync_all(&self) -> io::Result<()> {
        self.file.sync_all()
    }
}

impl Write for OutputFile<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.file.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

/// Crée un nouveau fichier sous le handle validé. Un nom déjà pris fait échouer
/// l’opération, y compris si l’entrée existante est un lien.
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
///
/// ```compile_fail,E0502
/// use std::{io::Write, path::Path};
/// use source_access::{create_output, RootRegistry};
/// fn register_while_writing(registry: &mut RootRegistry, path: &Path) {
///     let root = registry.writable_root(path).unwrap();
///     let mut output = create_output(&root, "export.json").ok().unwrap();
///     registry.add_source(path).unwrap();
///     output.write_all(b"example").unwrap();
/// }
/// ```
pub fn create_output<'a>(
    root: &'a WritableRoot<'_>,
    name: &str,
) -> Result<OutputFile<'a>, UnsafeDestination> {
    let file = root
        .directory
        .create_output(OsStr::new(name))
        .map_err(|_| UnsafeDestination)?;
    Ok(OutputFile { file, _root: root })
}
