//! Physical backing files for the local SQLite VFS. SQLite never receives OS paths.
use crate::windows_access::{catalog_file_key, number_of_links, DirectoryChain};
use crate::{ApplicationRoot, RootRegistry};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const MARKER: &str = "catalog-files-v1";
const MAGIC: &[u8] = b"PhotoFinderCatalogFiles\0v1\0";
const MEMBERS: [&str; 3] = ["sqlite3", "wal", "journal"];

struct Pins {
    _directory: DirectoryChain,
    _sources: Vec<DirectoryChain>,
    _marker: File,
}

pub struct CatalogFile {
    handle: File,
    _pins: Arc<Pins>,
}

impl CatalogFile {
    fn check(&self) -> io::Result<()> {
        if number_of_links(&self.handle)? != 1 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }

    pub fn set_len(&self, len: u64) -> io::Result<()> {
        self.check()?;
        self.handle.set_len(len)
    }

    pub fn sync_all(&self) -> io::Result<()> {
        self.check()?;
        self.handle.sync_all()
    }
}

impl Read for CatalogFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.handle.read(buf)
    }
}
impl Write for CatalogFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.check()?;
        self.handle.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.handle.flush()
    }
}
impl Seek for CatalogFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.handle.seek(pos)
    }
}

pub struct CatalogFiles {
    pub database: CatalogFile,
    pub wal: CatalogFile,
    pub journal: CatalogFile,
}

impl CatalogFiles {
    /// Requires an explicitly reserved application directory and the engine's
    /// common source registry. An unmarked existing catalog requires migration.
    pub fn bootstrap(
        registry: RootRegistry,
        path: &Path,
        initial: &[u8],
        restore: impl FnOnce(Self) -> io::Result<RootRegistry>,
    ) -> io::Result<(Self, RootRegistry)> {
        let root = registry
            .application_root(path)
            .map_err(|_| io::ErrorKind::PermissionDenied)?;
        let key = root.0.directory.identity().catalog_key();
        let mut prefix = MAGIC.to_vec();
        prefix.extend_from_slice(&key);
        let open_marker = || root.0.directory.own_catalog_marker(OsStr::new(MARKER));
        match open_marker() {
            Ok(mut pin) => {
                let bytes = read_marker(&mut pin)?;
                let readers = reopen(&root, &prefix, &bytes, false)?;
                let read_files = Self::wrap(readers, pin.try_clone()?, root)?;
                let restored = restore(read_files)?;
                let verified = restored
                    .application_root(path)
                    .map_err(|_| io::ErrorKind::PermissionDenied)?;
                if verified.0.directory.identity().catalog_key() != key {
                    return Err(io::ErrorKind::PermissionDenied.into());
                }
                let writers = reopen(&verified, &prefix, &bytes, true)?;
                Ok((Self::wrap(writers, pin, verified)?, restored))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                for legacy in [
                    "catalog.sqlite3",
                    "catalog.sqlite3-wal",
                    "catalog.sqlite3-shm",
                    "catalog.sqlite3-journal",
                ] {
                    root.check_vacant_name(legacy)?;
                }
                if !initial.starts_with(b"SQLite format 3\0") || initial.len() < 100 {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                let nonce = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(io::Error::other)?
                    .as_nanos()
                    .to_le_bytes();
                let mut marker = prefix;
                marker.extend_from_slice(&nonce);
                let mut files = Vec::new();
                for (i, suffix) in MEMBERS.iter().enumerate() {
                    let name = member_name(nonce, suffix);
                    let mut file = root.0.directory.create_catalog_member(OsStr::new(&name))?;
                    marker.extend_from_slice(&catalog_file_key(&file)?);
                    if i == 0 {
                        file.write_all(initial)?;
                        file.rewind()?;
                    }
                    file.sync_all()?;
                    files.push(file);
                }
                // A crash before publication leaves only unreferenced application files.
                // Concurrent initializers never replace another process's marker.
                root.publish_new(MARKER, &marker)?;
                let mut pin = open_marker()?;
                if read_marker(&mut pin)? != marker {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                Ok((Self::wrap(files, pin, root)?, registry))
            }
            Err(error) => Err(error),
        }
    }

    fn wrap(files: Vec<File>, marker: File, root: ApplicationRoot<'_>) -> io::Result<Self> {
        let pins = Arc::new(Pins {
            _directory: root.0.directory,
            _sources: root.0._sources,
            _marker: marker,
        });
        let [database, wal, journal]: [File; 3] =
            files.try_into().map_err(|_| io::ErrorKind::InvalidData)?;
        let wrap = |handle| CatalogFile {
            handle,
            _pins: Arc::clone(&pins),
        };
        Ok(Self {
            database: wrap(database),
            wal: wrap(wal),
            journal: wrap(journal),
        })
    }
}

fn member_name(nonce: [u8; 16], suffix: &str) -> String {
    format!("catalog-{:032x}.{suffix}", u128::from_le_bytes(nonce))
}

fn read_marker(file: &mut File) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(513).read_to_end(&mut bytes)?;
    if bytes.len() > 512 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

fn reopen(
    root: &ApplicationRoot<'_>,
    prefix: &[u8],
    marker: &[u8],
    writable: bool,
) -> io::Result<Vec<File>> {
    let data = marker
        .strip_prefix(prefix)
        .ok_or(io::ErrorKind::InvalidData)?;
    if data.len() != 16 + 24 * MEMBERS.len() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let nonce = data[..16]
        .try_into()
        .map_err(|_| io::ErrorKind::InvalidData)?;
    let mut files = Vec::new();
    for (suffix, key) in MEMBERS.iter().zip(data[16..].chunks_exact(24)) {
        let name = member_name(nonce, suffix);
        let name = OsStr::new(&name);
        let file = if writable {
            root.0.directory.reopen_catalog_member(name, key)?
        } else {
            let (f, _) = root.0.directory.open_original(name)?;
            if catalog_file_key(&f)? != key {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            f
        };
        files.push(file);
    }
    Ok(files)
}
