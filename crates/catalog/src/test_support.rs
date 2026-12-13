use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use source_access::RootRegistry;

static NEXT_DIRECTORY: AtomicU32 = AtomicU32::new(0);

pub(crate) fn test_directory() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = manifest.join("target");
    let registry = RootRegistry::new(&[], &[]).unwrap();
    let _manifest_root = registry.writable_root(manifest).unwrap();
    match fs::create_dir(&target) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => panic!("cannot prepare test workspace: {error}"),
    }
    let _target_root = registry.writable_root(&target).unwrap();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let serial = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory = target.join(format!(
        "catalog-test-{}-{nonce}-{serial}",
        std::process::id()
    ));
    fs::create_dir(&directory).unwrap();
    directory
}
