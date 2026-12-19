use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::windows_access::{DirectoryChain, DirectoryIdentity};
use crate::{ApplicationRoot, SourceInventory, UnsafeDestination};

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

    /// Vérifie un dossier applicatif ou crée son dernier composant sous un parent vérifié.
    pub fn ensure_application_directory(&self, path: &Path) -> Result<(), UnsafeDestination> {
        let parent = path.parent().ok_or(UnsafeDestination)?;
        let name = path.file_name().ok_or(UnsafeDestination)?;
        // Existing directories undergo the same identity and source-overlap check.
        match DirectoryChain::open(path) {
            Ok(directory) => {
                ensure_separate(&directory, &self.sources)?;
                return Ok(());
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err(UnsafeDestination),
        }
        let pinned = self.writable_root(parent)?;
        match pinned.directory.create_child_directory(name) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
            Err(_) => return Err(UnsafeDestination),
        }
        self.writable_root(path).map(drop)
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
        self.validated_writable_root(directory)
    }

    /// Ouvre un répertoire applicatif de documents avec publication par renommage relatif.
    pub fn document_root(&self, path: &Path) -> Result<WritableRoot<'_>, UnsafeDestination> {
        let directory = DirectoryChain::open_for_documents(path).map_err(|_| UnsafeDestination)?;
        self.validated_writable_root(directory)
    }

    fn validated_writable_root(
        &self,
        directory: DirectoryChain,
    ) -> Result<WritableRoot<'_>, UnsafeDestination> {
        let sources = ensure_separate(&directory, &self.sources)?;
        Ok(WritableRoot {
            directory,
            _sources: sources,
            _registry: self,
        })
    }

    /// Épingle une racine applicative inscrite et toutes les sources.
    pub fn application_root(&self, path: &Path) -> Result<ApplicationRoot<'_>, UnsafeDestination> {
        let root = self.writable_root(path)?;
        if !self
            .reserved
            .iter()
            .any(|entry| entry.identity == *root.directory.identity())
        {
            return Err(UnsafeDestination);
        }
        Ok(ApplicationRoot(root))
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
        let mut buffer = [0u64; 4096];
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
        SourceInventory::new(self, self.inventory_root(path)?)
    }

    /// Lit uniquement les sous-dossiers immédiats d'une racine ou d'une branche.
    pub fn child_directories(&self, path: &Path, relative: &Path) -> io::Result<Vec<String>> {
        let _root = self.inventory_root(path)?;
        if !relative
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let branch = DirectoryChain::open_for_inventory(&path.join(relative))?;
        let mut cursor = branch.enumerate()?;
        let mut buffer = vec![0; 8192];
        let mut directories = Vec::new();
        while let Some(entries) = cursor.next_page(&mut buffer)? {
            for entry in entries {
                if entry.is_directory() && !entry.is_redirected() {
                    if let Some(name) = entry
                        .name
                        .to_str()
                        .filter(|name| crate::windows_names::is_simple_name(name))
                    {
                        directories.push(name.to_owned());
                    }
                }
            }
        }
        directories.sort_unstable_by_key(|name| name.to_lowercase());
        Ok(directories)
    }

    fn inventory_root(&self, path: &Path) -> io::Result<DirectoryChain> {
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
        Ok(root)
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
    pub(crate) directory: DirectoryChain,
    pub(crate) _sources: Vec<DirectoryChain>,
    _registry: &'a RootRegistry,
}

impl WritableRoot<'_> {
    /// Crée un sous-dossier sans redirection ni remplacement.
    pub fn create_directory(&self, name: &str) -> Result<(), UnsafeDestination> {
        self.directory
            .create_directory(OsStr::new(name))
            .map_err(|_| UnsafeDestination)
    }

    /// Lit un document local borné sans suivre de redirection ni de lien physique.
    pub fn read_document(
        &self,
        name: &str,
        limit: u64,
    ) -> Result<Option<Vec<u8>>, UnsafeDestination> {
        use io::Read;
        match self.directory.open_original(OsStr::new(name)) {
            Ok((file, _)) => {
                let mut bytes = Vec::new();
                file.take(limit.saturating_add(1))
                    .read_to_end(&mut bytes)
                    .map_err(|_| UnsafeDestination)?;
                if bytes.len() as u64 > limit {
                    return Err(UnsafeDestination);
                }
                Ok(Some(bytes))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(UnsafeDestination),
        }
    }

    /// Énumère les noms sous le répertoire tenu par le handle validé.
    pub fn document_names(&self) -> Result<Vec<std::ffi::OsString>, UnsafeDestination> {
        self.directory
            .document_names()
            .map_err(|_| UnsafeDestination)
    }

    /// Publie un document synchronisé sous un nom libre, sans écrasement.
    pub fn publish_document(
        &self,
        name: &str,
        temporary: &str,
        bytes: &[u8],
    ) -> Result<(), UnsafeDestination> {
        self.directory
            .publish_document(OsStr::new(name), OsStr::new(temporary), bytes)
            .map_err(|_| UnsafeDestination)
    }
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
