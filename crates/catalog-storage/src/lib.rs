//! SQLite storage for one exclusively owned local catalog. The caller must supply
//! three distinct, durably named application files, pin their verified identities,
//! and exclude all other processes for the lifetime of those handles.
//! No filesystem path is accepted or opened here.
mod bridge;
mod handle;
mod wal;

use rusqlite::{
    ffi,
    hooks::{AuthAction, AuthContext, Authorization},
    limits::Limit,
    Connection, OpenFlags, Result,
};
use std::collections::HashMap;
use std::io::{self, Read, Seek, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, Weak};

/// The file provider retains the OS handle and ownership guarantees. Implementations
/// must return I/O errors (never panic). sync_all must make length and data durable.
pub trait LogicalFile: Read + Write + Seek + Send {
    fn set_len(&mut self, len: u64) -> io::Result<()>;
    fn sync_all(&mut self) -> io::Result<()>;
}

pub struct CatalogFiles {
    pub database: Box<dyn LogicalFile>,
    pub wal: Box<dyn LogicalFile>,
    pub journal: Box<dyn LogicalFile>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Database,
    Wal,
    Journal,
}

struct Core {
    name: String,
    files: [Mutex<Box<dyn LogicalFile>>; 3],
    locks: Mutex<HashMap<u64, sqlite_vfs::LockKind>>,
    index: Mutex<wal::Index>,
}

impl Drop for Core {
    fn drop(&mut self) {
        lock(&CATALOGS).remove(&self.name);
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

static CATALOGS: LazyLock<Mutex<HashMap<String, Weak<Core>>>> = LazyLock::new(Default::default);
static NEXT: AtomicU64 = AtomicU64::new(1);

fn next_id() -> Option<u64> {
    NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
        .ok()
}

// Rely on SQLite's generated suffixes only. Even a name in another directory is
// unrecognized; no canonicalization of host paths is necessary or performed.
fn lookup(name: &str) -> Option<(Arc<Core>, Kind, bool)> {
    let (main, kind) = if let Some(main) = name.strip_suffix("-wal") {
        (main, Kind::Wal)
    } else if let Some(main) = name.strip_suffix("-journal") {
        (main, Kind::Journal)
    } else {
        (name, Kind::Database)
    };
    let readonly = main.ends_with("-ro");
    let main = main.strip_suffix("-ro").unwrap_or(main);
    lock(&CATALOGS)
        .get(main)?
        .upgrade()
        .map(|core| (core, kind, readonly))
}

pub struct CatalogStorage(Arc<Core>);

impl CatalogStorage {
    pub fn new(files: CatalogFiles) -> Result<Self> {
        bridge::register()?;
        let id = next_id().ok_or_else(|| {
            rusqlite::Error::SqliteFailure(ffi::Error::new(ffi::SQLITE_FULL), None)
        })?;
        let core = Arc::new(Core {
            name: format!("photofinder-{id}"),
            files: [
                Mutex::new(files.database),
                Mutex::new(files.wal),
                Mutex::new(files.journal),
            ],
            locks: Mutex::default(),
            index: Mutex::default(),
        });
        lock(&CATALOGS).insert(core.name.clone(), Arc::downgrade(&core));
        Ok(Self(core))
    }

    /// The caller can migrate a fresh database before passing the connection to CatalogWriter.
    pub fn open_writer(&self) -> Result<Connection> {
        self.open(OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE)
    }

    pub fn disk_bytes(&self) -> io::Result<u64> {
        use std::io::SeekFrom;
        let mut total = 0u64;
        for handle in &self.0.files {
            let mut file = lock(handle);
            let position = file.stream_position()?;
            let size = file.seek(SeekFrom::End(0));
            file.seek(SeekFrom::Start(position))?;
            total = total.saturating_add(size?);
        }
        Ok(total)
    }

    pub fn open_reader(&self) -> Result<Connection> {
        self.open(OpenFlags::SQLITE_OPEN_READ_ONLY)
    }

    fn open(&self, flags: OpenFlags) -> Result<Connection> {
        let name = if flags.contains(OpenFlags::SQLITE_OPEN_READ_ONLY) {
            format!("{}-ro", self.0.name)
        } else {
            self.0.name.clone()
        };
        let connection = Connection::open_with_flags_and_vfs(name, flags, bridge::VFS_NAME)?;
        // Catalog statements may install their own authorizer. Retain the
        // attachment restrictions independently at SQLite's connection level.
        connection.set_db_config(
            rusqlite::config::DbConfig::SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE,
            false,
        )?;
        connection.set_db_config(
            rusqlite::config::DbConfig::SQLITE_DBCONFIG_ENABLE_ATTACH_WRITE,
            false,
        )?;
        connection.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0)?;
        connection.execute_batch("PRAGMA temp_store=MEMORY; PRAGMA trusted_schema=OFF;")?;
        connection.authorizer(Some(|ctx: AuthContext<'_>| match ctx.action {
            AuthAction::Attach { .. } | AuthAction::Detach { .. } => Authorization::Deny,
            AuthAction::Pragma { pragma_name, .. }
                if pragma_name.eq_ignore_ascii_case("temp_store_directory")
                    || pragma_name.eq_ignore_ascii_case("data_store_directory") =>
            {
                Authorization::Deny
            }
            _ => Authorization::Allow,
        }));
        Ok(connection)
    }
}
