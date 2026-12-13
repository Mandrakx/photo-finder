#![cfg(windows)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use source_access::{open_original, SourceRef};

static NEXT_FIXTURE: AtomicU32 = AtomicU32::new(0);

fn fixture() -> PathBuf {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let target = crate_root.join("target");
    match fs::create_dir(&target) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => panic!("cannot prepare test workspace: {error}"),
    }
    assert_eq!(target.canonicalize().unwrap(), target);
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let serial = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
    let directory = target.join(format!(
        "read-guard-{}-{nonce}-{serial}",
        std::process::id()
    ));
    fs::create_dir(&directory).unwrap();
    // Return a normal drive path, the application entry point used by both implementations.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(directory.file_name().unwrap())
}

#[test]
fn refuses_reading_an_original_with_multiple_hard_links() {
    let folder = fixture();
    let original = folder.join("original.ppm");
    fs::write(&original, b"P3\n1 1\n255\n8 12 16\n").unwrap();
    fs::hard_link(&original, folder.join("alias.ppm")).unwrap();

    let source = SourceRef::from_path(original).unwrap();
    assert!(open_original(&source).is_err());
}

#[test]
fn refuses_reading_through_a_parent_junction() {
    let folder = fixture();
    fs::create_dir(folder.join("source")).unwrap();
    fs::write(
        folder.join("source/original.ppm"),
        b"P3\n1 1\n255\n8 12 16\n",
    )
    .unwrap();
    let output = Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/j", "junction", "source"])
        .current_dir(&folder)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let source = SourceRef::from_path(folder.join("junction/original.ppm")).unwrap();
    assert!(open_original(&source).is_err());
}
