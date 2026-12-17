#[test]
#[ignore = "requires the isolated OBJ-001-H fixtures and DirectML runtime"]
fn confined_detector_refuses_stale_publication() {
    use super::super::{photo_batches, AnalysisSpec, PhotoInput, PhotoRevision};
    use crate::library::Library;
    use photo_finder_catalog::{Analysis, CatalogChange, FileLocation};

    let exe = std::env::current_exe().unwrap();
    let base = exe.parent().unwrap();
    let source = base.join("source");
    let profile = base.join(format!("catalog-{}", Uuid::new_v4()));
    let (library, mut writer) = Library::detector_test_catalog(&profile, &source);
    let mut reader = library.reader().unwrap();
    let files = reader
        .indexed_files("fixtures", source.to_str().unwrap())
        .unwrap();
    let fixture = |name| files.iter().find(|f| f.file.relative_path == name).unwrap();
    let old = fixture("oriented.jpg");
    let blank = fixture("blank.jpg");
    let (bus_token, bus_hash, _) = prepare_detector_input("oriented.jpg");
    let (blank_token, blank_hash, _) = prepare_detector_input("blank.jpg");
    assert_eq!(
        old.digest,
        Some(*blake3::Hash::from_hex(bus_hash).unwrap().as_bytes())
    );
    assert_eq!(
        blank.digest,
        Some(*blake3::Hash::from_hex(blank_hash).unwrap().as_bytes())
    );
    assert_ne!(old.file.content_id, blank.file.content_id);
    let runtime = base.join("worker-runtime");
    let child = launch(
        &runtime,
        &format!("{WORKER} --qualify-rt-detr {bus_token} {blank_token}"),
    )
    .unwrap();
    let session = connect(child).unwrap();
    assert_eq!(session.capabilities().devices, ["DmlExecutionProvider"]);
    let spec = AnalysisSpec {
        kind: "objects",
        model: "rt-detr-r50vd",
        model_version: "b5266597ef253407995497df94da34f244bbec05",
        vector_dimension: None,
    };
    // Le changement externe est représenté uniquement dans le catalogue.
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: &old.file.file_id,
            expected_revision: old.file.revision,
            new_revision: old.file.revision + 1,
            content_id: &blank.file.content_id,
        }])
        .unwrap();
    let current = reader
        .photo_details(&old.file.photo_id)
        .unwrap()
        .unwrap()
        .files
        .remove(0);
    assert_eq!(current.file_id, old.file.file_id);
    assert_eq!(current.revision, old.file.revision + 1);
    let infer = |file: &FileLocation, token: &str| {
        let revision = PhotoRevision {
            file_id: &file.file_id,
            photo_id: &file.photo_id,
            file_revision: file.revision,
            content_id: &file.content_id,
        };
        let photos = [PhotoInput {
            revision,
            input_ref: token,
        }];
        let batch = photo_batches(&photos, spec, 1.try_into().unwrap())
            .unwrap()
            .next()
            .unwrap();
        let result = session
            .infer_photo_batch(batch, Duration::from_secs(60))
            .unwrap()
            .remove(0);
        assert_eq!(result.revision, revision);
        let output = result.output.unwrap();
        let count = output["detections"].as_array().unwrap().len();
        let analysis = Analysis {
            analysis_id: Uuid::new_v4().to_string(),
            content_id: result.revision.content_id.into(),
            kind: result.analysis.kind.into(),
            model_id: result.analysis.model.into(),
            model_version: result.analysis.model_version.into(),
            payload_json: serde_json::to_string(&output).unwrap(),
        };
        (analysis, count)
    };
    let (stale, regions) = infer(&old.file, &bus_token);
    assert_eq!(regions, 5);
    assert!(matches!(
        writer.apply_changes(&[CatalogChange::PublishAnalysis {
            file: &old.file,
            analysis: &stale,
        }]),
        Err(rusqlite::Error::QueryReturnedNoRows)
    ));
    let (accepted, regions) = infer(&current, &blank_token);
    assert_eq!(regions, 0);
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: &current,
            analysis: &accepted,
        }])
        .unwrap();
    drop(writer);
    drop(reader);
    drop(library);
    let reopened = Library::open(&profile).unwrap();
    let mut reader = reopened.reader().unwrap();
    let total: i64 = reader
        .snapshot(|tx| tx.query_row("SELECT count(*) FROM analyses", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(total, 1);
    assert_eq!(
        reader
            .photo_details(&current.photo_id)
            .unwrap()
            .unwrap()
            .analyses,
        [accepted]
    );
    println!(
        "OBJ-001-I {}",
        serde_json::json!({
            "stale_regions": 5, "current_regions": 0, "persisted_analyses": total,
            "rejected_revision": old.file.revision, "published_revision": current.revision
        })
    );
}
