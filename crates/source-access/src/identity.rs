use std::fs::{File, OpenOptions};
use std::io;
use std::mem::MaybeUninit;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::{
    FileIdInfo, GetFileInformationByHandleEx, FILE_ID_INFO,
};

use crate::UnsafeDestination;

const FILE_SHARE_READ: u32 = 1;
const FILE_SHARE_WRITE: u32 = 2;
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

/// Identité réelle d’un répertoire : numéro de volume et identifiant de fichier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct FileId {
    volume: u64,
    file: [u8; 16],
}

/// Répertoire ouvert sans partage de suppression ni de renommage :
/// tant que le handle vit, le dossier et ses parents ne peuvent pas être substitués.
pub(crate) struct HeldDirectory {
    _file: File,
    id: FileId,
}

impl HeldDirectory {
    pub(crate) fn open(path: &Path) -> Result<Self, UnsafeDestination> {
        let file = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .map_err(|_| UnsafeDestination)?;
        let id = file_id(&file).map_err(|_| UnsafeDestination)?;
        Ok(Self { _file: file, id })
    }

    pub(crate) fn id(&self) -> FileId {
        self.id
    }
}

fn file_id(file: &File) -> io::Result<FileId> {
    let mut info = MaybeUninit::<FILE_ID_INFO>::zeroed();
    // SAFETY: handle valide pendant l’appel ; le tampon a la taille de FILE_ID_INFO.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileIdInfo,
            info.as_mut_ptr().cast(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: l’appel a réussi et a rempli la structure.
    let info = unsafe { info.assume_init() };
    Ok(FileId {
        volume: info.VolumeSerialNumber,
        file: info.FileId.Identifier,
    })
}

/// Identités du répertoire et de tous ses parents. Toute erreur de lecture refuse.
pub(crate) fn ancestry_ids(path: &Path) -> Result<Vec<FileId>, UnsafeDestination> {
    path.ancestors()
        .map(|ancestor| HeldDirectory::open(ancestor).map(|dir| dir.id()))
        .collect()
}

/// Vrai si l’un des deux répertoires est identique à l’autre ou contenu dans l’autre.
pub(crate) fn overlaps(a: &Path, b: &Path) -> Result<bool, UnsafeDestination> {
    let (a_ids, b_ids) = (ancestry_ids(a)?, ancestry_ids(b)?);
    // Le premier élément est le répertoire lui-même.
    Ok(b_ids.contains(&a_ids[0]) || a_ids.contains(&b_ids[0]))
}
