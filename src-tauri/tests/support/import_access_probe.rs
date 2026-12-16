//! Compiled only in the disposable QA copy of source-access.
use super::*;
use std::path::PathBuf;
use std::sync::OnceLock;

type FileKey = (u64, [u8; 16]);

struct AuditRoot {
    parent: FileKey,
    directory: FileKey,
    name: OsString,
    // Pin the original directory and every ancestor until process exit.
    pin: DirectoryChain,
}

static ROOT: OnceLock<AuditRoot> = OnceLock::new();

fn key(file: &File) -> io::Result<FileKey> {
    let info = file_id_info(file)?;
    Ok((info.VolumeSerialNumber, info.FileId.Identifier))
}

pub(super) fn classify(parent: &File, name: &OsStr) -> io::Result<Option<&'static str>> {
    let Some(root) = ROOT.get() else {
        return Ok(None);
    };
    let parent = key(parent)?;
    Ok(if parent == root.directory {
        Some("member")
    } else if parent == root.parent && name.eq_ignore_ascii_case(&root.name) {
        Some("root")
    } else {
        None
    })
}

pub fn install() -> io::Result<bool> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or_else(unproven)?);
    let directory = DirectoryChain::open(&path)?;
    let parent = DirectoryChain::open(path.parent().ok_or_else(unproven)?)?;
    ROOT.set(AuditRoot {
        parent: key(&parent.leaf().handle)?,
        directory: key(&directory.leaf().handle)?,
        name: path.file_name().ok_or_else(unproven)?.into(),
        pin: directory,
    })
    .map_err(|_| unproven())?;
    if args.next().as_deref() != Some(OsStr::new("--control")) {
        return Ok(false);
    }

    // Only the isolated, non-image witness gets a write-capable handle.
    // The first request conflicts with our read handle; the second is permitted.
    let directory = &ROOT.get().unwrap().pin.leaf().handle;
    let open = |access| {
        open_relative(
            directory,
            OsStr::new("witness.txt"),
            access,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
        )
    };
    let locked = open(GENERIC_READ)?;
    let rejected = open(GENERIC_WRITE).expect_err("expected a sharing violation");
    if rejected.raw_os_error() != Some(32) {
        return Err(rejected);
    }
    drop(locked);
    drop(open(GENERIC_WRITE)?);
    Ok(true)
}

// Forward every argument to the native function, recording the same scalar values
// even when Windows rejects the request before returning a file handle.
macro_rules! audited_create {
    ($target:expr, $handle:expr, $access:expr, $attrs:expr, $io:expr,
     $size:expr, $file_attrs:expr, $sharing:expr, $disposition:expr,
     $options:expr, $ea:expr, $ea_size:expr $(,)?) => {{
        let access = $access;
        let disposition = $disposition;
        let options = $options;
        let status = NtCreateFile(
            $handle,
            access,
            $attrs,
            $io,
            $size,
            $file_attrs,
            $sharing,
            disposition,
            options,
            $ea,
            $ea_size,
        );
        if let Some(target) = $target {
            eprintln!("PF_ACCESS {target} {access:x} {disposition:x} {options:x} {status:x}");
        }
        status
    }};
}
pub(super) use audited_create;
