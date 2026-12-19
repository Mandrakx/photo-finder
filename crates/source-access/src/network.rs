use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, NO_ERROR};
use windows_sys::Win32::NetworkManagement::WNet::{
    WNetGetUniversalNameW, UNIVERSAL_NAME_INFOW, UNIVERSAL_NAME_INFO_LEVEL,
};

use crate::windows_access::DirectoryChain;
use crate::windows_names::is_simple_name;

const MAX_NETWORK_NAME_BYTES: usize = 65_536;

/// Adresse réseau candidate, distincte d'une preuve d’identité ou d’écriture.
#[derive(Debug, PartialEq, Eq)]
pub struct NetworkPath {
    share: String,
    components: Vec<String>,
}

impl NetworkPath {
    /// Résout un chemin UNC ou un lecteur déjà mappé dans la session.
    pub fn resolve(path: &Path) -> io::Result<Self> {
        Self::resolve_with(path, mapped_drive)
    }

    fn resolve_with(
        path: &Path,
        resolve_drive: impl FnOnce(&Path) -> io::Result<PathBuf>,
    ) -> io::Result<Self> {
        let text = path.to_str().ok_or_else(invalid)?.replace('/', "\\");
        if text.starts_with(r"\\") {
            return Self::from_unc(&text);
        }
        let bytes = text.as_bytes();
        if bytes.len() < 3
            || !bytes[0].is_ascii_alphabetic()
            || &bytes[1..3] != b":\\"
            || !parts(&text[3..]).all(is_simple_name)
        {
            return Err(invalid());
        }
        let resolved = resolve_drive(Path::new(&text))?;
        Self::from_unc(resolved.to_str().ok_or_else(invalid)?)
    }

    fn from_unc(text: &str) -> io::Result<Self> {
        let mut components = text.strip_prefix(r"\\").ok_or_else(invalid)?.split('\\');
        let server = components
            .next()
            .filter(|name| is_simple_name(name))
            .ok_or_else(invalid)?;
        let share = components
            .next()
            .filter(|name| is_simple_name(name))
            .ok_or_else(invalid)?;
        if share.eq_ignore_ascii_case("IPC$") {
            return Err(invalid());
        }
        let mut parts: Vec<_> = components.collect();
        if parts.last() == Some(&"") {
            parts.pop();
        }
        if !parts.iter().all(|part| is_simple_name(part)) {
            return Err(invalid());
        }
        Ok(Self {
            share: format!(
                r"\\{}\{}",
                server.to_ascii_lowercase(),
                share.to_ascii_lowercase()
            ),
            components: parts.into_iter().map(str::to_owned).collect(),
        })
    }

    pub fn as_unc(&self) -> PathBuf {
        let mut path = PathBuf::from(&self.share);
        path.extend(&self.components);
        path
    }
}

fn parts(text: &str) -> impl Iterator<Item = &str> {
    text.strip_suffix('\\')
        .unwrap_or(text)
        .split('\\')
        .filter(move |_| !text.is_empty())
}

/// Identité observée sur un handle SMB épinglé, comparable uniquement dans son partage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SmbRootIdentity {
    share: String,
    serial: u64,
    file: [u8; 16],
}

/// Maintient les handles de lecture des parents et de la racine pendant l’inspection.
pub struct SmbRoot {
    _directory: DirectoryChain,
    identity: SmbRootIdentity,
}

impl SmbRoot {
    pub fn inspect(path: &NetworkPath) -> io::Result<Self> {
        let directory = DirectoryChain::open_smb(&path.share, &path.components)?;
        let (serial, file) = directory.volume_file_identity();
        Ok(Self {
            _directory: directory,
            identity: SmbRootIdentity {
                share: path.share.clone(),
                serial,
                file,
            },
        })
    }

    pub fn identity(&self) -> &SmbRootIdentity {
        &self.identity
    }
}

fn mapped_drive(path: &Path) -> io::Result<PathBuf> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut buffer = vec![0usize; 128];
    let mut returned = (buffer.len() * size_of::<usize>()) as u32;
    // SAFETY: the string is NUL terminated and the output buffer is pointer aligned.
    let mut status = unsafe {
        WNetGetUniversalNameW(
            wide.as_ptr(),
            UNIVERSAL_NAME_INFO_LEVEL,
            buffer.as_mut_ptr().cast(),
            &mut returned,
        )
    };
    if status == ERROR_MORE_DATA {
        let length = returned as usize;
        if length > MAX_NETWORK_NAME_BYTES || length < size_of::<UNIVERSAL_NAME_INFOW>() {
            return Err(invalid());
        }
        buffer.resize(length.div_ceil(size_of::<usize>()), 0);
        // SAFETY: the resized buffer covers the size returned by the first call.
        status = unsafe {
            WNetGetUniversalNameW(
                wide.as_ptr(),
                UNIVERSAL_NAME_INFO_LEVEL,
                buffer.as_mut_ptr().cast(),
                &mut returned,
            )
        };
    }
    if status != NO_ERROR {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    // SAFETY: all bytes are initialized and the buffer can hold the pointer structure.
    let info = unsafe { &*buffer.as_ptr().cast::<UNIVERSAL_NAME_INFOW>() };
    let start = buffer.as_ptr() as usize;
    let offset = (info.lpUniversalName as usize)
        .checked_sub(start)
        .ok_or_else(invalid)?;
    let length = (returned as usize).min(buffer.len() * size_of::<usize>());
    if offset < size_of::<UNIVERSAL_NAME_INFOW>()
        || offset >= length
        || offset % size_of::<u16>() != 0
    {
        return Err(invalid());
    }
    // SAFETY: offset and length are within the aligned output buffer.
    let units = unsafe { std::slice::from_raw_parts(info.lpUniversalName, (length - offset) / 2) };
    let end = units
        .iter()
        .position(|unit| *unit == 0)
        .ok_or_else(invalid)?;
    Ok(PathBuf::from(
        String::from_utf16(&units[..end]).map_err(|_| invalid())?,
    ))
}

fn invalid() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidInput)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_mapped_and_unc_names_to_the_same_share_route() {
        let direct = NetworkPath::resolve(Path::new(r"\\NAS-Test\PHOTOS\Dossier\")).unwrap();
        let mapped = NetworkPath::resolve_with(Path::new(r"Z:\Dossier"), |path| {
            assert_eq!(path, Path::new(r"Z:\Dossier"));
            Ok(PathBuf::from(r"\\nas-test\Photos\Dossier"))
        })
        .unwrap();
        assert_eq!(direct, mapped);
        assert_eq!(mapped.as_unc(), Path::new(r"\\nas-test\photos\Dossier"));
    }

    #[test]
    fn rejects_relative_device_pipe_and_traversal_paths() {
        for path in [
            r"Z:Album",
            r"\\.\PhysicalDrive0",
            r"\\?\UNC\test\photos",
            r"\\test\IPC$",
            r"\\test\photos\..\Album",
            r"\\test\photos\image.jpg:stream",
            r"Z:\Album\..\Index",
            r"\\test\\Album",
        ] {
            assert!(NetworkPath::resolve_with(Path::new(path), |_| panic!(
                "unexpected Windows call"
            ))
            .is_err());
        }
    }

    #[test]
    #[ignore = "requires the UNC path of a dedicated synthetic SMB directory"]
    fn inspects_a_synthetic_smb_root_by_handle() {
        let unc = std::env::var_os("PHOTO_FINDER_TEST_SMB_UNC").expect("synthetic UNC path");
        let source = NetworkPath::resolve(Path::new(&unc)).unwrap();
        let unc_root = SmbRoot::inspect(&source).unwrap();
        let second = SmbRoot::inspect(&source).unwrap();
        assert_eq!(unc_root.identity(), second.identity());
        if let Some(mapped) = std::env::var_os("PHOTO_FINDER_TEST_SMB_MAPPED") {
            let source = NetworkPath::resolve(Path::new(&mapped)).unwrap();
            let mapped_root = SmbRoot::inspect(&source).unwrap();
            assert_eq!(unc_root.identity(), mapped_root.identity());
        }
    }
}
