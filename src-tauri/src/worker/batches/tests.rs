use super::*;
use serde_json::json;

const ANALYSIS: AnalysisSpec<'static> = AnalysisSpec {
    kind: "scene",
    model: "synthetic",
    model_version: "v1",
    vector_dimension: Some(2),
};

fn photo(revision: i64, input_ref: &str) -> PhotoInput<'_> {
    PhotoInput {
        revision: PhotoRevision {
            photo_id: "photo-local",
            file_id: "file-local",
            content_id: if revision == 1 {
                "old-content"
            } else {
                "new-content"
            },
            file_revision: revision,
        },
        input_ref,
    }
}

#[test]
fn empty_and_partial_batches_are_scheduling_boundaries() {
    let limit = NonZeroUsize::new(2).unwrap();
    assert_eq!(photo_batches(&[], ANALYSIS, limit).unwrap().len(), 0);
    let inputs = [photo(1, "first"); 5];
    let lengths: Vec<_> = photo_batches(&inputs, ANALYSIS, limit)
        .unwrap()
        .map(|batch| batch.photos().len())
        .collect();
    assert_eq!(lengths, vec![2, 2, 1]);
}

#[test]
fn isolates_invalid_input_and_preserves_every_local_key_in_input_order() {
    let photos = [
        photo(2, "new"),
        photo(1, "../source"),
        photo(1, "old"),
        photo(2, "failed"),
    ];
    let batch = photo_batches(&photos, ANALYSIS, NonZeroUsize::MAX)
        .unwrap()
        .next()
        .unwrap();
    let results = batch.execute(|wire| {
        let on_wire = serde_json::to_value(wire).unwrap();
        assert_eq!(on_wire, json!({"model":"synthetic","model_version":"v1","items":[
            {"item_id":"0","input_ref":"new"},{"item_id":"2","input_ref":"old"},{"item_id":"3","input_ref":"failed"}
        ]}));
        let error = serde_json::from_value(serde_json::to_value(crate::PublicError::from_code("GPU_MEMORY")).unwrap()).unwrap();
        Ok([
            ("3".into(),Err(WorkerError::Remote(error))),
            ("2".into(),Ok(Map::from_iter([("result".into(), json!("old"))]))),
            ("0".into(),Ok(Map::from_iter([("result".into(), json!("new"))]))),
        ].into_iter().collect())
    }).unwrap();
    for (out, input) in results.iter().zip(photos) {
        assert_eq!(out.revision, input.revision);
        assert_eq!(out.analysis, ANALYSIS);
    }
    assert_eq!(results[0].output.as_ref().unwrap()["result"], "new");
    assert_eq!(results[1].output, Err(WorkerError::InvalidRequest));
    assert_eq!(results[2].output.as_ref().unwrap()["result"], "old");
    assert!(
        matches!(&results[3].output, Err(WorkerError::Remote(error)) if error.code == "GPU_MEMORY")
    );
}

#[test]
fn respects_model_output_size_and_image_limits() {
    let photos = vec![photo(1, "tmp"); 99];
    let batches = photo_batches(&photos, ANALYSIS, NonZeroUsize::MAX).unwrap();
    assert_eq!(
        batches.map(|b| b.photos().len()).collect::<Vec<_>>(),
        [32, 32, 32, 3]
    );
    let wide = AnalysisSpec {
        vector_dimension: Some(512),
        ..ANALYSIS
    };
    let batches = photo_batches(&photos, wide, NonZeroUsize::MAX).unwrap();
    assert!(batches.map(|b| b.photos().len()).all(|n| n <= 4));
}

#[test]
fn invalid_local_targets_never_reach_the_worker() {
    let photos = [photo(0, "valid"), photo(1, "path/invalid")];
    let batch = photo_batches(&photos, ANALYSIS, NonZeroUsize::MAX)
        .unwrap()
        .next()
        .unwrap();
    let results = batch.execute(|_| panic!("no request expected")).unwrap();
    assert!(results
        .iter()
        .all(|r| r.output == Err(WorkerError::InvalidRequest)));
}
