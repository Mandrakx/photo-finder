use std::fs;
use std::io::{self, Write};
use std::num::NonZeroU16;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use photo_finder_catalog::{
    migrate_snapshot, CatalogChange, CatalogReader, CatalogWriter, Correction,
};
use photo_finder_indexer::{
    metadata::{normalize_exiftool, ExtractedMetadata},
    reconcile_source, ScanReport,
};
use rusqlite::{Connection, OpenFlags};
use source_access::{create_output, RootRegistry, SourceRef};

struct Fixture {
    source: PathBuf,
    registry: RootRegistry,
    reader: CatalogReader,
    writer: CatalogWriter,
}

fn fixture(names: &[(&str, u8)]) -> Fixture {
    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);
    let base = std::env::temp_dir().join(format!(
        "photo-finder-idx011-{}-{}-{}",
        std::process::id(),
        NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let setup = RootRegistry::new(&[], &[]).unwrap();
    let _temp = setup.writable_root(base.parent().unwrap()).unwrap();
    fs::create_dir(&base).unwrap();
    let _base = setup.writable_root(&base).unwrap();
    let source = base.join("copies");
    let app = base.join("catalogue");
    fs::create_dir(&source).unwrap();
    fs::create_dir(&app).unwrap();
    let synthetic = setup.writable_root(&source).unwrap();
    for (name, byte) in names {
        let mut f = create_output(&synthetic, name).unwrap();
        if *byte == 254 {
            f.write_all(b"illisible").unwrap();
        } else {
            f.write_all(&[255, 216, 255, 224, *byte]).unwrap();
        }
        f.sync_all().unwrap();
    }
    drop(synthetic);
    let mut registry = RootRegistry::new(&[&app], &[]).unwrap();
    let path = app.join("fixture.sqlite");
    {
        let root = registry.writable_root(&app).unwrap();
        let mut f = create_output(&root, "fixture.sqlite").unwrap();
        f.write_all(&migrate_snapshot(None, None).unwrap()).unwrap();
        f.sync_all().unwrap();
    }
    let mut writer = CatalogWriter::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap(),
    )
    .unwrap();
    let reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    writer
        .register_local_source(&mut registry, "local", &source)
        .unwrap();
    Fixture {
        source,
        registry,
        reader,
        writer,
    }
}

fn extract(_: &SourceRef, _: u64, _: SystemTime) -> io::Result<ExtractedMetadata> {
    Ok(normalize_exiftool(r#"[{"IFD0:Model":"Boîtier","IPTC:Keywords":["Été"],"GPS:GPSLatitude":0,"GPS:GPSLongitude":0}]"#.as_bytes(),None).unwrap())
}

impl Fixture {
    fn scan(
        &mut self,
        extract: impl FnMut(&SourceRef, u64, SystemTime) -> io::Result<ExtractedMetadata>,
    ) -> ScanReport {
        reconcile_source(
            &self.registry,
            "local",
            &self.source,
            &mut self.reader,
            &mut self.writer,
            extract,
            |_| true,
        )
        .unwrap()
    }
    fn files(&mut self) -> Vec<photo_finder_catalog::indexing::IndexedFile> {
        self.reader
            .indexed_files("local", self.source.to_str().unwrap())
            .unwrap()
    }
}

#[test]
fn creates_reuses_reconciles_and_preserves_annotations_and_distinct_copies() {
    let mut f = fixture(&[("a.jpg", 1), ("b.jpg", 2), ("copy.jpg", 2)]);
    let before = fs::read(f.source.join("a.jpg")).unwrap();
    assert_eq!(f.scan(extract).created, 3);
    let mut files = f.files();
    files.sort_by(|a, b| a.file.relative_path.cmp(&b.file.relative_path));
    assert_ne!(files[1].file.photo_id, files[2].file.photo_id);
    assert_eq!(files[1].file.content_id, files[2].file.content_id);
    assert_eq!(f.scan(|_, _, _| panic!("recalcul")).unchanged, 3);
    assert_eq!(
        f.reader
            .search_text("ete", NonZeroU16::new(10).unwrap())
            .unwrap()
            .len(),
        3
    );
    let a = &files[0].file;
    let correction = Correction {
        correction_id: "titre".into(),
        photo_id: a.photo_id.clone(),
        field: "title".into(),
        value_json: "\"Perso\"".into(),
    };
    // Simulate a previous catalog path. The source fixture stays read-only.
    f.writer
        .apply_changes(&[
            CatalogChange::AddCorrection(&correction),
            CatalogChange::MoveFile {
                from: a,
                source_id: "local",
                relative_path: "ancien.jpg",
                location_key: "ANCIEN.JPG",
            },
        ])
        .unwrap();
    assert_eq!(f.scan(extract).moved, 1);
    let details = f.reader.photo_details(&a.photo_id).unwrap().unwrap();
    assert_eq!(details.files[0], *a);
    assert_eq!(details.corrections[0], correction);
    assert_eq!(details.metadata[0].latitude, None);
    // Seed a different older content revision at this path, keeping annotations.
    f.writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: &a.file_id,
            expected_revision: a.revision,
            new_revision: 2,
            content_id: &files[1].file.content_id,
        }])
        .unwrap();
    assert_eq!(f.scan(extract).modified, 1);
    let details = f.reader.photo_details(&a.photo_id).unwrap().unwrap();
    assert_eq!(details.files[0].revision, 3);
    assert_eq!(details.files[0].content_id, a.content_id);
    assert_eq!(details.corrections[0], correction);
    assert_eq!(fs::read(f.source.join("a.jpg")).unwrap(), before);
    assert_eq!(fs::read_dir(f.source).unwrap().count(), 3);
}

#[test]
fn interruption_discards_partial_batch_and_resumes_from_committed_revisions() {
    let names: Vec<_> = (0..36).map(|i| format!("{i:02}.jpg")).collect();
    let images: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.as_str(), i as u8))
        .collect();
    let mut f = fixture(&images);
    let mut calls = 0;
    let r = f.scan(|s, n, t| {
        calls += 1;
        if calls == 35 {
            return Err(io::ErrorKind::Interrupted.into());
        }
        extract(s, n, t)
    });
    assert!(r.interrupted);
    assert_eq!(r.created, 32);
    assert_eq!(f.files().len(), 32);
    let r = f.scan(extract);
    assert_eq!((r.created, r.unchanged), (4, 32));
    assert_eq!(f.scan(|_, _, _| panic!("recalcul")).unchanged, 36);
}

#[test]
fn ambiguous_move_keeps_old_photo_and_creates_distinct_locations() {
    let mut f = fixture(&[("gauche.jpg", 9), ("droite.jpg", 9)]);
    let mut calls = 0;
    f.scan(|s, n, t| {
        calls += 1;
        if calls == 2 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        extract(s, n, t)
    });
    let old = f.files().remove(0).file;
    f.writer
        .apply_changes(&[CatalogChange::MoveFile {
            from: &old,
            source_id: "local",
            relative_path: "historique.jpg",
            location_key: "HISTORIQUE.JPG",
        }])
        .unwrap();
    let r = f.scan(extract);
    assert_eq!((r.created, r.moved, r.missing), (2, 0, Some(1)));
    assert_eq!(f.files().len(), 3);
    assert_eq!(
        f.reader
            .photo_details(&old.photo_id)
            .unwrap()
            .unwrap()
            .files[0]
            .relative_path,
        "historique.jpg"
    );
}

#[test]
fn unrelated_read_issue_allows_verified_move_without_reporting_total_absences() {
    let mut f = fixture(&[("actuel.jpg", 20), ("illisible.jpg", 254)]);
    let first = f.scan(extract);
    assert_eq!((first.created, first.issues, first.missing), (1, 1, None));
    let old = f.files().remove(0).file;
    f.writer
        .apply_changes(&[CatalogChange::MoveFile {
            from: &old,
            source_id: "local",
            relative_path: "historique.jpg",
            location_key: "HISTORIQUE.JPG",
        }])
        .unwrap();
    let next = f.scan(extract);
    assert_eq!(
        (next.created, next.moved, next.issues, next.missing),
        (0, 1, 1, None)
    );
    let current = &f.files()[0].file;
    assert_eq!(current.relative_path, "actuel.jpg");
    assert_eq!(current.photo_id, old.photo_id);
    assert!(reconcile_source(
        &f.registry,
        "autre",
        &f.source,
        &mut f.reader,
        &mut f.writer,
        |_, _, _| panic!(),
        |_| true
    )
    .is_err());
}
