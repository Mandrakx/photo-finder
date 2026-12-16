use catalog_storage::{CatalogFiles, CatalogStorage, LogicalFile};
use rusqlite::Connection;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{SystemTime, UNIX_EPOCH};

const NAMES: [&str; 3] = ["database.bin", "wal.bin", "journal.bin"];

struct TestFile {
    file: File,
    readonly: bool,
    live: Arc<AtomicUsize>,
    attempted_writes: Arc<AtomicUsize>,
}

impl TestFile {
    fn check(&self) -> io::Result<()> {
        if self.readonly {
            self.attempted_writes.fetch_add(1, Ordering::SeqCst);
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            Ok(())
        }
    }
}

impl Drop for TestFile {
    fn drop(&mut self) {
        self.live.fetch_sub(1, Ordering::SeqCst);
    }
}
impl Read for TestFile {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.file.read(b)
    }
}
impl Write for TestFile {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.check()?;
        self.file.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.check()?;
        self.file.flush()
    }
}
impl Seek for TestFile {
    fn seek(&mut self, s: SeekFrom) -> io::Result<u64> {
        self.file.seek(s)
    }
}
impl LogicalFile for TestFile {
    fn set_len(&mut self, n: u64) -> io::Result<()> {
        self.check()?;
        self.file.set_len(n)
    }
    fn sync_all(&mut self) -> io::Result<()> {
        self.check()?;
        self.file.sync_all()
    }
}

struct Fixture {
    dir: PathBuf,
    live: Arc<AtomicUsize>,
    attempted_writes: Arc<AtomicUsize>,
}

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::SeqCst);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "photo-finder-wal-test-{}-{stamp}-{id}",
            std::process::id()
        ));
        std::fs::create_dir(&dir).unwrap();
        for name in NAMES {
            File::create_new(dir.join(name)).unwrap();
        }
        Self {
            dir,
            live: Arc::default(),
            attempted_writes: Arc::default(),
        }
    }
    fn storage(&self, readonly: bool) -> CatalogStorage {
        assert_eq!(self.live.load(Ordering::SeqCst), 0);
        let [database, wal, journal] = NAMES.map(|name| {
            let file = OpenOptions::new()
                .read(true)
                .write(!readonly)
                .open(self.dir.join(name))
                .unwrap();
            self.live.fetch_add(1, Ordering::SeqCst);
            Box::new(TestFile {
                file,
                readonly,
                live: self.live.clone(),
                attempted_writes: self.attempted_writes.clone(),
            }) as Box<dyn LogicalFile>
        });
        CatalogStorage::new(CatalogFiles {
            database,
            wal,
            journal,
        })
        .unwrap()
    }
    fn image(&self) -> [Vec<u8>; 3] {
        NAMES.map(|name| std::fs::read(self.dir.join(name)).unwrap())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for name in NAMES {
            let _ = std::fs::remove_file(self.dir.join(name));
        }
        let _ = std::fs::remove_dir(&self.dir);
    }
}

fn init(writer: &Connection) {
    writer
        .execute_batch("CREATE TABLE items(value INTEGER NOT NULL);")
        .unwrap();
    let mode: String = writer
        .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    writer
        .execute_batch(
            "PRAGMA synchronous=FULL; PRAGMA wal_autocheckpoint=0; INSERT INTO items VALUES(1);",
        )
        .unwrap();
}

fn sum(c: &Connection) -> i64 {
    c.query_row("SELECT sum(value) FROM items", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn durable_wal_reader_snapshot_and_writer_rollback() {
    let files = Fixture::new();
    let storage = files.storage(false);
    let writer = storage.open_writer().unwrap();
    init(&writer);
    let reader = storage.open_reader().unwrap();
    let turn = Barrier::new(2);
    std::thread::scope(|s| {
        let barrier = &turn;
        let t = s.spawn(move || {
            reader.execute_batch("BEGIN").unwrap();
            assert_eq!(sum(&reader), 1);
            barrier.wait();
            barrier.wait();
            assert_eq!(sum(&reader), 1);
            reader.execute_batch("COMMIT").unwrap();
            assert_eq!(sum(&reader), 3);
            assert!(reader.execute_batch("INSERT INTO items VALUES(9)").is_err());
        });
        turn.wait();
        writer.execute_batch("BEGIN IMMEDIATE; INSERT INTO items VALUES(9); ROLLBACK; INSERT INTO items VALUES(2)").unwrap();
        turn.wait();
        t.join().unwrap();
    });
    drop(storage);
    assert_eq!(files.live.load(Ordering::SeqCst), 3);
    drop(writer);
    assert_eq!(files.live.load(Ordering::SeqCst), 0);
    let reopened = files.storage(true);
    let reader = reopened.open_reader().unwrap();
    assert_eq!(sum(&reader), 3);
    drop(reader);
    drop(reopened);
    assert_eq!(files.attempted_writes.load(Ordering::SeqCst), 0);
}

#[test]
#[ignore = "spawned by the recovery test in a dedicated process"]
fn abrupt_exit_fixture() {
    // All file names are created exclusively in a fresh synthetic directory.
    if std::env::var("PHOTO_FINDER_TEST_EXIT_WITH_WAL").as_deref() != Ok("1") {
        return;
    }
    let source = Fixture::new();
    let storage = source.storage(false);
    let writer = storage.open_writer().unwrap();
    init(&writer);
    // More than 4,096 frames at 4 KiB require a second WAL-index region.
    writer
        .execute_batch(
            "CREATE TABLE payload(bytes BLOB); INSERT INTO payload VALUES(zeroblob(18874368));",
        )
        .unwrap();
    writer.execute_batch("INSERT INTO items VALUES(4); PRAGMA cache_size=2; BEGIN IMMEDIATE; CREATE TABLE pending(b BLOB);").unwrap();
    for _ in 0..50 {
        writer
            .execute("INSERT INTO pending VALUES(zeroblob(10000))", [])
            .unwrap();
    }
    println!(
        "\nWAL-FIXTURE {}",
        source.dir.file_name().unwrap().to_str().unwrap()
    );
    std::io::stdout().flush().unwrap();
    std::process::exit(75); // Skip rollback, xClose, checkpoint and all Rust destructors.
}

#[test]
fn cold_wal_index_recovers_a_committed_frame_and_ignores_uncommitted_frames() {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "abrupt_exit_fixture", "--nocapture"])
        .env("PHOTO_FINDER_TEST_EXIT_WITH_WAL", "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(75));
    let text = std::str::from_utf8(&output.stdout).unwrap();
    let name = text
        .lines()
        .find_map(|line| line.strip_prefix("WAL-FIXTURE "))
        .unwrap();
    let suffix = name.strip_prefix("photo-finder-wal-test-").unwrap();
    assert!(suffix.bytes().all(|b| b.is_ascii_digit() || b == b'-'));
    let crash = Fixture {
        dir: std::env::temp_dir().join(name),
        live: Arc::default(),
        attempted_writes: Arc::default(),
    };
    let bytes = crash.image();
    assert!(bytes[1].len() > 18 * 1024 * 1024);
    let cold = crash.storage(true);
    let reader = cold.open_reader().unwrap();
    assert_eq!(sum(&reader), 5);
    assert_eq!(
        reader
            .query_row("SELECT length(bytes) FROM payload", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        18 * 1024 * 1024
    );
    assert!(reader.prepare("SELECT b FROM pending").is_err());
    drop(reader);
    drop(cold);
    assert_eq!(crash.attempted_writes.load(Ordering::SeqCst), 0);
    assert_eq!(crash.image(), bytes);
    let resumed = crash.storage(false);
    let w = resumed.open_writer().unwrap();
    assert_eq!(sum(&w), 5);
    w.execute_batch("INSERT INTO items VALUES(8); PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    assert_eq!(sum(&w), 13);
    assert_eq!(
        w.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
}

#[test]
fn other_database_and_temp_names_are_rejected() {
    let files = Fixture::new();
    let storage = files.storage(false);
    let db = storage.open_writer().unwrap();
    init(&db);
    assert!(db.execute_batch("ATTACH 'unknown' AS other").is_err());
    assert!(db.execute_batch("ATTACH ':memory:' AS other").is_err());
    assert!(db.execute_batch("VACUUM INTO 'unknown'").is_err());
    assert!(Connection::open_with_flags_and_vfs(
        "unknown",
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
        "photo-finder-handles-v1"
    )
    .is_err());
    assert_eq!(std::fs::read_dir(&files.dir).unwrap().count(), 3);
    assert_eq!(sum(&db), 1);
}

#[test]
fn two_readers_keep_atomic_snapshots_across_repeated_wal_checkpoints() {
    let files = Fixture::new();
    let storage = files.storage(false);
    let writer = storage.open_writer().unwrap();
    init(&writer);
    writer.execute_batch("PRAGMA wal_autocheckpoint=3; CREATE TABLE tally(n INTEGER); INSERT INTO tally VALUES(1);").unwrap();
    let start = Barrier::new(3);
    std::thread::scope(|scope| {
        let read = || {
            let conn = storage.open_reader().unwrap();
            conn.busy_timeout(std::time::Duration::from_secs(3))
                .unwrap();
            start.wait();
            for _ in 0..96 {
                conn.execute_batch("BEGIN").unwrap();
                let expected = sum(&conn);
                std::thread::yield_now();
                let seen = conn
                    .query_row("SELECT n FROM tally", [], |row| row.get::<_, i64>(0))
                    .unwrap();
                assert_eq!(seen, expected);
                conn.execute_batch("COMMIT").unwrap();
            }
        };
        let a = scope.spawn(read);
        let b = scope.spawn(read);
        start.wait();
        for _ in 0..64 {
            writer
                .execute_batch(
                    "BEGIN IMMEDIATE; INSERT INTO items VALUES(1); UPDATE tally SET n=n+1; COMMIT",
                )
                .unwrap();
        }
        a.join().unwrap();
        b.join().unwrap();
    });
    assert_eq!(sum(&writer), 65);
}
