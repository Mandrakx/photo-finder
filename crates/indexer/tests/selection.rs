use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use photo_finder_indexer::{
    fingerprint_original, select_photos, PhotoFormat as Format, SelectionEntry, SelectionIssue,
};
use source_access::{create_output, RootRegistry, SourceRef};

const JPEG: &[u8] = b"\xff\xd8\xff\xe0";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const TIFF: &[u8] = b"II*\0\x08\0\0\0";
const WEBP: &[u8] = b"RIFF\x14\0\0\0WEBPVP8L";
const HEIC: &[u8] = b"\0\0\0\x18ftypmif1\0\0\0\0mif1heic";
const CR2: &[u8] = b"II*\0\x10\0\0\0CR\x02\0";
const CR3: &[u8] = b"\0\0\0\x10ftypcrx \0\0\0\0";
const RAF: &[u8] = b"FUJIFILMCCD-RAW ";

#[test]
fn fingerprints_full_copies_and_separates_same_size_files() {
    let mut image = JPEG.to_vec();
    image.resize(200_000, 42);
    let mut different = image.clone();
    *different.last_mut().unwrap() = 43;
    let files = [
        ("synthetique.jpg", image.as_slice()),
        ("copie.jpg", image.as_slice()),
        ("autre.jpg", different.as_slice()),
    ];
    let source = fixture(&files);
    let fingerprints = files.map(|(name, bytes)| {
        let path = source.join(name);
        let before = path.metadata().unwrap();
        let reference = SourceRef::from_path(path.clone()).unwrap();
        let modified = before.modified().unwrap();
        let fingerprint = fingerprint_original(&reference, before.len(), modified).unwrap();
        assert!(fingerprint_original(&reference, before.len() + 1, modified).is_err());
        assert_eq!(fingerprint.blake3, *blake3::hash(bytes).as_bytes());
        let after = path.metadata().unwrap();
        assert_eq!(after.modified().unwrap(), modified);
        assert_eq!(after.permissions(), before.permissions());
        assert_eq!(fs::read(path).unwrap(), bytes);
        fingerprint
    });
    assert_eq!(fingerprints[0], fingerprints[1]);
    assert_eq!(fingerprints[0].byte_size, fingerprints[2].byte_size);
    assert_ne!(fingerprints[0], fingerprints[2]);
    assert_eq!(fs::read_dir(source).unwrap().count(), files.len());
}

fn fixture(files: &[(&str, &[u8])]) -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = manifest.join("target");
    let setup = RootRegistry::new(&[], &[]).unwrap();
    let _manifest_root = setup.writable_root(manifest).unwrap();
    match fs::create_dir(&target) {
        Ok(()) => (),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(error) => panic!("cannot create test target: {error}"),
    }
    let _target_root = setup.writable_root(&target).unwrap();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let source = target.join(format!("idx-004-{}-{nonce}", std::process::id()));
    fs::create_dir(&source).unwrap();
    let root = setup.writable_root(&source).unwrap();
    for (name, bytes) in files {
        let mut file = create_output(&root, name).unwrap();
        file.write_all(bytes).unwrap();
        file.sync_all().unwrap();
    }
    source
}

#[test]
fn selects_compatible_headers_using_the_registered_read_only_inventory() {
    let compatible = [
        ("synthetique.JPG", JPEG, Format::Jpeg),
        ("synthetique.JpEg", JPEG, Format::Jpeg),
        ("été.PNG", PNG, Format::Png),
        ("synthetique.WeBp", WEBP, Format::Webp),
        ("synthetique.TIF", TIFF, Format::Tiff),
        ("synthetique.tiff", TIFF, Format::Tiff),
        ("synthetique.HEIC", HEIC, Format::Heic),
        ("synthetique.HeIf", HEIC, Format::Heic),
        ("synthetique.CR2", CR2, Format::Cr2),
        ("synthetique.CR3", CR3, Format::Cr3),
        ("synthetique.NEF", TIFF, Format::Nef),
        ("synthetique.ARW", TIFF, Format::Arw),
        ("synthetique.RAF", RAF, Format::Raf),
        ("synthetique.DNG", TIFF, Format::Dng),
    ];
    let mut files: Vec<_> = compatible
        .iter()
        .map(|(name, bytes, _)| (*name, *bytes))
        .collect();
    files.extend([
        ("rejeter.JPG", PNG),
        ("rejeter.tiff", b"un texte".as_slice()),
        ("vide.PNG", b"".as_slice()),
        (
            "autre-format.HEIC",
            b"\0\0\0\x10ftypavif\0\0\0\0".as_slice(),
        ),
        ("tronque.HEIC", b"\0\0\0\x18ftypheic\0\0\0\0".as_slice()),
        ("envoi.JPG.part", JPEG),
        ("envoi.part.JPG", JPEG),
        ("~$envoi.JPG", JPEG),
        ("exclu.JPG", JPEG),
        ("annexe.xmp", JPEG),
    ]);
    let source = fixture(&files);
    let metadata: BTreeMap<_, _> = files
        .iter()
        .map(|(name, _)| {
            let metadata = source.join(name).metadata().unwrap();
            (
                *name,
                (metadata.modified().unwrap(), metadata.permissions()),
            )
        })
        .collect();
    let registry = RootRegistry::new(&[], &[&source]).unwrap();
    let mut entries = BTreeMap::new();
    let mut issues = BTreeMap::new();
    for entry in select_photos(&registry, &source, |path| path == Path::new("exclu.JPG")).unwrap() {
        match entry {
            SelectionEntry::Photo {
                relative_path,
                format,
                byte_size,
                modified,
            } => {
                assert!(entries
                    .insert(relative_path, (format, byte_size, modified))
                    .is_none());
            }
            SelectionEntry::Issue {
                relative_path,
                issue,
            } => {
                assert!(issues.insert(relative_path, issue).is_none());
            }
        }
    }
    assert_eq!(entries.len(), compatible.len());
    for (name, bytes, format) in compatible {
        assert_eq!(
            entries[Path::new(name)],
            (format, bytes.len() as u64, metadata[name].0)
        );
    }
    assert_eq!(issues.len(), 5);
    for (name, format) in [
        ("rejeter.JPG", Format::Jpeg),
        ("rejeter.tiff", Format::Tiff),
        ("vide.PNG", Format::Png),
        ("autre-format.HEIC", Format::Heic),
        ("tronque.HEIC", Format::Heic),
    ] {
        assert_eq!(
            issues[Path::new(name)],
            SelectionIssue::IncompatibleContent(format)
        );
    }
    assert_eq!(fs::read_dir(&source).unwrap().count(), files.len());
    for (name, bytes) in files {
        let path = source.join(name);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        let after = path.metadata().unwrap();
        assert_eq!(
            (after.modified().unwrap(), after.permissions()),
            metadata[name]
        );
    }
}
