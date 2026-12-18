use super::*;
use crate::background_policy::{BackgroundDecision, BackgroundPolicy, ComputeBackend};
use crate::background_schedule::{WeeklySchedule, WeeklyWindow};
use crate::library::tests::{extract, Fixture};
use crate::worker::scheduler::BatchWait;
use chrono::{NaiveDate, TimeDelta, Weekday};
use std::{fs, time::Instant};

#[test]
fn cpu_dispatch_resumes_the_catalog_without_republishing_completed_work() {
    let fixture = Fixture::new();
    let original = fixture.source.join("fixture.jpg");
    let before = fs::metadata(&original).unwrap();
    let hash = blake3::hash(&fs::read(&original).unwrap());
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("source", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let operation = "synthetic-cpu";
    let seed_dispatcher = BackgroundDispatcher::default();
    let seed_wake = seed_dispatcher.waker();
    let enqueue = |id: &str, operation: &str| {
        library
            .enqueue_background_job(
                &JobSpec {
                    job_id: id.into(),
                    source_id: "source".into(),
                    operation: operation.into(),
                    target_id: id.into(),
                    target_revision: 1,
                    configuration: "v1".into(),
                },
                &seed_wake,
            )
            .unwrap()
    };
    for (id, state) in [
        ("a-paused", JobState::Paused),
        ("b-offline", JobState::WaitingSource),
    ] {
        let job = enqueue(id, operation);
        library
            .checkpoint_background_job(
                &job,
                JobCheckpoint {
                    state,
                    ..job.checkpoint
                },
                &[],
            )
            .unwrap();
    }
    let unrelated = enqueue("c-unrelated", "another-operation");
    let interrupted = enqueue("d-interrupted", operation);
    let started = library
        .checkpoint_background_job(
            &interrupted,
            JobCheckpoint {
                state: JobState::Running,
                ..interrupted.checkpoint
            },
            &[],
        )
        .unwrap();
    let committed = library
        .checkpoint_background_job(
            &started,
            JobCheckpoint {
                completed: 1,
                total: Some(2),
                ..started.checkpoint
            },
            &[CatalogChange::AddPhoto { photo_id: "first" }],
        )
        .unwrap();
    drop(library);

    let library = Library::open(&fixture.profile).unwrap();
    let mut reader = library.reader().unwrap();
    let resumed = reader.job("d-interrupted").unwrap().unwrap();
    assert_eq!(resumed.checkpoint.state, JobState::Queued);
    assert_eq!(resumed.checkpoint.completed, 1);
    assert!(resumed.sequence > committed.sequence);
    let completed = JobCheckpoint {
        state: JobState::Completed,
        completed: 2,
        ..committed.checkpoint
    };
    assert!(library
        .checkpoint_background_job(
            &committed,
            completed,
            &[CatalogChange::AddPhoto { photo_id: "stale" }],
        )
        .is_err());
    assert!(reader.photo_details("stale").unwrap().is_none());
    assert_eq!(reader.job("c-unrelated").unwrap(), Some(unrelated));

    let opening = NaiveDate::from_ymd_opt(2026, 12, 21)
        .unwrap()
        .and_hms_opt(22, 0, 0)
        .unwrap();
    let policy = BackgroundPolicy::Hours(
        WeeklySchedule::new(vec![WeeklyWindow::new(
            Weekday::Mon,
            opening.time(),
            (opening + TimeDelta::hours(2)).time(),
        )
        .unwrap()])
        .unwrap(),
    );
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let mut clock = [opening - TimeDelta::milliseconds(20), opening].into_iter();
    let mut processed = 0;
    library
        .dispatch_background_jobs(
            dispatcher,
            operation,
            || clock.next().expect("only one timed retry"),
            |now, job| {
                assert_eq!(job.spec.job_id, "d-interrupted");
                assert_eq!(job.checkpoint, resumed.checkpoint);
                assert_eq!(
                    library
                        .dispatch_background_jobs(
                            BackgroundDispatcher::default(),
                            operation,
                            || panic!("a second consumer must not run"),
                            |_, _| unreachable!(),
                        )
                        .unwrap_err()
                        .kind(),
                    io::ErrorKind::WouldBlock
                );
                let decision = policy.evaluate(Instant::now(), now, ComputeBackend::Cpu);
                if decision != BackgroundDecision::Allowed {
                    return Ok(DispatchStep::Waiting(BatchWait::Policy(decision)));
                }
                let running = library.checkpoint_background_job(
                    &job,
                    JobCheckpoint {
                        state: JobState::Running,
                        ..job.checkpoint
                    },
                    &[],
                )?;
                assert_eq!(running.attempts, 2);
                library.checkpoint_background_job(
                    &running,
                    completed,
                    &[CatalogChange::AddPhoto { photo_id: "second" }],
                )?;
                processed += 1;
                wake.stop();
                Ok(DispatchStep::NextBatch)
            },
        )
        .unwrap();
    assert_eq!(processed, 1);
    assert_eq!(clock.len(), 0);
    assert!(reader.next_background_job(operation).unwrap().is_none());
    assert_eq!(
        reader.job("d-interrupted").unwrap().unwrap().checkpoint,
        completed
    );
    assert_eq!(
        reader.job("a-paused").unwrap().unwrap().checkpoint.state,
        JobState::Paused
    );
    assert_eq!(
        reader.job("b-offline").unwrap().unwrap().checkpoint.state,
        JobState::WaitingSource
    );
    assert!(reader.photo_details("first").unwrap().is_some());
    assert!(reader.photo_details("second").unwrap().is_some());
    let after = fs::metadata(&original).unwrap();
    assert_eq!(fs::read_dir(&fixture.source).unwrap().count(), 1);
    assert_eq!(before.len(), after.len());
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(hash, blake3::hash(&fs::read(original).unwrap()));
}
