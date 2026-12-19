use std::ffi::{OsStr, OsString};
use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::mem::offset_of;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::path::{Component, Path, Prefix};
use std::ptr::{null, null_mut};

use windows_sys::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows_sys::Wdk::Storage::FileSystem::{
    FileRenameInformationEx, NtCreateFile, NtSetInformationFile, FILE_CREATE, FILE_DIRECTORY_FILE,
    FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT,
    NTCREATEFILE_CREATE_DISPOSITION, NTCREATEFILE_CREATE_OPTIONS,
};
use windows_sys::Win32::Foundation::{
    RtlNtStatusToDosError, ERROR_NO_MORE_FILES, GENERIC_READ, GENERIC_WRITE, HANDLE,
    OBJ_CASE_INSENSITIVE, OBJ_DONT_REPARSE, STATUS_FILE_IS_A_DIRECTORY, UNICODE_STRING,
};
use windows_sys::Win32::Storage::FileSystem::{
    FileDispositionInfo, FileIdExtdDirectoryInfo, FileIdExtdDirectoryRestartInfo, FileIdInfo, FileRemoteProtocolInfo,
    GetDriveTypeW, GetFileInformationByHandle, GetFileInformationByHandleEx,
    GetFinalPathNameByHandleW, GetVolumeInformationByHandleW, SetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, DELETE,
    FILE_ACCESS_RIGHTS, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_ID_EXTD_DIR_INFO, FILE_ID_INFO, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES,
    FILE_REMOTE_PROTOCOL_INFO, FILE_RENAME_INFO, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TRAVERSE, SYNCHRONIZE,
    VOLUME_NAME_GUID,
};
use windows_sys::Win32::System::WindowsProgramming::{
    DRIVE_FIXED, REMOTE_PROTOCOL_INFO_FLAG_OFFLINE,
};

use crate::windows_names::is_simple_name;

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct DirectoryIdentity {
    volume: String,
    file: [u8; 16],
}

impl DirectoryIdentity {
    pub(crate) fn catalog_key(&self) -> Vec<u8> {
        let mut key = b"windows-local-v1\0".to_vec();
        key.extend_from_slice(self.volume.as_bytes());
        key.extend_from_slice(&self.file);
        key
    }
}

struct Directory {
    handle: File,
    identity: DirectoryIdentity,
    serial: u64,
}

pub(crate) struct DirectoryChain {
    // Keep every ancestor pinned with sharing that denies rename and deletion.
    directories: Vec<Directory>,
}

impl DirectoryChain {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        Self::open_with_leaf_access(path, 0, false)
    }

    pub(crate) fn open_for_inventory(path: &Path) -> io::Result<Self> {
        Self::open_with_leaf_access(path, FILE_LIST_DIRECTORY, false)
    }

    pub(crate) fn open_smb(share: &str, components: &[String]) -> io::Result<Self> {
        let handle = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(share)?;
        let mut directories = vec![directory(handle, share)?];
        check_smb(&directories[0].handle)?;
        for component in components {
            let parent = directories.last().ok_or_else(unproven)?;
            let handle = open_relative(
                &parent.handle,
                OsStr::new(component),
                FILE_READ_ATTRIBUTES | FILE_TRAVERSE,
                FILE_OPEN,
                FILE_DIRECTORY_FILE,
            )?;
            let child = directory(handle, share)?;
            check_smb(&child.handle)?;
            if child.serial != parent.serial {
                return Err(unproven());
            }
            directories.push(child);
        }
        if directories[0].serial == 0 {
            return Err(unproven());
        }
        Ok(Self { directories })
    }

    pub(crate) fn volume_file_identity(&self) -> (u64, [u8; 16]) {
        (self.leaf().serial, self.leaf().identity.file)
    }

    pub(crate) fn open_for_documents(path: &Path) -> io::Result<Self> {
        Self::open_with_leaf_access(path, FILE_LIST_DIRECTORY, true)
    }

    fn open_with_leaf_access(
        path: &Path,
        leaf_access: FILE_ACCESS_RIGHTS,
        publish_documents: bool,
    ) -> io::Result<Self> {
        let mut components = path.components();
        let Some(Component::Prefix(prefix)) = components.next() else {
            return Err(unproven());
        };
        let Prefix::Disk(letter) = prefix.kind() else {
            return Err(unproven());
        };
        if components.next() != Some(Component::RootDir) {
            return Err(unproven());
        }

        let mut components = components.peekable();
        let root = open_volume_root(
            letter,
            if components.peek().is_none() {
                leaf_access
            } else {
                0
            },
        )?;
        let volume = volume_guid(&root)?;
        check_filesystem(&root)?;
        let mut directories = vec![directory(root, &volume)?];

        while let Some(component) = components.next() {
            let Component::Normal(name) = component else {
                return Err(unproven());
            };
            let parent = directories.last().expect("volume root exists");
            let is_leaf = components.peek().is_none();
            let share = if is_leaf && publish_documents {
                // A relative rename opens the application directory for adding a file.
                FILE_SHARE_READ | FILE_SHARE_WRITE
            } else {
                FILE_SHARE_READ
            };
            let handle = open_relative_shared(
                &parent.handle,
                name,
                FILE_READ_ATTRIBUTES
                    | if publish_documents {
                        FILE_LIST_DIRECTORY
                    } else {
                        0
                    }
                    | FILE_TRAVERSE
                    | if components.peek().is_none() {
                        leaf_access
                    } else {
                        0
                    },
                FILE_OPEN,
                FILE_DIRECTORY_FILE,
                share,
            )?;
            let child = directory(handle, &volume)?;
            if child.serial != parent.serial {
                return Err(unproven());
            }
            directories.push(child);
        }
        Ok(Self { directories })
    }

    pub(crate) fn identity(&self) -> &DirectoryIdentity {
        &self.leaf().identity
    }

    pub(crate) fn enumerate(&self) -> io::Result<DirectoryEnumeration> {
        let leaf = self.leaf();
        Ok(DirectoryEnumeration {
            directory: Directory {
                handle: leaf.handle.try_clone()?,
                identity: leaf.identity.clone(),
                serial: leaf.serial,
            },
            started: false,
        })
    }

    pub(crate) fn overlaps(&self, other: &Self) -> bool {
        self.directories
            .iter()
            .any(|entry| &entry.identity == other.identity())
            || other
                .directories
                .iter()
                .any(|entry| &entry.identity == self.identity())
    }

    pub(crate) fn open_original(&self, name: &OsStr) -> io::Result<(File, Metadata)> {
        let file = open_relative(
            &self.leaf().handle,
            name,
            GENERIC_READ,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
        )?;
        let metadata = file.metadata()?;
        if !metadata.is_file()
            || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || number_of_links(&file)? != 1
        {
            return Err(unproven());
        }
        Ok((file, metadata))
    }

    pub(crate) fn create_output(&self, name: &OsStr) -> io::Result<File> {
        open_relative(
            &self.leaf().handle,
            name,
            GENERIC_WRITE,
            FILE_CREATE,
            FILE_NON_DIRECTORY_FILE,
        )
    }

    pub(crate) fn create_catalog_member(&self, name: &OsStr) -> io::Result<File> {
        open_relative(
            &self.leaf().handle,
            name,
            GENERIC_READ | GENERIC_WRITE,
            FILE_CREATE,
            FILE_NON_DIRECTORY_FILE,
        )
    }

    pub(crate) fn create_child_directory(&self, name: &OsStr) -> io::Result<()> {
        open_relative(
            &self.leaf().handle,
            name,
            FILE_READ_ATTRIBUTES | FILE_TRAVERSE,
            FILE_CREATE,
            FILE_DIRECTORY_FILE,
        )
        .map(drop)
    }

    pub(crate) fn own_catalog_marker(&self, name: &OsStr) -> io::Result<File> {
        let file = open_relative_shared(
            &self.leaf().handle,
            name,
            GENERIC_READ,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
            0,
        )?;
        catalog_file_key(&file)?;
        Ok(file)
    }

    /// Inspect by handle before requesting write access. The inspection handle
    /// denies delete sharing until the writable handle has taken over the pin.
    pub(crate) fn reopen_catalog_member(&self, name: &OsStr, expected: &[u8]) -> io::Result<File> {
        let parent = &self.leaf().handle;
        let pin = open_relative_shared(
            parent,
            name,
            GENERIC_READ,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
        )?;
        if catalog_file_key(&pin)? != expected {
            return Err(unproven());
        }
        let file = open_relative(
            parent,
            name,
            GENERIC_READ | GENERIC_WRITE,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
        )?;
        if catalog_file_key(&file)? != expected {
            return Err(unproven());
        }
        Ok(file)
    }

    pub(crate) fn open_for_removal(&self, name: &OsStr) -> io::Result<File> {
        let file = open_relative(
            &self.leaf().handle,
            name,
            DELETE | FILE_READ_ATTRIBUTES,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
        )?;
        catalog_file_key(&file)?;
        Ok(file)
    }

    pub(crate) fn create_staging_file(&self, name: &OsStr) -> io::Result<File> {
        open_relative(
            &self.leaf().handle,
            name,
            GENERIC_WRITE | DELETE | FILE_READ_ATTRIBUTES,
            FILE_CREATE,
            FILE_NON_DIRECTORY_FILE,
        )
    }

    pub(crate) fn create_directory(&self, name: &OsStr) -> io::Result<()> {
        let handle = open_relative(
            &self.leaf().handle,
            name,
            FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | FILE_TRAVERSE,
            FILE_CREATE,
            FILE_DIRECTORY_FILE,
        )?;
        let child = directory(handle, &self.leaf().identity.volume)?;
        if child.serial != self.leaf().serial {
            return Err(unproven());
        }
        Ok(())
    }

    pub(crate) fn document_names(&self) -> io::Result<Vec<OsString>> {
        let mut enumeration = self.enumerate()?;
        let mut buffer = [0u64; 4096];
        let mut names = Vec::new();
        while let Some(entries) = enumeration.next_page(&mut buffer)? {
            names.extend(entries.into_iter().map(|entry| entry.name));
        }
        Ok(names)
    }

    pub(crate) fn publish_document(
        &self,
        name: &OsStr,
        temporary: &OsStr,
        bytes: &[u8],
    ) -> io::Result<()> {
        use io::Write;

        if !name.to_str().is_some_and(is_simple_name) {
            return Err(unproven());
        }
        let mut staged = open_relative(
            &self.leaf().handle,
            temporary,
            GENERIC_WRITE | DELETE | FILE_READ_ATTRIBUTES,
            FILE_CREATE,
            FILE_NON_DIRECTORY_FILE,
        )?;
        let result = (|| {
            if number_of_links(&staged)? != 1 {
                return Err(unproven());
            }
            staged.write_all(bytes)?;
            staged.sync_all()?;
            rename_document(&staged, &self.leaf().handle, name)
        })();
        if result.is_err() && number_of_links(&staged).is_ok_and(|links| links == 1) {
            let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
            // SAFETY: this is the live, exclusively created staging handle.
            unsafe {
                SetFileInformationByHandle(
                    staged.as_raw_handle(),
                    FileDispositionInfo,
                    (&disposition as *const FILE_DISPOSITION_INFO).cast(),
                    size_of::<FILE_DISPOSITION_INFO>() as u32,
                );
            }
        }
        result
    }

    pub(crate) fn check_vacant_name(&self, name: &OsStr) -> io::Result<()> {
        match open_relative(
            &self.leaf().handle,
            name,
            FILE_READ_ATTRIBUTES,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
        ) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
            Ok(_) => Err(io::Error::from(io::ErrorKind::AlreadyExists)),
        }
    }

    fn leaf(&self) -> &Directory {
        self.directories.last().expect("volume root exists")
    }
}

pub(crate) struct DirectoryEntry {
    pub(crate) name: OsString,
    attributes: u32,
    file_id: [u8; 16],
}

impl DirectoryEntry {
    pub(crate) fn is_directory(&self) -> bool {
        self.attributes & FILE_ATTRIBUTE_DIRECTORY != 0
    }

    pub(crate) fn is_redirected(&self) -> bool {
        self.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
}

pub(crate) struct DirectoryEnumeration {
    directory: Directory,
    started: bool,
}

impl DirectoryEnumeration {
    pub(crate) fn identity(&self) -> &DirectoryIdentity {
        &self.directory.identity
    }

    pub(crate) fn next_page(
        &mut self,
        buffer: &mut [u64],
    ) -> io::Result<Option<Vec<DirectoryEntry>>> {
        let class = if self.started {
            FileIdExtdDirectoryInfo
        } else {
            FileIdExtdDirectoryRestartInfo
        };
        self.started = true;
        // SAFETY: the directory is live, and the aligned buffer holds the advertised byte count.
        let success = unsafe {
            GetFileInformationByHandleEx(
                self.directory.handle.as_raw_handle(),
                class,
                buffer.as_mut_ptr().cast(),
                size_of_val(buffer) as u32,
            )
        };
        if success == 0 {
            let error = io::Error::last_os_error();
            return if error.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
                Ok(None)
            } else {
                Err(error)
            };
        }
        // SAFETY: the initialized u64 buffer remains borrowed for the byte view's lifetime.
        let bytes =
            unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast(), size_of_val(buffer)) };
        decode_entries(bytes).map(Some)
    }

    pub(crate) fn child(&self, entry: &DirectoryEntry) -> io::Result<Self> {
        let handle = open_relative(
            &self.directory.handle,
            &entry.name,
            FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | FILE_TRAVERSE,
            FILE_OPEN,
            FILE_DIRECTORY_FILE,
        )?;
        let child = directory(handle, &self.directory.identity.volume)?;
        if child.serial != self.directory.serial || child.identity.file != entry.file_id {
            return Err(unproven());
        }
        Ok(Self {
            directory: child,
            started: false,
        })
    }

    pub(crate) fn inspect_file(&self, entry: &DirectoryEntry) -> io::Result<Metadata> {
        self.open_file(entry, FILE_READ_ATTRIBUTES)
            .map(|(_, metadata)| metadata)
    }

    pub(crate) fn read_file(&self, entry: &DirectoryEntry) -> io::Result<(File, Metadata)> {
        self.open_file(entry, GENERIC_READ)
    }

    fn open_file(
        &self,
        entry: &DirectoryEntry,
        access: FILE_ACCESS_RIGHTS,
    ) -> io::Result<(File, Metadata)> {
        let handle = open_relative(
            &self.directory.handle,
            &entry.name,
            access,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
        )?;
        let metadata = handle.metadata()?;
        let info = file_id_info(&handle)?;
        if !metadata.is_file()
            || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || number_of_links(&handle)? != 1
            || info.VolumeSerialNumber != self.directory.serial
            || info.FileId.Identifier != entry.file_id
        {
            return Err(unproven());
        }
        Ok((handle, metadata))
    }
}

fn decode_entries(mut data: &[u8]) -> io::Result<Vec<DirectoryEntry>> {
    const NAME: usize = offset_of!(FILE_ID_EXTD_DIR_INFO, FileName);
    const ID: usize = offset_of!(FILE_ID_EXTD_DIR_INFO, FileId);
    let mut entries = Vec::new();
    loop {
        let header = data.get(..NAME).ok_or_else(unproven)?;
        let field = |offset| u32::from_ne_bytes(header[offset..offset + 4].try_into().unwrap());
        let next = field(offset_of!(FILE_ID_EXTD_DIR_INFO, NextEntryOffset)) as usize;
        let name_length = field(offset_of!(FILE_ID_EXTD_DIR_INFO, FileNameLength)) as usize;
        let end = NAME.checked_add(name_length).ok_or_else(unproven)?;
        if name_length == 0
            || !name_length.is_multiple_of(2)
            || (next != 0 && (next < end || !next.is_multiple_of(8)))
        {
            return Err(unproven());
        }
        let units: Vec<_> = data
            .get(NAME..end)
            .ok_or_else(unproven)?
            .chunks_exact(2)
            .map(|pair| u16::from_ne_bytes([pair[0], pair[1]]))
            .collect();
        if units != [u16::from(b'.')] && units != [u16::from(b'.'); 2] {
            entries.push(DirectoryEntry {
                name: OsString::from_wide(&units),
                attributes: field(offset_of!(FILE_ID_EXTD_DIR_INFO, FileAttributes)),
                file_id: header[ID..ID + 16].try_into().unwrap(),
            });
        }
        if next == 0 {
            return Ok(entries);
        }
        data = data.get(next..).ok_or_else(unproven)?;
    }
}

fn unproven() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidInput)
}

fn open_volume_root(letter: u8, extra_access: FILE_ACCESS_RIGHTS) -> io::Result<File> {
    let drive = [u16::from(letter), u16::from(b':'), u16::from(b'\\'), 0];
    // SAFETY: drive is a NUL-terminated drive root, alive for the call.
    if unsafe { GetDriveTypeW(drive.as_ptr()) } != DRIVE_FIXED {
        return Err(unproven());
    }
    OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE | extra_access)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(format!(r"\\?\{}:\", char::from(letter)))
}

fn volume_guid(root: &File) -> io::Result<String> {
    let mut buffer = [0u16; 64];
    // SAFETY: root is live and buffer can hold the advertised number of UTF-16 units.
    let length = unsafe {
        GetFinalPathNameByHandleW(
            root.as_raw_handle(),
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            VOLUME_NAME_GUID,
        )
    } as usize;
    if length == 0 {
        return Err(io::Error::last_os_error());
    }
    if length >= buffer.len() {
        return Err(unproven());
    }
    let path = String::from_utf16(&buffer[..length])
        .map_err(|_| unproven())?
        .to_ascii_uppercase();
    let guid = path
        .strip_prefix(r"\\?\VOLUME{")
        .and_then(|value| value.strip_suffix("}\\"));
    if !guid.is_some_and(|value| {
        value.len() == 36
            && value
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    }) {
        return Err(unproven());
    }
    Ok(path)
}

fn check_filesystem(root: &File) -> io::Result<()> {
    let mut filesystem = [0u16; 16];
    // SAFETY: all optional outputs are null except for the writable filesystem buffer.
    let success = unsafe {
        GetVolumeInformationByHandleW(
            root.as_raw_handle(),
            null_mut(),
            0,
            null_mut(),
            null_mut(),
            null_mut(),
            filesystem.as_mut_ptr(),
            filesystem.len() as u32,
        )
    };
    if success == 0 {
        return Err(io::Error::last_os_error());
    }
    let length = filesystem
        .iter()
        .position(|&unit| unit == 0)
        .ok_or_else(unproven)?;
    let name = String::from_utf16_lossy(&filesystem[..length]);
    if !matches!(name.as_str(), "NTFS" | "ReFS") {
        return Err(unproven());
    }
    Ok(())
}

fn check_smb(handle: &File) -> io::Result<()> {
    const WNNC_NET_SMB: u32 = 0x0002_0000;
    // The Windows protocol query rejects an output buffer with insufficient alignment.
    #[repr(C, align(16))]
    struct ProtocolBuffer(FILE_REMOTE_PROTOCOL_INFO);
    let mut buffer = ProtocolBuffer(FILE_REMOTE_PROTOCOL_INFO::default());
    let info = &mut buffer.0;
    // SAFETY: the live directory handle and sized output buffer match FileRemoteProtocolInfo.
    let success = unsafe {
        GetFileInformationByHandleEx(
            handle.as_raw_handle(),
            FileRemoteProtocolInfo,
            (info as *mut FILE_REMOTE_PROTOCOL_INFO).cast(),
            size_of::<FILE_REMOTE_PROTOCOL_INFO>() as u32,
        )
    };
    if success == 0 {
        return Err(io::Error::last_os_error());
    }
    if info.StructureSize < 20
        || info.Protocol != WNNC_NET_SMB
        || info.ProtocolMajorVersion < 2
        || info.Flags & REMOTE_PROTOCOL_INFO_FLAG_OFFLINE != 0
    {
        return Err(unproven());
    }
    Ok(())
}

fn directory(handle: File, volume: &str) -> io::Result<Directory> {
    let metadata = handle.metadata()?;
    if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(unproven());
    }

    let info = file_id_info(&handle)?;
    if info.FileId.Identifier == [0; 16] {
        return Err(unproven());
    }
    Ok(Directory {
        handle,
        identity: DirectoryIdentity {
            volume: volume.into(),
            file: info.FileId.Identifier,
        },
        serial: info.VolumeSerialNumber,
    })
}

fn file_id_info(handle: &File) -> io::Result<FILE_ID_INFO> {
    let mut info = FILE_ID_INFO::default();
    // SAFETY: the live directory handle and the sized FILE_ID_INFO buffer match FileIdInfo.
    let success = unsafe {
        GetFileInformationByHandleEx(
            handle.as_raw_handle(),
            FileIdInfo,
            (&mut info as *mut FILE_ID_INFO).cast(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    };
    if success == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info)
}

pub(crate) fn catalog_file_key(file: &File) -> io::Result<[u8; 24]> {
    let metadata = file.metadata()?;
    if !metadata.is_file()
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || number_of_links(file)? != 1
    {
        return Err(unproven());
    }
    let id = file_id_info(file)?;
    if id.FileId.Identifier == [0; 16] {
        return Err(unproven());
    }
    let mut key = [0; 24];
    key[..8].copy_from_slice(&id.VolumeSerialNumber.to_le_bytes());
    key[8..].copy_from_slice(&id.FileId.Identifier);
    Ok(key)
}

pub(crate) fn number_of_links(file: &File) -> io::Result<u32> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: info is a writable result buffer and file owns the live handle.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info.nNumberOfLinks)
}

fn rename_document(staged: &File, parent: &File, name: &OsStr) -> io::Result<()> {
    if !name.to_str().is_some_and(is_simple_name) {
        return Err(unproven());
    }
    let units: Vec<u16> = name.encode_wide().collect();
    let name_bytes = std::mem::size_of_val(units.as_slice());
    let offset = offset_of!(FILE_RENAME_INFO, FileName);
    let len = (offset + name_bytes).max(size_of::<FILE_RENAME_INFO>());
    let mut buffer = vec![0usize; len.div_ceil(size_of::<usize>())];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // SAFETY: the aligned buffer holds the fixed header and the full UTF-16 name.
    let status = unsafe {
        (*info).Anonymous.Flags = 0;
        (*info).RootDirectory = parent.as_raw_handle();
        (*info).FileNameLength = name_bytes as u32;
        std::ptr::copy_nonoverlapping(units.as_ptr(), (*info).FileName.as_mut_ptr(), units.len());
        NtSetInformationFile(
            staged.as_raw_handle(),
            &mut Default::default(),
            info.cast(),
            len as u32,
            FileRenameInformationEx,
        )
    };
    if status < 0 {
        // SAFETY: status is the NTSTATUS returned by NtSetInformationFile.
        return Err(io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(status) } as i32,
        ));
    }
    Ok(())
}

fn open_relative(
    parent: &File,
    name: &OsStr,
    access: FILE_ACCESS_RIGHTS,
    disposition: NTCREATEFILE_CREATE_DISPOSITION,
    options: NTCREATEFILE_CREATE_OPTIONS,
) -> io::Result<File> {
    open_relative_shared(parent, name, access, disposition, options, FILE_SHARE_READ)
}

fn open_relative_shared(
    parent: &File,
    name: &OsStr,
    access: FILE_ACCESS_RIGHTS,
    disposition: NTCREATEFILE_CREATE_DISPOSITION,
    options: NTCREATEFILE_CREATE_OPTIONS,
    sharing: u32,
) -> io::Result<File> {
    if !name.to_str().is_some_and(is_simple_name) {
        return Err(unproven());
    }
    let mut units: Vec<u16> = name.encode_wide().collect();
    let bytes = u16::try_from(units.len().saturating_mul(2)).map_err(|_| unproven())?;
    let mut name = UNICODE_STRING {
        Length: bytes,
        MaximumLength: bytes,
        Buffer: units.as_mut_ptr(),
    };
    let attributes = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent.as_raw_handle(),
        ObjectName: &mut name,
        Attributes: OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE,
        ..Default::default()
    };
    let mut handle: HANDLE = null_mut();
    let mut status_block = Default::default();
    // SAFETY: attributes reference a live parent and a single counted UTF-16 component.
    // Both output pointers stay valid throughout the synchronous call.
    let status = unsafe {
        NtCreateFile(
            &mut handle,
            access | SYNCHRONIZE,
            &attributes,
            &mut status_block,
            null(),
            FILE_ATTRIBUTE_NORMAL,
            sharing,
            disposition,
            options | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
            null(),
            0,
        )
    };
    if status < 0 {
        if status == STATUS_FILE_IS_A_DIRECTORY {
            return Err(unproven());
        }
        // SAFETY: status is the NTSTATUS returned by NtCreateFile.
        let code = unsafe { RtlNtStatusToDosError(status) };
        return Err(io::Error::from_raw_os_error(code as i32));
    }
    if handle.is_null() {
        return Err(unproven());
    }
    // SAFETY: NtCreateFile succeeded and handed this caller ownership of a new handle.
    Ok(unsafe { File::from_raw_handle(handle) })
}
