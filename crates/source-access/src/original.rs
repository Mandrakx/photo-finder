use std::fs::{File, Metadata};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};

use crate::windows_access::DirectoryChain;
use crate::{LocalSourceRegistration, RootRegistry};

/// Référence opaque à un original, destinée aux opérations de lecture.
///
/// ```compile_fail,E0451
/// use source_access::SourceRef;
/// let _ = SourceRef { path: "prive".into() };
/// ```
pub struct SourceRef {
    path: PathBuf,
}

impl SourceRef {
    /// Prépare un chemin de fichier absolu pour une ouverture en lecture seule.
    /// La vérification des parents a lieu à l’ouverture du fichier.
    pub fn from_path(path: PathBuf) -> io::Result<Self> {
        if !path.is_absolute()
            || path.file_name().is_none()
            || path
                .components()
                .any(|part| matches!(part, Component::ParentDir))
            || !is_supported_path(&path)
        {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }

        Ok(Self { path })
    }
}

fn is_supported_path(path: &Path) -> bool {
    use crate::windows_names::is_simple_name;
    use std::path::Prefix;

    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return false;
    };
    // Les préfixes UNC et verbatim attendent la validation par identité.
    matches!(prefix.kind(), Prefix::Disk(_))
        && parts.all(|part| match part {
            Component::Normal(name) => name.to_str().is_some_and(is_simple_name),
            _ => true,
        })
}

/// Flux d’origine limité à la lecture et au déplacement du curseur.
///
/// ```compile_fail,E0599
/// use std::io::Write;
/// use source_access::OriginalReader;
/// fn write(mut original: OriginalReader) {
///     original.write_all(b"mutation").unwrap();
/// }
/// ```
pub struct OriginalReader {
    pub(crate) file: File,
}

impl OriginalReader {
    /// Inspecte le fichier déjà ouvert sans résoudre de nouveau son chemin.
    pub fn metadata(&self) -> io::Result<Metadata> {
        self.file.metadata()
    }
}

impl Read for OriginalReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.read(buf)
    }
}

impl Seek for OriginalReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

/// Ouvre un fichier existant en lecture seule et inspecte le même handle.
pub fn open_original(source: &SourceRef) -> io::Result<(OriginalReader, Metadata)> {
    let (Some(parent), Some(name)) = (source.path.parent(), source.path.file_name()) else {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    };
    let directory = DirectoryChain::open(parent)?;
    let (file, metadata) = directory.open_original(name)?;
    Ok((OriginalReader { file }, metadata))
}

/// Vérifie l’identité d’une racine cataloguée ou sélectionnée sans la modifier.
pub fn verify_catalog_root<'a>(
    registry: &'a mut RootRegistry,
    root: &Path,
    identity: &[u8],
) -> io::Result<LocalSourceRegistration<'a>> {
    let pin = registry
        .prepare_local_source(root)
        .map_err(|_| io::ErrorKind::PermissionDenied)?;
    if pin.catalog_key() != identity {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(pin)
}

/// Vérifie le chemin relatif et la racine avant d’ouvrir l’original en lecture seule.
/// Le résultat de la vérification garde les handles éventuels jusqu’à l’ouverture.
pub fn open_catalog_original<T>(
    root: &Path,
    relative: &Path,
    verify_root: impl FnOnce() -> io::Result<T>,
    map_read_error: impl FnOnce(io::Error) -> io::Error,
) -> io::Result<(OriginalReader, Metadata)> {
    if relative.as_os_str().is_empty()
        || !relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let _root = verify_root()?;
    let source = SourceRef::from_path(root.join(relative))?;
    open_original(&source).map_err(map_read_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

    #[test]
    fn reads_and_inspects_the_synthetic_original() -> io::Result<()> {
        let expected = include_bytes!("../tests/fixtures/pixel.ppm");
        let path = Path::new(FIXTURES).join("pixel.ppm");
        let before = path.metadata()?;
        let source = SourceRef::from_path(path.clone())?;
        let (mut original, metadata) = open_original(&source)?;
        assert_eq!(metadata.len(), expected.len() as u64);
        let mut bytes = Vec::new();
        original.read_to_end(&mut bytes)?;
        assert_eq!(bytes, expected);
        original.rewind()?;
        let mut magic = [0; 2];
        original.read_exact(&mut magic)?;
        assert_eq!(&magic, b"P3");
        drop(original);

        let after = path.metadata()?;
        assert_eq!(before.modified()?, after.modified()?);
        assert_eq!(before.permissions(), after.permissions());
        assert_eq!(std::fs::read(path)?, expected);
        Ok(())
    }

    #[test]
    fn rejects_directories_and_does_not_create_missing_files() -> io::Result<()> {
        let directory = SourceRef::from_path(FIXTURES.into())?;
        let path = Path::new(FIXTURES).join("absent.ppm");
        let missing = SourceRef::from_path(path.clone())?;
        assert!(
            matches!(open_original(&directory), Err(error) if error.kind() == io::ErrorKind::InvalidInput)
        );
        assert!(
            matches!(open_original(&missing), Err(error) if error.kind() == io::ErrorKind::NotFound)
        );
        assert!(!path.try_exists()?);
        Ok(())
    }

    #[test]
    fn rejects_relative_paths_and_traversal() {
        assert!(SourceRef::from_path("pixel.ppm".into()).is_err());
        assert!(SourceRef::from_path(Path::new(FIXTURES).join("../pixel.ppm")).is_err());
    }

    #[test]
    fn rejects_alternate_streams_and_device_names() {
        for name in ["pixel.ppm:stream", "NUL.ppm", "LPT².ppm", "pixel.ppm."] {
            assert!(SourceRef::from_path(Path::new(FIXTURES).join(name)).is_err());
        }
        assert!(SourceRef::from_path(r"\\.\PhysicalDrive0".into()).is_err());
    }
}
