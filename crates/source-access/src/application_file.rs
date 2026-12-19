use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read, Write};
use std::mem::offset_of;
use std::os::windows::io::AsRawHandle;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use windows_sys::Wdk::Storage::FileSystem::{FileRenameInformation, NtSetInformationFile};
use windows_sys::Win32::Foundation::{RtlNtStatusToDosError, HANDLE};
use windows_sys::Win32::Storage::FileSystem::{
    FileDispositionInfo, SetFileInformationByHandle, FILE_DISPOSITION_INFO,
};

use crate::windows_access::number_of_links;
use crate::windows_names::is_simple_name;
use crate::WritableRoot;

/// Accès aux fichiers sous une racine applicative inscrite et épinglée.
pub struct ApplicationRoot<'a>(pub(crate) WritableRoot<'a>);

impl ApplicationRoot<'_> {
    /// Lit le fichier par un handle sans suivi de lien et sans partage en écriture.
    pub fn read_file(&self, name: &str, max_bytes: usize) -> io::Result<Option<Vec<u8>>> {
        let (mut file, metadata) = match self.0.directory.open_original(OsStr::new(name)) {
            Ok(opened) => opened,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let size = usize::try_from(metadata.len())
            .ok()
            .filter(|&size| size <= max_bytes)
            .ok_or(io::ErrorKind::FileTooLarge)?;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(size).map_err(io::Error::other)?;
        bytes.resize(size, 0);
        file.read_exact(&mut bytes)?;
        if file.read(&mut [0])? != 0 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(Some(bytes))
    }

    pub fn check_vacant_name(&self, name: &str) -> io::Result<()> {
        self.0.directory.check_vacant_name(OsStr::new(name))
    }

    /// Supprime un fichier applicatif ordinaire sous la racine épinglée.
    pub fn remove_file(&self, name: &OsStr) -> io::Result<()> {
        let file = self.0.directory.open_for_removal(name)?;
        mark_for_removal(&file)
    }

    /// Synchronise le fichier de travail avant publication sous un nom libre.
    pub fn publish_new(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let rename = Rename::new(name)?;
        self.check_vacant_name(name)?;
        static NEXT_STAGE: AtomicU64 = AtomicU64::new(0);
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?;
        let staging_name = format!(
            ".photo-finder-stage-{}-{}-{}.tmp",
            std::process::id(),
            time.as_nanos(),
            NEXT_STAGE.fetch_add(1, Ordering::Relaxed)
        );
        let mut staging = self
            .0
            .directory
            .create_staging_file(OsStr::new(&staging_name))?;
        let result = (|| {
            if number_of_links(&staging)? != 1 {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            staging.write_all(bytes)?;
            staging.sync_all()?;
            rename.publish(&staging)
        })();
        if result.is_err() && number_of_links(&staging).is_ok_and(|links| links == 1) {
            let _ = mark_for_removal(&staging);
        }
        result
    }
}

fn mark_for_removal(file: &File) -> io::Result<()> {
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: the disposition buffer and file handle remain live during the call.
    let result = unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfo,
            (&disposition as *const FILE_DISPOSITION_INFO).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

// FILE_RENAME_INFORMATION with room for an entire local filename.
#[repr(C)]
struct Rename {
    replace_if_exists: u32,
    root_directory: HANDLE,
    file_name_length: u32,
    file_name: [u16; 255],
}

impl Rename {
    fn new(name: &str) -> io::Result<Self> {
        let units: Vec<_> = name.encode_utf16().collect();
        let mut file_name = [0; 255];
        if !is_simple_name(name) || units.len() > file_name.len() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        file_name[..units.len()].copy_from_slice(&units);
        Ok(Self {
            replace_if_exists: 0,
            root_directory: null_mut(),
            file_name_length: (2 * units.len()) as u32,
            file_name,
        })
    }

    fn publish(&self, file: &File) -> io::Result<()> {
        let mut status_block = Default::default();
        // SAFETY: the live file handle and counted UTF-16 name remain valid for the call.
        // A simple name with a null root changes the name within the current directory.
        let status = unsafe {
            NtSetInformationFile(
                file.as_raw_handle(),
                &mut status_block,
                (self as *const Self).cast(),
                offset_of!(Self, file_name) as u32 + self.file_name_length,
                FileRenameInformation,
            )
        };
        if status < 0 {
            // SAFETY: status is the NTSTATUS returned above.
            let code = unsafe { RtlNtStatusToDosError(status) };
            return Err(io::Error::from_raw_os_error(code as i32));
        }
        Ok(())
    }
}
