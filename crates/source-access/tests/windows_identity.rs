#![cfg(windows)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use source_access::{create_output, open_original, RootRegistry, SourceRef};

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
