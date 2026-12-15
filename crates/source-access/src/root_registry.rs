use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::windows_access::{DirectoryChain, DirectoryIdentity};
use crate::{SourceInventory, UnsafeDestination};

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
        self.prepare_local_source(path)?.activate();
        Ok(())
    }

    /// Épingle la source et les racines réservées pendant son inscription au catalogue.
    pub fn prepare_local_source(
        &mut self,
        path: &Path,
    ) -> Result<LocalSourceRegistration<'_>, UnsafeDestination> {
        let directory = DirectoryChain::open(path).map_err(|_| UnsafeDestination)?;
        let reserved = ensure_separate(&directory, &self.reserved)?;
        Ok(LocalSourceRegistration {
            registry: self,
            directory,
            path: path.into(),
            reserved,
        })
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

    /// Lit les fichiers de premier niveau d’une racine applicative réservée.
    /// Chaque fichier est ouvert par son handle, son identité est comparée à celle de
    /// l’inventaire et le visiteur ne reçoit qu’un flux de lecture.
    pub fn visit_application_files(
        &self,
        path: &Path,
        extension: &str,
        mut visit: impl FnMut(&mut dyn Read, u64) -> io::Result<()>,
    ) -> io::Result<()> {
        let denied = |_| io::Error::from(io::ErrorKind::PermissionDenied);
        let directory = DirectoryChain::open_for_inventory(path)?;
        if !self
            .reserved
            .iter()
            .any(|root| &root.identity == directory.identity())
        {
            return Err(denied(UnsafeDestination));
        }
        let _sources = ensure_separate(&directory, &self.sources).map_err(denied)?;
        let mut files = directory.enumerate()?;
        let mut buffer = vec![0; 8192];
        while let Some(entries) = files.next_page(&mut buffer)? {
            for entry in entries {
                if entry.is_directory()
                    || !Path::new(&entry.name)
                        .extension()
                        .and_then(OsStr::to_str)
                        .is_some_and(|value| value.eq_ignore_ascii_case(extension))
                {
                    continue;
                }
                let (mut file, metadata) = files.read_file(&entry)?;
                visit(&mut file, metadata.len())?;
            }
        }
        Ok(())
    }

    /// Énumère une racine sous le chemin inscrit au catalogue par le moteur.
    /// Le consommateur peut dépiler un lot puis reprendre avec le même itérateur.
    /// Une erreur locale signale un périmètre non vérifié sans arrêter ses voisins.
    pub fn inventory(&self, path: &Path) -> io::Result<SourceInventory<'_>> {
        let invalid = |_| io::Error::from(io::ErrorKind::PermissionDenied);
        let registered = self
            .sources
            .iter()
            .find(|source| source.path == path)
            .ok_or(UnsafeDestination)
            .map_err(invalid)?;
        let root = DirectoryChain::open_for_inventory(&registered.path)?;
        if root.identity() != &registered.identity {
            return Err(invalid(UnsafeDestination));
        }
        ensure_separate(&root, &self.reserved).map_err(invalid)?;
        SourceInventory::new(self, root)
    }
}

/// Preuve temporaire d’identité et de séparation, conservée jusqu’au commit SQLite.
pub struct LocalSourceRegistration<'a> {
    registry: &'a mut RootRegistry,
    directory: DirectoryChain,
    path: PathBuf,
    reserved: Vec<DirectoryChain>,
}

impl LocalSourceRegistration<'_> {
    pub fn catalog_key(&self) -> Vec<u8> {
        self.directory.identity().catalog_key()
    }

    /// Vérifie l’identité d’une racine déjà cataloguée et la compare à la proposition.
    pub fn matches_existing(
        &self,
        path: &Path,
        expected_key: Option<&[u8]>,
    ) -> Result<bool, UnsafeDestination> {
        let existing = DirectoryChain::open(path).map_err(|_| UnsafeDestination)?;
        if expected_key.is_some_and(|key| key != existing.identity().catalog_key())
            || self.reserved.iter().any(|root| root.overlaps(&existing))
        {
            return Err(UnsafeDestination);
        }
        Ok(existing.identity() == self.directory.identity())
    }

    /// Active l’inscription après validation du catalogue, si l’identité est nouvelle.
    pub fn activate(self) {
        let identity = self.directory.identity();
        if !self
            .registry
            .sources
            .iter()
            .any(|root| &root.identity == identity)
        {
            self.registry.sources.push(RegisteredRoot {
                path: self.path,
                identity: identity.clone(),
            });
        }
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
