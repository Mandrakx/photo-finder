//! OBJ-003-B : les zones produites par worker/objects/regions.py se publient et se relisent
//! avec score et provenance. Base SQLite synthétique, aucune photographie réelle.

use photo_finder_catalog::{
    migrate_snapshot, Analysis, CatalogChange, CatalogReader, CatalogWriter, FileLocation,
    RegionNote, SourceKind,
};
use rusqlite::{Connection, OpenFlags};

// Sortie littérale de regions(dets, 800, 400, "synthetic-objects", "v1", "c1") pour deux détections.
const ZONES: &str = r#"[{"x":0.25,"y":0.5,"width":0.125,"height":0.25,"score":0.875,"class_id":0,"label_fr":"personne","model_id":"synthetic-objects","model_version":"v1","content_id":"c1"},{"x":0.5,"y":0.0,"width":0.5,"height":0.5,"score":0.5,"class_id":2,"label_fr":"voiture","model_id":"synthetic-objects","model_version":"v1","content_id":"c1"}]"#;

fn open(name: &str) -> (CatalogWriter, CatalogReader) {
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("catalogue-synthetique.sqlite3");
    std::fs::write(&path, migrate_snapshot(None, None).unwrap()).unwrap();
    let mut writer = CatalogWriter::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap(),
    )
    .unwrap();
    let file = FileLocation {
        file_id: "f1".into(),
        photo_id: "p1".into(),
        source_id: "s1".into(),
        content_id: "c1".into(),
        relative_path: "a.jpg".into(),
        location_key: "a.jpg".into(),
        revision: 1,
    };
    writer
        .apply_changes(&[
            CatalogChange::AddSource {
                source_id: "s1",
                root_path: "D:/Source-fictive",
                kind: SourceKind::Local,
            },
            CatalogChange::AddPhoto { photo_id: "p1" },
            CatalogChange::AddContent {
                content_id: "c1",
                byte_size: 42,
                blake3: None,
            },
            CatalogChange::AddFile(&file),
        ])
        .unwrap();
    let reader = CatalogReader::configure(
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
    )
    .unwrap();
    (writer, reader)
}

fn objects(id: &str, payload: &str) -> Analysis {
    Analysis {
        analysis_id: id.into(),
        content_id: "c1".into(),
        kind: "objects".into(),
        model_id: "synthetic-objects".into(),
        model_version: "v1".into(),
        payload_json: payload.into(),
    }
}

#[test]
fn zones_are_published_and_read_back_with_score_and_provenance() {
    let (mut writer, mut reader) = open("obj-003-b-roundtrip");
    let file = reader.photo_details("p1").unwrap().unwrap().files.remove(0);
    let result = objects("a1", ZONES);
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &file,
            analysis: &result,
        }])
        .unwrap();
    let read = reader
        .analysis_for_content("c1", "objects", "synthetic-objects", "v1")
        .unwrap()
        .unwrap();
    assert_eq!(read, result);
    let zones: Vec<serde_json::Value> = serde_json::from_str(&read.payload_json).unwrap();
    assert_eq!(zones.len(), 2);
    assert_eq!(zones[0]["score"], 0.875);
    assert_eq!(zones[1]["label_fr"], "voiture");
    for zone in &zones {
        assert_eq!(zone["model_id"], read.model_id);
        assert_eq!(zone["model_version"], read.model_version);
        assert_eq!(zone["content_id"], read.content_id);
    }
    // Republication du même contenu : le premier résultat est conservé, rien n'est dupliqué.
    let retry = objects("a1-retry", ZONES);
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &file,
            analysis: &retry,
        }])
        .unwrap();
    let details = reader.photo_details("p1").unwrap().unwrap();
    assert_eq!(details.analyses, vec![result]);
}

#[test]
fn late_result_for_a_revised_file_is_refused() {
    let (mut writer, mut reader) = open("obj-003-b-late");
    let analysed = reader.photo_details("p1").unwrap().unwrap().files.remove(0);
    let result = objects("a1", ZONES);
    assert!(reader
        .gallery_primary_analysis("p1", "objects", "synthetic-objects", "v1")
        .unwrap()
        .is_none());
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &analysed,
            analysis: &result,
        }])
        .unwrap();
    assert_eq!(
        reader
            .gallery_primary_analysis("p1", "objects", "synthetic-objects", "v1")
            .unwrap()
            .as_ref(),
        Some(&result)
    );
    assert!(reader
        .gallery_primary_analysis("p1", "objects", "synthetic-objects", "v2")
        .unwrap()
        .is_none());
    writer
        .apply_changes(&[
            CatalogChange::AddContent {
                content_id: "c2",
                byte_size: 43,
                blake3: None,
            },
            CatalogChange::ReviseFile {
                file_id: "f1",
                expected_revision: 1,
                new_revision: 2,
                content_id: "c2",
            },
        ])
        .unwrap();
    assert!(writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &analysed,
            analysis: &objects("late", ZONES),
        }])
        .is_err());
    assert!(reader
        .gallery_primary_analysis("p1", "objects", "synthetic-objects", "v1")
        .unwrap()
        .is_none());
    assert_eq!(
        reader
            .analysis_for_content("c1", "objects", "synthetic-objects", "v1")
            .unwrap(),
        Some(result)
    );
    let current = reader.photo_details("p1").unwrap().unwrap().files.remove(0);
    let empty = Analysis {
        content_id: "c2".into(),
        ..objects("a2", "[]")
    };
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &current,
            analysis: &empty,
        }])
        .unwrap();
    assert_eq!(
        reader
            .gallery_primary_analysis("p1", "objects", "synthetic-objects", "v1")
            .unwrap(),
        Some(empty)
    );
}

#[test]
fn manual_region_note_survives_republication() {
    let (mut writer, mut reader) = open("obj-003-b-manual");
    let file = reader.photo_details("p1").unwrap().unwrap().files.remove(0);
    let revision = reader
        .photo_details("p1")
        .unwrap()
        .unwrap()
        .photo
        .annotation_revision;
    let note = || RegionNote {
        x: 0.25,
        y: 0.5,
        width: 0.125,
        height: 0.25,
        note: "Ma correction".into(),
    };
    let revision = writer
        .edit_photo_regions("p1", revision, "f1", 1, &[note()])
        .unwrap();
    for id in ["a1", "a2"] {
        writer
            .apply_changes(&[CatalogChange::PublishAnalysis {
                file: &file,
                analysis: &objects(id, ZONES),
            }])
            .unwrap();
    }
    assert_eq!(reader.photo_regions("p1", "f1").unwrap(), vec![note()]);
    let details = reader.photo_details("p1").unwrap().unwrap();
    assert_eq!(details.photo.annotation_revision, revision);
    assert_eq!(details.analyses.len(), 1);
}
