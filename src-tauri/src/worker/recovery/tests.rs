use super::*;
use crate::worker::{PhotoRevision, RemoteError};
use serde_json::Map;
use std::collections::BTreeSet;

const ANALYSIS: AnalysisSpec<'static> = AnalysisSpec {
    kind: "scene",
    model: "synthetic",
    model_version: "v1",
    vector_dimension: None,
};

fn photos<const N: usize>(names: [&'static str; N]) -> [PhotoInput<'static>; N] {
    names.map(|id| PhotoInput {
        revision: PhotoRevision {
            photo_id: id,
            file_id: id,
            content_id: id,
            file_revision: 1,
        },
        input_ref: id,
    })
}

fn result<'a>(
    batch: PhotoBatch<'a>,
    fail_memory: &[&str],
) -> Result<Vec<PhotoResult<'a>>, WorkerError> {
    Ok(batch
        .photos()
        .iter()
        .map(|photo| PhotoResult {
            revision: photo.revision,
            analysis: batch.analysis(),
            output: if fail_memory.contains(&photo.input_ref) {
                Err(WorkerError::Remote(RemoteError {
                    code: "GPU_MEMORY".into(),
                    message: String::new(),
                    correlation_id: String::new(),
                    retryable: true,
                }))
            } else if photo.input_ref == "invalid" {
                Err(WorkerError::InvalidRequest)
            } else {
                Ok(Map::new())
            },
        })
        .collect())
}

#[test]
fn halves_actual_batch_and_preserves_partial_success_through_manual_resume() {
    let photos = photos(["ok", "invalid", "c", "d"]);
    let batch = photo_batches(&photos, ANALYSIS, NonZeroUsize::MAX)
        .unwrap()
        .next()
        .unwrap();
    let mut recovery = BatchRecovery::new(batch);
    let mut calls = Vec::new();
    let mut published = BTreeSet::new();
    let mut commit = |stage: &RecoveryCheckpoint<'_>| {
        for r in &stage.finished {
            assert!(published.insert(r.revision.photo_id.to_owned()));
            if r.revision.photo_id == "invalid" {
                assert_eq!(r.output, Err(WorkerError::InvalidRequest));
            } else {
                assert!(r.output.is_ok());
            }
        }
        Ok::<_, ()>(())
    };
    for expected in [
        RecoveryState::Ready,
        RecoveryState::Ready,
        RecoveryState::PausedGpuMemory,
    ] {
        assert_eq!(
            recovery
                .advance(
                    |batch| {
                        calls.push(
                            batch
                                .photos()
                                .iter()
                                .map(|p| p.input_ref.to_owned())
                                .collect::<Vec<_>>(),
                        );
                        result(batch, &["c", "d"])
                    },
                    &mut commit
                )
                .unwrap(),
            expected
        );
    }
    assert_eq!(
        calls,
        [vec!["ok", "invalid", "c", "d"], vec!["c", "d"], vec!["c"]]
    );
    assert_eq!(
        recovery
            .advance(|_| panic!("suspended"), &mut commit)
            .unwrap(),
        RecoveryState::PausedGpuMemory
    );
    recovery.resume();
    for (id, expected) in [("c", RecoveryState::Ready), ("d", RecoveryState::Complete)] {
        assert_eq!(
            recovery
                .advance(
                    |batch| {
                        assert_eq!(batch.photos().len(), 1);
                        assert_eq!(batch.photos()[0].input_ref, id);
                        result(batch, &[])
                    },
                    &mut commit
                )
                .unwrap(),
            expected
        );
    }
    assert_eq!(
        recovery
            .advance(|_| panic!("complete"), &mut commit)
            .unwrap(),
        RecoveryState::Complete
    );
    assert_eq!(published.len(), 4);
}

#[test]
fn checkpoint_failure_replays_staged_outputs_without_reinference() {
    let photos = photos(["left", "right"]);
    let batch = photo_batches(&photos, ANALYSIS, NonZeroUsize::MAX)
        .unwrap()
        .next()
        .unwrap();
    let mut recovery = BatchRecovery::new(batch);
    let failed = recovery.advance(
        |batch| result(batch, &["right"]),
        |stage| {
            assert_eq!(stage.finished[0].revision.photo_id, "left");
            Err("rollback")
        },
    );
    assert!(matches!(failed, Err(RecoveryError::Checkpoint("rollback"))));
    recovery
        .advance(
            |_| panic!("staged"),
            |stage| {
                assert_eq!(stage.remaining, photos[1..]);
                assert_eq!(stage.finished.len(), 1);
                assert!(stage.finished[0].output.is_ok());
                assert_eq!(stage.next_limit.get(), 1);
                Ok::<_, ()>(())
            },
        )
        .unwrap();
    assert_eq!(
        recovery
            .advance(
                |batch| result(batch, &[]),
                |stage| {
                    assert_eq!(stage.finished.len(), 1);
                    assert_eq!(stage.finished[0].revision.photo_id, "right");
                    Ok::<_, ()>(())
                }
            )
            .unwrap(),
        RecoveryState::Complete
    );
}
