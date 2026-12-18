#[test]
#[ignore = "requires the isolated OBJ-001-H fixtures and DirectML runtime"]
fn confined_detector_refuses_stale_publication() {
    detector_publication("oriented.jpg", "blank.jpg", false);
}

#[test]
#[ignore = "requires the isolated OBJ-001-M fixtures and DirectML runtime"]
fn confined_detector_publishes_object_regions() {
    detector_publication("formation.jpg", "empty-sky.jpg", true);
}

fn detector_publication(positive_name: &str, negative_name: &str, normalized: bool) {
    use super::super::{photo_batches, start_object_worker, PhotoInput, PhotoRevision, OBJECTS};
    use crate::library::Library;
    use photo_finder_catalog::{Analysis, CatalogChange, FileLocation};

    let exe = std::env::current_exe().unwrap();
    let base = exe.parent().unwrap();
    let source = base.join("source");
    let profile = base.join(format!("catalog-{}", Uuid::new_v4()));
    let (library, mut writer) = Library::image_analysis_test_catalog(&profile, &source);
    let mut reader = library.reader().unwrap();
    let files = reader
        .indexed_files("fixtures", source.to_str().unwrap())
        .unwrap();
    let fixture = |name| files.iter().find(|f| f.file.relative_path == name).unwrap();
    let old = fixture(positive_name);
    let blank = fixture(negative_name);
    let (positive_token, positive_hash, _) = prepare_detector_input(positive_name);
    let (blank_token, blank_hash, _) = prepare_detector_input(negative_name);
    assert_eq!(
        old.digest,
        Some(*blake3::Hash::from_hex(positive_hash).unwrap().as_bytes())
    );
    assert_eq!(
        blank.digest,
        Some(*blake3::Hash::from_hex(blank_hash).unwrap().as_bytes())
    );
    assert_ne!(old.file.content_id, blank.file.content_id);
    let session = if normalized {
        start_object_worker(&[
            Uuid::parse_str(&positive_token).unwrap(),
            Uuid::parse_str(&blank_token).unwrap(),
        ])
        .unwrap_or_else(|error| panic!("RT-DETR handshake: {}", serde_json::to_value(error).unwrap()))
    } else {
        let child = launch(
            &base.join("worker-runtime"),
            &format!("{WORKER} --qualify-rt-detr {positive_token} {blank_token}"),
        )
        .unwrap();
        connect(child).unwrap()
    };
    assert_eq!(session.capabilities().devices, ["DmlExecutionProvider"]);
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
        let batch = photo_batches(&photos, OBJECTS, 1.try_into().unwrap())
            .unwrap()
            .next()
            .unwrap();
        let result = session
            .infer_photo_batch(batch, Duration::from_secs(60))
            .unwrap()
            .remove(0);
        assert_eq!(result.revision, revision);
        if normalized {
            let analysis = result.into_object_analysis().unwrap();
            let regions: Vec<serde_json::Value> = serde_json::from_str(&analysis.payload_json).unwrap();
            return (analysis, regions);
        }
        let output = result.output.unwrap();
        let regions = output["detections"].as_array().unwrap().clone();
        let analysis = Analysis {
            analysis_id: Uuid::new_v4().to_string(),
            content_id: result.revision.content_id.into(),
            kind: result.analysis.kind.into(),
            model_id: result.analysis.model.into(),
            model_version: result.analysis.model_version.into(),
            payload_json: serde_json::to_string(&output).unwrap(),
        };
        (analysis, regions)
    };
    let positive = normalized.then(|| {
        let (analysis, regions) = infer(&old.file, &positive_token);
        assert_eq!(regions.len(), 2);
        for region in &regions {
            assert_eq!(region["class_id"], 4);
            assert_eq!(region["label_fr"], "avion");
            assert_eq!(region["content_id"], old.file.content_id);
            assert_eq!(region["model_id"], OBJECTS.model);
            assert_eq!(region["model_version"], OBJECTS.model_version);
            assert!(region["score"].as_f64().unwrap() > 0.5);
        }
        let first = regions[0]["y"].as_f64().unwrap();
        let second = regions[1]["y"].as_f64().unwrap();
        assert!((first - second).abs() > 0.2);
        writer
            .apply_changes(&[CatalogChange::PublishAnalysis {
                file: &old.file,
                analysis: &analysis,
            }])
            .unwrap();
        assert_eq!(
            reader.photo_details(&old.file.photo_id).unwrap().unwrap().analyses,
            [analysis]
        );
        regions
    });
    // Le changement externe est représenté uniquement dans le catalogue.
    writer
        .apply_changes(&[CatalogChange::ReviseFile {
            file_id: &old.file.file_id,
            expected_revision: old.file.revision,
            new_revision: old.file.revision + 1,
            content_id: &blank.file.content_id,
        }])
        .unwrap();
    let details = reader.photo_details(&old.file.photo_id).unwrap().unwrap();
    assert!(details.analyses.is_empty());
    let current = &details.files[0];
    assert_eq!(current.file_id, old.file.file_id);
    assert_eq!(current.revision, old.file.revision + 1);
    let (stale, regions) = infer(&old.file, &positive_token);
    assert_eq!(regions.len(), if normalized { 2 } else { 5 });
    assert!(matches!(
        writer.apply_changes(&[CatalogChange::PublishAnalysis {
            file: &old.file,
            analysis: &stale,
        }]),
        Err(rusqlite::Error::QueryReturnedNoRows)
    ));
    let (accepted, regions) = infer(current, &blank_token);
    assert!(regions.is_empty());
    if normalized {
        assert_eq!(accepted.payload_json, "[]");
    }
    writer
        .apply_changes(&[CatalogChange::PublishAnalysis {
            file: current,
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
    assert_eq!(total, if normalized { 2 } else { 1 });
    assert_eq!(
        reader
            .photo_details(&current.photo_id)
            .unwrap()
            .unwrap()
            .analyses,
        [accepted]
    );
    let id = if normalized { "OBJ-003-D" } else { "OBJ-001-I" };
    println!(
        "{id} {}",
        serde_json::json!({
            "stale_regions": if normalized { 2 } else { 5 }, "current_regions": 0, "persisted_analyses": total,
            "positive_regions": positive,
            "rejected_revision": old.file.revision, "published_revision": current.revision
        })
    );
}

#[test]
#[ignore = "requires isolated formation/sky fixtures and the qualified RT-DETR runtime"]
fn library_publishes_streamed_object_regions() {
    use super::super::OBJECTS;
    use crate::library::Library;

    let exe = std::env::current_exe().unwrap();
    let base = exe.parent().unwrap();
    let source = base.join("source");
    let profile = base.join(format!("catalog-{}", Uuid::new_v4()));
    let (library, writer) = Library::image_analysis_test_catalog(&profile, &source);
    drop(writer);
    let files = library
        .reader()
        .unwrap()
        .indexed_files("fixtures", source.to_str().unwrap())
        .unwrap();
    let file = |name| files.iter().find(|f| f.file.relative_path == name).unwrap();
    let formation = &file("formation.jpg").file;
    let sky = &file("empty-sky.jpg").file;

    for (photo, count) in [(formation, 2), (sky, 0), (formation, 2)] {
        let actual = library
            .analyze_objects(&photo.photo_id)
            .unwrap_or_else(|error| panic!("RT-DETR: {}", serde_json::to_value(error).unwrap()));
        assert_eq!(actual, count);
    }
    drop(library);

    let reopened = Library::open(&profile).unwrap();
    let mut reader = reopened.reader().unwrap();
    let mut report = serde_json::Map::new();
    for (photo, count) in [(formation, 2), (sky, 0)] {
        let visible = reopened
            .object_regions(&photo.photo_id)
            .unwrap_or_else(|error| panic!("Régions de la fiche : {}", serde_json::to_value(error).unwrap()));
        let visible = serde_json::to_value(visible).unwrap();
        assert_eq!(visible["model_id"], OBJECTS.model);
        assert_eq!(visible["model_version"], OBJECTS.model_version);
        assert_eq!(visible["regions"].as_array().unwrap().len(), count);
        let details = reader.photo_details(&photo.photo_id).unwrap().unwrap();
        let [analysis] = details.analyses.as_slice() else {
            panic!("Une seule analyse attendue pour le modèle et le contenu");
        };
        assert_eq!(analysis.content_id, photo.content_id);
        assert_eq!(analysis.model_id, OBJECTS.model);
        assert_eq!(analysis.model_version, OBJECTS.model_version);
        let regions: Vec<serde_json::Value> = serde_json::from_str(&analysis.payload_json).unwrap();
        assert_eq!(regions.len(), count);
        for region in &regions {
            assert_eq!(region["class_id"], 4);
            assert_eq!(region["label_fr"], "avion");
            assert!(region["score"].as_f64().unwrap() > 0.5);
        }
        for (stored, displayed) in regions.iter().zip(visible["regions"].as_array().unwrap()) {
            for key in ["x", "y", "width", "height", "class_id", "label_fr", "score"] {
                assert_eq!(stored[key], displayed[key]);
            }
        }
        if let [first, second] = regions.as_slice() {
            assert!((first["y"].as_f64().unwrap() - second["y"].as_f64().unwrap()).abs() > 0.2);
        }
        report.insert(photo.relative_path.clone(), serde_json::json!(regions));
    }
    println!("OBJ-003-E {}", serde_json::Value::Object(report));
}
