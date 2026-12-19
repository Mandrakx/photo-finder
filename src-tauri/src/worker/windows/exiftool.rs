//! Lecture des métadonnées via un déploiement fixe d'ExifTool sous LPAC.
use super::{launch_program, Child, Runtime};
use crate::PublicError;
use chrono::{DateTime, Utc};
use photo_finder_indexer::metadata::{normalize_exiftool, ExtractedMetadata};
use source_access::{open_original, OriginalReader, SourceRef};
use std::fs::Metadata;
use std::io::{self, Read};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime};
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};

const ARGUMENTS: &str = r#"exiftool/exiftool -config "" -j -G1 -n -"#;
const MAX_INPUT: u64 = 512 * 1024 * 1024;
const MAX_JSON: u64 = 1024 * 1024;
const MAX_DIAGNOSTICS: u64 = 65536;
const DEADLINE: Duration = Duration::from_secs(30);

// Assign the still-suspended process before it can read image data.
pub(super) fn limit_process(
    process: windows_sys::Win32::Foundation::HANDLE,
) -> io::Result<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::*;
    let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = unsafe { OwnedHandle::from_raw_handle(handle) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_PROCESS_MEMORY
        | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    limits.ProcessMemoryLimit = 1024 * 1024 * 1024;
    unsafe {
        super::check(SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&limits).cast(),
            std::mem::size_of_val(&limits) as u32,
        ))?;
        super::check(AssignProcessToJobObject(handle, process))?;
    }
    Ok(job)
}

fn failed() -> PublicError {
    PublicError::from_code("INTERNAL_ERROR")
}

fn runtime_root() -> Result<PathBuf, &'static str> {
    let exe = std::env::current_exe().map_err(|_| "executable-path")?;
    Ok(exe
        .parent()
        .ok_or("executable-path")?
        .join("worker-runtime"))
}

fn pin_runtime(root: &Path) -> Result<[OriginalReader; 2], &'static str> {
    // Neither entry point handle is added to the inheritance list.
    let pin = |name| -> io::Result<OriginalReader> {
        let path = SourceRef::from_path(root.join(name))?;
        open_original(&path).map(|(reader, _)| reader)
    };
    Ok([
        pin(r"strawberry\perl\bin\perl.exe").map_err(|_| "perl-unreadable")?,
        pin("exiftool/exiftool").map_err(|_| "exiftool-unreadable")?,
    ])
}

/// Checks the adjacent runtime without opening or passing any photo to the worker.
pub fn check_metadata_worker() -> Result<(), &'static str> {
    let root = runtime_root()?;
    let _entries = pin_runtime(&root)?;
    let Child {
        process,
        input,
        output,
        _diagnostics,
    } = launch_program(
        &root,
        Runtime::ExifTool,
        r#"exiftool/exiftool -config "" -ver"#,
    )
    .map_err(|_| "exiftool-launch")?;
    drop(input);
    let mut code = 0;
    unsafe {
        let handle = process.handle.as_raw_handle();
        if WaitForSingleObject(handle, DEADLINE.as_millis() as u32) != WAIT_OBJECT_0 {
            return Err("exiftool-version-wait");
        }
        if GetExitCodeProcess(handle, &mut code) == 0 || code != 0 {
            return Err("exiftool-version-exit");
        }
    }
    let version = read_bounded(output, 128).map_err(|_| "exiftool-version-output")?;
    if std::str::from_utf8(&version)
        .ok()
        .and_then(|value| value.trim().parse::<f64>().ok())
        .is_none()
    {
        return Err("exiftool-version-output");
    }
    Ok(())
}

fn check_revision(meta: &Metadata, size: u64, modified: SystemTime) -> Result<(), PublicError> {
    if meta.len() != size || meta.modified().ok() != Some(modified) {
        return Err(PublicError::from_code("REVISION_CONFLICT"));
    }
    Ok(())
}

enum Complete {
    Input(OriginalReader),
    Output(Vec<u8>),
    Diagnostics,
}

fn spawn_io(
    send: &Sender<io::Result<Complete>>,
    task: impl FnOnce() -> io::Result<Complete> + Send + 'static,
) -> Result<(), PublicError> {
    let send = send.clone();
    thread::Builder::new()
        .spawn(move || {
            let _ = send.send(task());
        })
        .map_err(|_| failed())?;
    Ok(())
}

fn read_bounded(stream: impl Read, max: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stream.take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(io::Error::other("Réponse trop longue."));
    }
    Ok(bytes)
}

/// Extrait une seule fiche pour la révision inventoriée. Le processus enfant
/// reçoit les octets sur stdin et n'hérite d'aucun handle de source.
pub fn extract_metadata(
    source: &SourceRef,
    size: u64,
    modified: SystemTime,
) -> Result<ExtractedMetadata, PublicError> {
    if size > MAX_INPUT {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    let (mut original, before) =
        open_original(source).map_err(|_| PublicError::from_code("SOURCE_OFFLINE"))?;
    check_revision(&before, size, modified)?;
    let timestamp: DateTime<Utc> = before.modified().map_err(|_| failed())?.into();
    let deadline = Instant::now() + DEADLINE;
    let unsafe_runtime = || PublicError::from_code("UNSAFE_DESTINATION");
    let root = runtime_root().map_err(|_| unsafe_runtime())?;
    let _entries = pin_runtime(&root).map_err(|_| unsafe_runtime())?;
    let Child {
        process,
        mut input,
        output,
        _diagnostics: stderr,
    } = launch_program(&root, Runtime::ExifTool, ARGUMENTS).map_err(|_| unsafe_runtime())?;
    let (tx, rx) = mpsc::channel();
    spawn_io(&tx, move || {
        let written = io::copy(&mut (&mut original).take(size), &mut input)?;
        if written != size {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Révision incomplète.",
            ));
        }
        Ok(Complete::Input(original))
    })?;
    spawn_io(&tx, move || {
        Ok(Complete::Output(read_bounded(output, MAX_JSON)?))
    })?;
    spawn_io(&tx, move || {
        read_bounded(stderr, MAX_DIAGNOSTICS)?;
        Ok(Complete::Diagnostics)
    })?;
    drop(tx);
    let mut source_handle = None;
    let mut json = None;
    for _ in 0..3 {
        match rx
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|_| failed())?
            .map_err(|_| failed())?
        {
            Complete::Input(handle) => source_handle = Some(handle),
            Complete::Output(bytes) => json = Some(bytes),
            Complete::Diagnostics => {}
        }
    }
    let remaining = deadline.saturating_duration_since(Instant::now());
    let mut exit_code = 0;
    unsafe {
        if WaitForSingleObject(process.handle.as_raw_handle(), remaining.as_millis() as u32)
            != WAIT_OBJECT_0
            || GetExitCodeProcess(process.handle.as_raw_handle(), &mut exit_code) == 0
            || exit_code != 0
        {
            return Err(failed());
        }
    }
    let metadata = normalize_exiftool(&json.ok_or_else(failed)?, Some(&timestamp.to_rfc3339()))
        .map_err(|_| failed())?;
    let after = source_handle
        .ok_or_else(failed)?
        .metadata()
        .map_err(|_| failed())?;
    check_revision(&after, size, modified)?;
    Ok(metadata)
}

#[cfg(test)]
mod tests {
    use super::*;
    use photo_finder_indexer::metadata::DateSource;

    #[test]
    fn rejects_oversized_exiftool_output() {
        assert!(read_bounded(&b"abc"[..], 2).is_err());
        assert_eq!(read_bounded(&b"ab"[..], 2).unwrap(), b"ab");
    }

    #[test]
    #[ignore = "run tests/qualify-exiftool.ps1 with the isolated Perl and ExifTool deployment"]
    fn confined_extraction() {
        let base = std::env::current_exe().unwrap();
        let base = base.parent().unwrap();
        let path = base.join("source").join("fixture.jpg");
        let before = path.metadata().unwrap();
        let source = SourceRef::from_path(path).unwrap();
        let modified = before.modified().unwrap();
        let m = extract_metadata(&source, before.len(), modified)
            .map_err(|err| serde_json::to_string(&err).unwrap())
            .unwrap();
        assert_eq!(m.model.as_deref(), Some("Appareil"));
        assert_eq!(m.keywords, ["Été", "Voyage"]);
        let date = m.date.unwrap();
        assert_eq!(date.source, DateSource::OriginalFileModified);
        assert_eq!(date.offset.as_deref(), Some("+00:00"));
        let timestamp: DateTime<Utc> = modified.into();
        let fallback = normalize_exiftool(b"[{}]", Some(&timestamp.to_rfc3339())).unwrap();
        assert_eq!(Some(date), fallback.date);
        let conflict = extract_metadata(&source, before.len() + 1, modified).unwrap_err();
        assert_eq!(
            serde_json::to_value(conflict).unwrap()["code"],
            "REVISION_CONFLICT"
        );

        // Test-only Perl invocation using this qualification directory's synthetic fixtures.
        let args = r#"-MFcntl=:DEFAULT -MErrno=EACCES -e "for my $mode (O_RDONLY,O_WRONLY) { sysopen(my $fh,'../source/fixture.jpg',$mode) and exit(2); $! == EACCES or exit(3) } opendir(my $dh,'../source') and exit(4); exit(0)""#;
        let child = launch_program(&base.join("worker-runtime"), Runtime::ExifTool, args).unwrap();
        let mut code = 0;
        unsafe {
            assert_eq!(
                WaitForSingleObject(child.process.handle.as_raw_handle(), 15000),
                WAIT_OBJECT_0
            );
            super::super::check(GetExitCodeProcess(
                child.process.handle.as_raw_handle(),
                &mut code,
            ))
            .unwrap();
        }
        assert_eq!(code, 0, "source probe");
    }
}
