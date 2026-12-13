use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};

#[cfg(windows)]
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};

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
    /// Le contrôle d’identité des sources et de leurs parents relève de SEC-005.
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

#[cfg(windows)]
fn is_supported_path(path: &Path) -> bool {
    use std::path::Prefix;

    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return false;
    };
    // Les préfixes UNC et verbatim attendent la validation par identité.
    matches!(prefix.kind(), Prefix::Disk(_))
        && parts.all(|part| match part {
            Component::Normal(name) => name.to_str().is_some_and(is_supported_windows_name),
            _ => true,
        })
}

#[cfg(windows)]
fn is_supported_windows_name(name: &str) -> bool {
    if name.contains(':') || name.ends_with([' ', '.']) {
        return false;
    }

    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let stem = stem.to_ascii_uppercase();
    !matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) && !stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        .is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
}

#[cfg(not(windows))]
fn is_supported_path(_path: &Path) -> bool {
    true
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
    file: File,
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
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }

    if !is_regular_file(&source.path.symlink_metadata()?) {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }

    let file = options.open(&source.path)?;
    let metadata = file.metadata()?;
    if !is_regular_file(&metadata) {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }

    Ok((OriginalReader { file }, metadata))
}

fn is_regular_file(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return false;
        }
    }
    metadata.is_file()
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

    #[cfg(windows)]
    #[test]
    fn rejects_alternate_streams_and_device_names() {
        for name in ["pixel.ppm:stream", "NUL.ppm", "LPT².ppm", "pixel.ppm."] {
            assert!(SourceRef::from_path(Path::new(FIXTURES).join(name)).is_err());
        }
        assert!(SourceRef::from_path(r"\\.\PhysicalDrive0".into()).is_err());
    }
}
