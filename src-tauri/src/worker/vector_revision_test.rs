#[test]
#[ignore = "requires two isolated SRC-001-H fixtures and the qualified SigLIP 2 runtime"]
fn library_publishes_streamed_image_vectors() {
    use super::super::IMAGE_VECTOR;
    use crate::library::Library;
    use photo_finder_catalog::CatalogChange;
    use serde_json::Value;

    let exe = std::env::current_exe().unwrap();
    let base = exe.parent().unwrap();
    let source = base.join("source");
    let profile = base.join(format!("catalog-{}", Uuid::new_v4()));
    let (library, mut writer) = Library::image_analysis_test_catalog(&profile, &source);
    let mut reader = library.reader().unwrap();
    let files = reader
        .indexed_files("fixtures", source.to_str().unwrap())
        .unwrap();
    let fixture = |name| {
        &files
            .iter()
            .find(|f| f.file.relative_path == name)
            .unwrap()
            .file
    };
    let first = fixture("astronaut.png");
    let second = fixture("rocket.jpg");
    assert_ne!(first.content_id, second.content_id);
    let details = |reader: &mut photo_finder_catalog::CatalogReader| {
        reader.photo_details(&first.photo_id).unwrap().unwrap()
    };
    let encode = |library: &Library| {
        library
            .encode_image(&first.photo_id)
            .unwrap_or_else(|error| panic!("SigLIP 2: {}", serde_json::to_value(error).unwrap()));
    };

    encode(&library);
    let [old]: [photo_finder_catalog::Analysis; 1] =
        details(&mut reader).analyses.try_into().unwrap();
    encode(&library);
    assert_eq!(
        details(&mut reader).analyses.as_slice(),
        std::slice::from_ref(&old)
    );

    // Simule une nouvelle révision en pointant la fiche vers la deuxième copie.
    // Le changement porte uniquement sur le catalogue, les deux fichiers restent en place.
    writer
        .apply_changes(&[
            CatalogChange::MoveFile {
                from: second,
                source_id: &second.source_id,
                relative_path: "hors-ligne.jpg",
                location_key: "hors-ligne.jpg",
            },
            CatalogChange::MoveFile {
                from: first,
                source_id: &second.source_id,
                relative_path: &second.relative_path,
                location_key: &second.location_key,
            },
            CatalogChange::ReviseFile {
                file_id: &first.file_id,
                expected_revision: first.revision,
                new_revision: first.revision + 1,
                content_id: &second.content_id,
            },
        ])
        .unwrap();
    assert!(details(&mut reader).analyses.is_empty());
    assert!(matches!(
        writer.apply_changes(&[CatalogChange::PublishAnalysis {
            file: first,
            analysis: &old,
        }]),
        Err(rusqlite::Error::QueryReturnedNoRows)
    ));

    encode(&library);
    let [new]: [photo_finder_catalog::Analysis; 1] =
        details(&mut reader).analyses.try_into().unwrap();
    let old_data: Value = serde_json::from_str(&old.payload_json).unwrap();
    let new_data: Value = serde_json::from_str(&new.payload_json).unwrap();
    for (analysis, file, payload) in [(&old, first, &old_data), (&new, second, &new_data)] {
        assert_eq!(analysis.content_id, file.content_id);
        assert_eq!(analysis.kind, IMAGE_VECTOR.kind);
        assert_eq!(analysis.model_id, IMAGE_VECTOR.model);
        assert_eq!(analysis.model_version, IMAGE_VECTOR.model_version);
        let vector = payload["vector"].as_array().unwrap();
        assert_eq!(Some(vector.len()), IMAGE_VECTOR.vector_dimension);
        let norm = vector
            .iter()
            .map(|value| value.as_f64().unwrap().powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((norm - 1.0).abs() <= 1e-3);
    }
    assert_ne!(old_data["key"], new_data["key"]);
    assert_ne!(old_data["vector"], new_data["vector"]);

    drop(writer);
    drop(reader);
    drop(library);
    let reopened = Library::open(&profile).unwrap();
    encode(&reopened);
    let mut reader = reopened.reader().unwrap();
    let current = details(&mut reader);
    assert_eq!(current.files[0].revision, first.revision + 1);
    assert_eq!(current.analyses, [new]);
    let total: i64 = reader
        .snapshot(|tx| tx.query_row("SELECT count(*) FROM analyses", [], |row| row.get(0)))
        .unwrap();
    assert_eq!(total, 2);
    println!(
        "SRC-002 {}",
        serde_json::json!({
            "model": IMAGE_VECTOR.model,
            "revision": IMAGE_VECTOR.model_version,
            "dimension": IMAGE_VECTOR.vector_dimension,
            "published_vectors": total,
            "first_key": old_data["key"],
            "replacement_key": new_data["key"],
            "file_revision": current.files[0].revision,
        })
    );
}
