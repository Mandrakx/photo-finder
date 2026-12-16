//! SQLite's native ABI, backed by sqlite-vfs DatabaseHandle for file I/O.
//! The sqlite-vfs 0.2 WIP WAL adapter returns different page allocations to
//! each connection. SQLite here receives genuinely shared, stable regions.
use crate::{handle::Handle, lock, lookup, next_id, Kind};
use rusqlite::ffi::*;
use sqlite_vfs::{DatabaseHandle, LockKind};
use std::ffi::{c_char, c_int, c_void, CStr};
use std::io::{self, ErrorKind, SeekFrom};
use std::ptr;
use std::sync::atomic::{fence, Ordering};
use std::sync::OnceLock;

pub const VFS_NAME: &str = "photo-finder-handles-v1";
type Vfs = sqlite3_vfs;
type File = sqlite3_file;

#[repr(C)]
struct OpenFile {
    base: File,
    owned: *mut Handle,
}

// SQLite supplies at least szOsFile aligned bytes to xOpen. Only a successful
// xOpen sets pMethods; all following calls have a live Handle until xClose.
// SQLite serializes calls on a connection. Different connections have distinct
// OpenFile/Handle allocations and synchronize their underlying Core.
unsafe fn handle<'a>(file: *mut File) -> &'a mut Handle {
    &mut *(*(file.cast::<OpenFile>())).owned
}

unsafe fn target(name: *const c_char) -> Option<(std::sync::Arc<crate::Core>, Kind, bool)> {
    if name.is_null() {
        return None;
    }
    lookup(CStr::from_ptr(name).to_str().ok()?)
}

unsafe extern "C" fn open(
    _: *mut Vfs,
    name: *const c_char,
    file: *mut File,
    flags: c_int,
    out: *mut c_int,
) -> c_int {
    (*file).pMethods = ptr::null();
    let Some((core, kind, readonly)) = target(name) else {
        return SQLITE_CANTOPEN;
    };
    let expected = match kind {
        Kind::Database => SQLITE_OPEN_MAIN_DB,
        Kind::Wal => SQLITE_OPEN_WAL,
        Kind::Journal => SQLITE_OPEN_MAIN_JOURNAL,
    };
    if flags & expected == 0 || flags & SQLITE_OPEN_DELETEONCLOSE != 0 {
        return SQLITE_CANTOPEN;
    }
    let Some(id) = next_id() else {
        return SQLITE_FULL;
    };
    let h = Handle {
        core,
        kind,
        id,
        readonly: readonly || flags & SQLITE_OPEN_READONLY != 0,
    };
    match h.size() {
        Ok(0) if kind != Kind::Database && flags & SQLITE_OPEN_CREATE == 0 => {
            return SQLITE_CANTOPEN
        }
        Ok(n) if n != 0 && flags & SQLITE_OPEN_EXCLUSIVE != 0 => return SQLITE_CANTOPEN,
        Err(_) => return SQLITE_IOERR_FSTAT,
        _ => (),
    }
    file.cast::<OpenFile>().write(OpenFile {
        base: File { pMethods: &METHODS },
        owned: Box::into_raw(Box::new(h)),
    });
    if !out.is_null() {
        *out = if readonly {
            (flags & !(SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE)) | SQLITE_OPEN_READONLY
        } else {
            flags
        };
    }
    SQLITE_OK
}

unsafe extern "C" fn delete(_: *mut Vfs, name: *const c_char, _: c_int) -> c_int {
    let Some((core, kind, readonly)) = target(name) else {
        return SQLITE_IOERR_DELETE;
    };
    if readonly || kind == Kind::Database {
        return SQLITE_IOERR_DELETE;
    }
    let mut file = lock(&core.files[kind as usize]);
    match file.set_len(0).and_then(|_| file.sync_all()) {
        Ok(()) => SQLITE_OK,
        Err(_) => SQLITE_IOERR_DELETE,
    }
}

unsafe extern "C" fn access(
    _: *mut Vfs,
    name: *const c_char,
    flags: c_int,
    out: *mut c_int,
) -> c_int {
    *out = 0;
    let Some((core, kind, readonly)) = target(name) else {
        return SQLITE_OK;
    };
    let size = lock(&core.files[kind as usize]).seek(SeekFrom::End(0));
    match size {
        Ok(n) => {
            *out = ((kind == Kind::Database || n != 0)
                && (!readonly || flags != SQLITE_ACCESS_READWRITE))
                .into();
            SQLITE_OK
        }
        Err(_) => SQLITE_IOERR_ACCESS,
    }
}

unsafe extern "C" fn pathname(
    _: *mut Vfs,
    name: *const c_char,
    capacity: c_int,
    out: *mut c_char,
) -> c_int {
    if target(name).is_none() {
        return SQLITE_CANTOPEN;
    }
    let bytes = CStr::from_ptr(name).to_bytes_with_nul();
    if capacity < 1 || bytes.len() > capacity as usize {
        return SQLITE_CANTOPEN;
    }
    ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast(), bytes.len());
    SQLITE_OK
}

pub fn register() -> rusqlite::Result<()> {
    static CODE: OnceLock<i32> = OnceLock::new();
    let rc = *CODE.get_or_init(|| unsafe {
        // Delegate only randomness, time and sleep to the platform. No host file,
        // dynamic loader or system-call entry point is installed on our VFS.
        let os = sqlite3_vfs_find(ptr::null());
        if os.is_null()
            || (*os).iVersion < 2
            || (*os).xRandomness.is_none()
            || (*os).xSleep.is_none()
            || (*os).xCurrentTime.is_none()
            || (*os).xCurrentTimeInt64.is_none()
        {
            return SQLITE_CANTOPEN;
        }
        let vfs = Box::new(Vfs {
            iVersion: 2,
            szOsFile: std::mem::size_of::<OpenFile>() as i32,
            mxPathname: 128,
            zName: c"photo-finder-handles-v1".as_ptr(),
            xOpen: Some(open),
            xDelete: Some(delete),
            xAccess: Some(access),
            xFullPathname: Some(pathname),
            xRandomness: Some(random),
            xSleep: Some(sleep),
            xCurrentTime: Some(time),
            xCurrentTimeInt64: Some(time64),
            pAppData: os.cast(),
            ..std::mem::zeroed()
        });
        // Exactly one process-lifetime registration. The table owns no handles.
        let raw = Box::into_raw(vfs);
        let rc = sqlite3_vfs_register(raw, 0);
        if rc != SQLITE_OK {
            drop(Box::from_raw(raw));
        }
        rc
    });
    if rc == SQLITE_OK {
        Ok(())
    } else {
        Err(rusqlite::Error::SqliteFailure(Error::new(rc), None))
    }
}

// Forward non-file primitives with their original VFS context.
unsafe fn platform(v: *mut Vfs) -> *mut Vfs {
    (*v).pAppData.cast()
}
unsafe extern "C" fn random(v: *mut Vfs, n: i32, out: *mut c_char) -> i32 {
    let os = platform(v);
    (*os).xRandomness.unwrap()(os, n, out)
}
unsafe extern "C" fn sleep(v: *mut Vfs, micros: i32) -> i32 {
    let os = platform(v);
    (*os).xSleep.unwrap()(os, micros)
}
unsafe extern "C" fn time(v: *mut Vfs, out: *mut f64) -> i32 {
    let os = platform(v);
    (*os).xCurrentTime.unwrap()(os, out)
}
unsafe extern "C" fn time64(v: *mut Vfs, out: *mut i64) -> i32 {
    let os = platform(v);
    (*os).xCurrentTimeInt64.unwrap()(os, out)
}

unsafe extern "C" fn close(file: *mut File) -> i32 {
    (*file).pMethods = ptr::null();
    drop(Box::from_raw((*(file.cast::<OpenFile>())).owned));
    SQLITE_OK
}

unsafe extern "C" fn read(file: *mut File, buf: *mut c_void, n: i32, offset: i64) -> i32 {
    if offset < 0 || n < 0 {
        return SQLITE_IOERR_READ;
    }
    ptr::write_bytes(buf.cast::<u8>(), 0, n as usize);
    let bytes = std::slice::from_raw_parts_mut(buf.cast::<u8>(), n as usize);
    match handle(file).read_exact_at(bytes, offset as u64) {
        Ok(()) => SQLITE_OK,
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => SQLITE_IOERR_SHORT_READ,
        Err(_) => SQLITE_IOERR_READ,
    }
}

fn status(result: io::Result<()>, error: i32) -> i32 {
    match result {
        Ok(()) => SQLITE_OK,
        Err(e) if e.kind() == ErrorKind::StorageFull => SQLITE_FULL,
        Err(e) if e.kind() == ErrorKind::PermissionDenied => SQLITE_READONLY,
        Err(_) => error,
    }
}

unsafe extern "C" fn write(file: *mut File, buf: *const c_void, n: i32, offset: i64) -> i32 {
    if offset < 0 || n < 0 {
        return SQLITE_IOERR_WRITE;
    }
    let bytes = std::slice::from_raw_parts(buf.cast::<u8>(), n as usize);
    status(
        handle(file).write_all_at(bytes, offset as u64),
        SQLITE_IOERR_WRITE,
    )
}
unsafe extern "C" fn truncate(file: *mut File, n: i64) -> i32 {
    if n < 0 {
        return SQLITE_IOERR_TRUNCATE;
    }
    status(handle(file).set_len(n as u64), SQLITE_IOERR_TRUNCATE)
}
unsafe extern "C" fn sync(file: *mut File, _: i32) -> i32 {
    status(handle(file).sync(false), SQLITE_IOERR_FSYNC)
}
unsafe extern "C" fn size(file: *mut File, out: *mut i64) -> i32 {
    match handle(file).size() {
        Ok(n) if n <= i64::MAX as u64 => {
            *out = n as i64;
            SQLITE_OK
        }
        _ => SQLITE_IOERR_FSTAT,
    }
}
unsafe extern "C" fn file_lock(file: *mut File, mode: i32) -> i32 {
    let mode = match mode {
        SQLITE_LOCK_NONE => LockKind::None,
        SQLITE_LOCK_SHARED => LockKind::Shared,
        SQLITE_LOCK_RESERVED => LockKind::Reserved,
        SQLITE_LOCK_PENDING => LockKind::Pending,
        SQLITE_LOCK_EXCLUSIVE => LockKind::Exclusive,
        _ => return SQLITE_IOERR_LOCK,
    };
    match handle(file).lock(mode) {
        Ok(true) => SQLITE_OK,
        Ok(false) => SQLITE_BUSY,
        Err(_) => SQLITE_IOERR_LOCK,
    }
}
unsafe extern "C" fn reserved(file: *mut File, out: *mut i32) -> i32 {
    match handle(file).reserved() {
        Ok(held) => {
            *out = held.into();
            SQLITE_OK
        }
        Err(_) => SQLITE_IOERR_CHECKRESERVEDLOCK,
    }
}
unsafe extern "C" fn control(_: *mut File, _: i32, _: *mut c_void) -> i32 {
    SQLITE_NOTFOUND
}
unsafe extern "C" fn sector(_: *mut File) -> i32 {
    4096
}
unsafe extern "C" fn characteristics(_: *mut File) -> i32 {
    0
}

unsafe extern "C" fn shm_map(
    file: *mut File,
    page: i32,
    size: i32,
    extend: i32,
    out: *mut *mut c_void,
) -> i32 {
    *out = ptr::null_mut();
    let h = handle(file);
    if h.kind != Kind::Database || page < 0 || size != 32768 {
        return SQLITE_IOERR_SHMMAP;
    }
    *out = lock(&h.core.index).map(h.id, page, extend != 0);
    SQLITE_OK
}
unsafe extern "C" fn shm_lock(file: *mut File, start: i32, n: i32, flags: i32) -> i32 {
    let h = handle(file);
    lock(&h.core.index).change_lock(h.id, start, n, flags)
}
unsafe extern "C" fn barrier(_: *mut File) {
    fence(Ordering::SeqCst);
}
unsafe extern "C" fn unmap(file: *mut File, delete: i32) -> i32 {
    let h = handle(file);
    lock(&h.core.index).unmap(h.id, delete != 0);
    SQLITE_OK
}

static METHODS: sqlite3_io_methods = sqlite3_io_methods {
    iVersion: 2,
    xClose: Some(close),
    xRead: Some(read),
    xWrite: Some(write),
    xTruncate: Some(truncate),
    xSync: Some(sync),
    xFileSize: Some(size),
    xLock: Some(file_lock),
    xUnlock: Some(file_lock),
    xCheckReservedLock: Some(reserved),
    xFileControl: Some(control),
    xSectorSize: Some(sector),
    xDeviceCharacteristics: Some(characteristics),
    xShmMap: Some(shm_map),
    xShmLock: Some(shm_lock),
    xShmBarrier: Some(barrier),
    xShmUnmap: Some(unmap),
    xFetch: None,
    xUnfetch: None,
};
