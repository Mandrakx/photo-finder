#![cfg(windows)]

use std::fs;
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use source_access::{create_output, open_original, InventoryEntry, RootRegistry, SourceRef};
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_LIST_DIRECTORY};

static NEXT_FIXTURE: AtomicU32 = AtomicU32::new(0);

struct Fixture {
    base: PathBuf,
    source: PathBuf,
    output: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let target = manifest.join("target");
        // The build normally creates target; a custom CARGO_TARGET_DIR may leave it absent.
        let manifest_pin = RootRegistry::new(&[], &[]).unwrap();
        let _manifest_root = manifest_pin.writable_root(manifest).unwrap();
        match fs::create_dir(&target) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => panic!("cannot prepare test workspace: {error}"),
        }
        let _target_root = manifest_pin.writable_root(&target).unwrap();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let serial = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        let base = target.join(format!("sec-005-{}-{nonce}-{serial}", std::process::id()));
        fs::create_dir(&base).unwrap();
        let source = base.join("source");
        let output = base.join("output");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        Self {
            base,
            source,
            output,
        }
    }
}

#[test]
fn creates_exclusively_under_a_pinned_root() {
    let fixture = Fixture::new();
    let registry = RootRegistry::new(&[&fixture.output], &[&fixture.source]).unwrap();
    let root = registry.writable_root(&fixture.output).unwrap();

    let moved = fixture.base.join("moved-output");
    assert!(fs::rename(&fixture.output, &moved).is_err());
    assert!(!moved.try_exists().unwrap());
    let moved_parent = fixture.base.with_extension("moved");
    assert!(fs::rename(&fixture.base, &moved_parent).is_err());
    assert!(!moved_parent.try_exists().unwrap());

    let mut output = create_output(&root, "résultat.json").unwrap();
    let injected_alias = fixture.source.join("alias-vers-sortie.json");
    assert!(fs::hard_link(fixture.output.join("résultat.json"), &injected_alias).is_err());
    assert!(!injected_alias.try_exists().unwrap());
    output.write_all(b"synthetic result").unwrap();
    drop(output);
    assert!(create_output(&root, "résultat.json").is_err());
    assert_eq!(
        fs::read(fixture.output.join("résultat.json")).unwrap(),
        b"synthetic result"
    );
    assert!(create_output(&root, "../escape.json").is_err());
    assert!(!fixture.base.join("escape.json").try_exists().unwrap());
}

#[test]
fn rejects_registered_source_replacement_and_same_identity() {
    let fixture = Fixture::new();
    let mut registry = RootRegistry::new(&[&fixture.output], &[&fixture.source]).unwrap();
    assert!(registry.add_source(&fixture.output).is_err());
    assert!(registry.add_source(&fixture.base).is_err());
    assert!(registry.writable_root(&fixture.base).is_err());
    assert!(registry.writable_root(&fixture.source).is_err());
    assert!(registry
        .writable_root(&fixture.base.join("SOURCE"))
        .is_err());

    let moved = fixture.base.join("renamed-source");
    fs::rename(&fixture.source, &moved).unwrap();
    fs::create_dir(&fixture.source).unwrap();
    assert!(registry.inventory(&fixture.source).is_err());
    assert!(registry.writable_root(&fixture.output).is_err());
    assert!(registry.writable_root(&moved).is_err());
}

#[test]
fn rejects_a_hard_link_in_an_output_directory_without_changing_the_original() {
    let fixture = Fixture::new();
    let original = fixture.source.join("original.ppm");
    fs::write(&original, b"P3\n1 1\n255\n8 12 16\n").unwrap();
    let alias = fixture.output.join("alias.ppm");
    fs::hard_link(&original, &alias).unwrap();
    let registry = RootRegistry::new(&[&fixture.output], &[&fixture.source]).unwrap();
    let root = registry.writable_root(&fixture.output).unwrap();
    let before = original.metadata().unwrap();

    assert!(create_output(&root, "alias.ppm").is_err());
    let source = SourceRef::from_path(original.clone()).unwrap();
    assert!(open_original(&source).is_err());
    let after = original.metadata().unwrap();
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
    assert_eq!(fs::read(&original).unwrap(), b"P3\n1 1\n255\n8 12 16\n");
    assert_eq!(fs::read(alias).unwrap(), fs::read(&original).unwrap());
}

#[test]
fn rejects_junctions_as_destinations_and_as_source_ancestors() {
    let fixture = Fixture::new();
    let original = fixture.source.join("original.ppm");
    fs::write(&original, b"P3\n1 1\n255\n8 12 16\n").unwrap();
    let result = Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/j", "junction", "source"])
        .current_dir(&fixture.base)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );

    let junction = fixture.base.join("junction");
    let registry = RootRegistry::new(&[&fixture.output], &[&fixture.source]).unwrap();
    assert!(registry.writable_root(&junction).is_err());
    let through_junction = SourceRef::from_path(junction.join("original.ppm")).unwrap();
    assert!(open_original(&through_junction).is_err());
}

#[test]
fn rejects_unc_and_device_paths_before_requesting_a_handle() {
    let registry = RootRegistry::new(&[], &[]).unwrap();
    for path in [
        r"\\nas-fictif\photos",
        r"\\?\UNC\nas-fictif\photos",
        r"\\.\PhysicalDrive0",
    ] {
        assert!(registry.writable_root(Path::new(path)).is_err(), "{path}");
        assert!(
            RootRegistry::new(&[], &[Path::new(path)]).is_err(),
            "{path}"
        );
    }
}

#[test]
fn inventory_ignores_a_junction_cycle_and_continues_after_an_unreadable_directory() {
    let fixture = Fixture::new();
    let branch = fixture.source.join("branch");
    let blocked = fixture.source.join("blocked");
    fs::create_dir(&branch).unwrap();
    fs::create_dir(&blocked).unwrap();
    let original = branch.join("été.ppm");
    let bytes = b"P3\n1 1\n255\n8 12 16\n";
    fs::write(&original, bytes).unwrap();
    fs::write(blocked.join("unreadable.ppm"), bytes).unwrap();
    fs::write(fixture.source.join("neighbor.ppm"), bytes).unwrap();
    let result = Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/j", "cycle", ".."])
        .current_dir(&branch)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let before = original.metadata().unwrap();

    // Holding this synthetic directory with no sharing denies any other listing handle.
    let _locked = fs::OpenOptions::new()
        .access_mode(FILE_LIST_DIRECTORY)
        .share_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(&blocked)
        .unwrap();
    let registry = RootRegistry::new(&[&fixture.output], &[&fixture.source]).unwrap();
    assert!(registry.inventory(&fixture.output).is_err());
    let mut files = Vec::new();
    let mut incomplete = Vec::new();
    for item in registry.inventory(&fixture.source).unwrap().take(5) {
        match item {
            InventoryEntry::File {
                relative_path,
                byte_size,
                ..
            } => {
                assert_eq!(byte_size, bytes.len() as u64);
                files.push(relative_path);
            }
            InventoryEntry::Incomplete {
                relative_path,
                reason,
            } => {
                incomplete.push((relative_path, reason));
            }
        }
    }
    files.sort();
    assert_eq!(
        files,
        [
            Path::new("branch").join("été.ppm"),
            PathBuf::from("neighbor.ppm")
        ]
    );
    incomplete.sort_by(|left, right| left.0.cmp(&right.0));
    assert_eq!(incomplete.len(), 2);
    assert_eq!(incomplete[0].0, Path::new("blocked"));
    assert_eq!(
        incomplete[1],
        (
            Path::new("branch").join("cycle"),
            std::io::ErrorKind::Unsupported
        )
    );
    let after = original.metadata().unwrap();
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
    assert_eq!(fs::read(original).unwrap(), bytes);
    assert_eq!(fs::read_dir(fixture.source).unwrap().count(), 3);
}

#[test]
fn inventory_lists_each_file_once_across_native_pages() {
    let fixture = Fixture::new();
    for index in 0..800 {
        fs::write(
            fixture
                .source
                .join(format!("synthetic-entry-{index:04}.ppm")),
            [],
        )
        .unwrap();
    }
    let registry = RootRegistry::new(&[&fixture.output], &[&fixture.source]).unwrap();
    let mut files = std::collections::BTreeSet::new();
    let mut inventory = registry.inventory(&fixture.source).unwrap();
    for entry in inventory.by_ref().take(801) {
        let InventoryEntry::File { relative_path, .. } = entry else {
            panic!("unexpected inventory entry: {entry:?}");
        };
        assert!(files.insert(relative_path));
    }
    assert_eq!(files.len(), 800);
    assert!(inventory.next().is_none());
}

#[test]
fn inventory_reads_current_file_through_the_pinned_parent() {
    let fixture = Fixture::new();
    let path = fixture.source.join("synthetic.bin");
    fs::write(&path, b"inventoried test data").unwrap();
    let registry = RootRegistry::new(&[&fixture.output], &[&fixture.source]).unwrap();
    let mut inventory = registry.inventory(&fixture.source).unwrap();
    assert!(inventory.open_current_file().is_err());
    assert!(matches!(
        inventory.next(),
        Some(InventoryEntry::File { .. })
    ));
    assert!(fs::rename(&path, fixture.source.join("moved-synthetic.bin")).is_err());
    let (mut original, metadata) = inventory.open_current_file().unwrap();
    let mut bytes = Vec::new();
    original.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, b"inventoried test data");
    assert_eq!(metadata.len(), bytes.len() as u64);
    assert!(inventory.next().is_none());
    assert!(inventory.open_current_file().is_err());
}
