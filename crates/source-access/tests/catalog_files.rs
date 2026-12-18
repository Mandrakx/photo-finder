use source_access::{CatalogFiles, RootRegistry};
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture {
    profile: PathBuf,
    source: PathBuf,
    registry: RootRegistry,
}

impl Fixture {
    fn new() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
        // Le workspace compile à la racine : ce dossier de travail peut manquer.
        std::fs::create_dir_all(&parent).unwrap();
        let setup = RootRegistry::new(&[], &[]).unwrap();
        let _parent = setup.writable_root(&parent).unwrap();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = parent.join(format!("catalog-files-{}-{nonce}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let source = dir.join("source");
        let profile = dir.join("profile");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&profile).unwrap();
        let registry = RootRegistry::new(&[&profile], &[&source]).unwrap();
        Self {
            profile,
            source,
            registry,
        }
    }

    fn open(&self) -> std::io::Result<CatalogFiles> {
        let mut initial = b"SQLite format 3\0".to_vec();
        initial.resize(100, 0);
        let registry = || RootRegistry::new(&[&self.profile], &[&self.source]).unwrap();
        CatalogFiles::bootstrap(registry(), &self.profile, &initial, |mut readonly| {
            assert!(readonly.wal.write_all(b"refused").is_err());
            assert!(readonly.database.set_len(0).is_err());
            Ok(registry())
        })
        .map(|(files, _)| files)
    }

    fn member(&self, ext: &str) -> PathBuf {
        fs::read_dir(&self.profile)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|s| s == ext))
            .unwrap()
    }
}

#[test]
fn owner_reopens_by_identity_and_keeps_source_pinned() {
    let f = Fixture::new();
    let mut files = f.open().unwrap();
    files.wal.write_all(b"synthetic transaction").unwrap();
    files.wal.sync_all().unwrap();
    assert!(f.open().is_err());
    assert!(fs::rename(&f.source, f.source.with_extension("moved")).is_err());
    assert!(fs::hard_link(f.member("wal"), f.source.join("alias")).is_err());
    drop(files);
    let mut next = f.open().unwrap();
    let mut bytes = vec![];
    next.wal.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, b"synthetic transaction");
    next.wal.set_len(0).unwrap();
    assert_eq!(next.wal.seek(std::io::SeekFrom::End(0)).unwrap(), 0);
    assert_eq!(fs::read_dir(&f.source).unwrap().count(), 0);
}

#[test]
fn rejects_alias_or_substituted_member_before_modification() {
    let f = Fixture::new();
    let original = f.source.join("synthetic.bin");
    fs::write(&original, b"source fixture").unwrap();
    let before = original.metadata().unwrap();
    drop(f.open().unwrap());
    let member = f.member("wal");
    let prior = member.with_extension("held");
    fs::rename(&member, &prior).unwrap();
    fs::hard_link(&original, &member).unwrap();
    assert!(f.open().is_err());
    assert_eq!(fs::read(&original).unwrap(), b"source fixture");
    assert_eq!(
        original.metadata().unwrap().modified().unwrap(),
        before.modified().unwrap()
    );
    assert_eq!(
        original.metadata().unwrap().permissions(),
        before.permissions()
    );
    // A replacement with just one name also fails the recorded file-ID check.
    fs::rename(&member, f.profile.join("alias-held")).unwrap();
    fs::write(&member, b"unrelated").unwrap();
    assert!(f.open().is_err());
    assert_eq!(fs::read(member).unwrap(), b"unrelated");
}

#[test]
fn profile_creation_and_restored_registry_reject_source_overlap() {
    let f = Fixture::new();
    let child = f.profile.join("application");
    f.registry.ensure_application_directory(&child).unwrap();
    assert!(child.is_dir());
    assert!(f
        .registry
        .ensure_application_directory(&f.source.join("application"))
        .is_err());
    drop(f.open().unwrap());
    let before = fs::read(f.member("sqlite3")).unwrap();
    let registry = RootRegistry::new(&[&f.profile], &[]).unwrap();
    let result = CatalogFiles::bootstrap(registry, &f.profile, &[], |_| {
        RootRegistry::new(&[], &[&f.profile]).map_err(std::io::Error::other)
    });
    assert!(result.is_err());
    assert_eq!(fs::read(f.member("sqlite3")).unwrap(), before);
    assert_eq!(fs::read_dir(&f.source).unwrap().count(), 0);
}

#[test]
fn refuses_unreserved_or_legacy_locations() {
    let f = Fixture::new();
    fs::write(f.profile.join("catalog.sqlite3"), b"legacy").unwrap();
    assert!(f.open().is_err());
    assert!(CatalogFiles::bootstrap(f.registry, &f.source, &[], |_| unreachable!()).is_err());
    assert_eq!(fs::read_dir(f.profile).unwrap().count(), 1);
}
