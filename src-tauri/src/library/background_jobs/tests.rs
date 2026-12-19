use super::*;
use crate::background_policy::{BackgroundDecision, BackgroundPolicy, ComputeBackend};
use crate::background_schedule::{WeeklySchedule, WeeklyWindow};
use crate::library::tests::{extract, source_manifest, Fixture};
use crate::worker::scheduler::BatchWait;
use chrono::{NaiveDate, TimeDelta, Weekday};
use std::{fs, time::Instant};

#[test]
fn profile_schedule_keeps_face_job_queued_across_reopen() {
    let fixture = Fixture::new();
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let seed = BackgroundDispatcher::default().waker();
    library.enqueue_imported_face_jobs(&seed).unwrap();
    let jobs = library
        .reader()
        .unwrap()
        .jobs_by_state(JobState::Queued, None, NonZeroU16::MIN)
        .unwrap();
    let [job] = jobs.as_slice() else {
        panic!("Un travail facial attendu")
    };
    assert_eq!(job.attempts, 0);
    let config = fixture.profile.join("config");
    fs::create_dir_all(&config).unwrap();
    let settings = serde_json::json!({
        "version": 1,
        "backgroundSchedule": {
            "enabled": true,
            "windows": [{"day": "Mon", "start": "22:00", "end": "07:00"}]
        }
    });
    let path = config.join("settings.json");
    fs::write(&path, settings.to_string()).unwrap();

    let monday = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
    let policy = BackgroundPolicy::from_profile(&fixture.profile).unwrap();
    assert_eq!(
        policy.evaluate(
            Instant::now(),
            monday.and_hms_opt(22, 0, 0).unwrap(),
            ComputeBackend::Cpu
        ),
        BackgroundDecision::Allowed
    );
    let closed = monday.and_hms_opt(21, 59, 59).unwrap();
    drop(library);
    for _ in 0..2 {
        let current = Library::open(&fixture.profile).unwrap();
        let dispatcher = BackgroundDispatcher::default();
        let wake = dispatcher.waker();
        let mut calls = 0;
        current
            .dispatch_profile_face_jobs(
                dispatcher,
                || {
                    calls += 1;
                    if calls == 1 {
                        wake.notify();
                    } else {
                        wake.stop();
                    }
                    closed
                },
                |_| panic!("Lot engagé hors créneau"),
            )
            .unwrap();
        assert_eq!(calls, 2);
        assert_eq!(
            current
                .reader()
                .unwrap()
                .job(&job.spec.job_id)
                .unwrap()
                .as_ref(),
            Some(job)
        );
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), settings.to_string());
    let current = Library::open(&fixture.profile).unwrap();
    let wait = || serde_json::to_value(current.face_schedule_wait(closed).unwrap()).unwrap();
    let expected = serde_json::json!({"day":"Mon","time":"22:00","job_ids":[job.spec.job_id]});
    assert_eq!(wait(), expected);
    assert!(current
        .face_schedule_wait(monday.and_hms_opt(22, 0, 0).unwrap())
        .unwrap()
        .is_none());
    current.pause_face_job(&job.spec.job_id).unwrap().unwrap();
    assert!(wait().is_null());
    current.resume_face_job(&job.spec.job_id).unwrap().unwrap();
    assert_eq!(wait(), expected);
    current.save_background_schedule(false, None).unwrap();
    assert!(wait().is_null());
    assert_eq!(
        current
            .reader()
            .unwrap()
            .job(&job.spec.job_id)
            .unwrap()
            .unwrap()
            .attempts,
        0
    );
    assert_eq!(source_manifest(&fixture.source), before);
}

#[test]
fn indexing_reports_low_usage_for_queued_face_jobs() {
    use crate::background_policy::UsageSample;
    use std::time::Duration;

    let fixture = Fixture::new();
    let before = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    library
        .enqueue_imported_face_jobs(&BackgroundDispatcher::default().waker())
        .unwrap();
    let id = library.reader().unwrap().unfinished_face_jobs().unwrap()[0]
        .spec
        .job_id
        .clone();
    let settings = serde_json::json!({"enabled": true, "idleSeconds": 10, "cpuResume": 20,
                                      "cpuSuspend": 40, "gpuResume": 10, "gpuSuspend": 30});
    library
        .save_background_settings(false, None, Some(serde_json::from_value(settings).unwrap()))
        .unwrap();
    let local = chrono::Local::now().naive_local();
    let wait = || serde_json::to_value(library.face_schedule_wait(local).unwrap()).unwrap();
    for (idle, load, mut expected) in [
        (
            None,
            None,
            serde_json::json!({"reason":"activity_unavailable"}),
        ),
        (
            Some(0),
            Some(5),
            serde_json::json!({"reason":"user_activity"}),
        ),
        (
            Some(30),
            None,
            serde_json::json!({"reason":"load_unavailable","resource":"CPU"}),
        ),
        (
            Some(30),
            Some(90),
            serde_json::json!({"reason":"load_too_high_or_not_yet_stable","resource":"CPU"}),
        ),
    ] {
        library
            .face_policy
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .observe(
                Instant::now(),
                UsageSample {
                    idle_for: idle.map(Duration::from_secs),
                    cpu_percent: load,
                    gpu_percent: None,
                },
            );
        expected["job_ids"] = serde_json::json!([id]);
        assert_eq!(wait(), expected);
    }
    library.pause_face_job(&id).unwrap().unwrap();
    assert!(wait().is_null());
    assert_eq!(source_manifest(&fixture.source), before);
}

#[test]
fn facial_consumer_follows_viewer_navigation_close_and_manual_pause() {
    let fixture = Fixture::new();
    fs::write(fixture.source.join("second.jpg"), [255, 216, 255, 224, 2]).unwrap();
    let before = source_manifest(&fixture.source);
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let photos = library
        .reader()
        .unwrap()
        .search_gallery("", None, None, NonZeroU16::new(2).unwrap())
        .unwrap()
        .entries;
    let mut jobs: Vec<_> = photos
        .into_iter()
        .map(|photo| {
            let job = library
                .enqueue_face_detection(&photo.photo_id, &wake)
                .ok()
                .unwrap();
            (job.spec.job_id, photo.photo_id)
        })
        .collect();
    jobs.sort();
    let [first, second] = jobs.as_slice() else {
        panic!("Deux photos attendues")
    };
    library.set_open_photo(Some(second.1.clone()));
    let mut steps = 0;
    library
        .dispatch_background_jobs(
            dispatcher,
            "faces",
            || chrono::Local::now().naive_local(),
            |_, job| {
                match steps {
                    0 => {
                        assert_eq!(job.spec.job_id, second.0);
                        library.set_open_photo(Some(first.1.clone()));
                    }
                    1 => {
                        assert_eq!(job.spec.job_id, first.0);
                        library.set_open_photo(Some(second.1.clone()));
                    }
                    2 => {
                        assert_eq!(job.spec.job_id, second.0);
                        library.set_open_photo(None);
                    }
                    3 => {
                        assert_eq!(job.spec.job_id, first.0);
                        library.pause_face_job(&second.0)?.unwrap();
                        library.set_open_photo(Some(second.1.clone()));
                    }
                    4 => {
                        assert_eq!(job.spec.job_id, first.0);
                        wake.stop();
                    }
                    _ => unreachable!(),
                }
                steps += 1;
                Ok(DispatchStep::NextBatch)
            },
        )
        .unwrap();
    assert_eq!(steps, 5);
    let paused = library.reader().unwrap().job(&second.0).unwrap().unwrap();
    assert_eq!(paused.checkpoint.state, JobState::Paused);
    assert_eq!(paused.attempts, 0);
    assert_eq!(source_manifest(&fixture.source), before);
}

#[test]
fn face_detection_cpu_requests_survive_reopen_and_track_the_file_revision() {
    let fixture = Fixture::new();
    let copy = fixture.source.join("fixture.jpg");
    let before = fs::metadata(&copy).unwrap();
    let hash = blake3::hash(&fs::read(&copy).unwrap());
    let seed = Library::open(&fixture.profile).unwrap();
    seed.import_with("source", &fixture.source, &fixture.identity, extract)
        .unwrap();
    drop(seed);
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let (events, published) = std::sync::mpsc::channel();
    let library = Library::open_for_gallery(&fixture.profile, wake.clone(), move |job| {
        events
            .send((job.spec.job_id.clone(), job.sequence, job.checkpoint))
            .unwrap();
    })
    .unwrap();
    let mut reader = library.reader().unwrap();
    let photo = reader
        .search_gallery("", None, None, NonZeroU16::MIN)
        .unwrap()
        .entries
        .pop()
        .unwrap();
    let file = reader
        .gallery_original(&photo.photo_id)
        .unwrap()
        .unwrap()
        .file;
    let enqueue = |library: &Library, photo_id| {
        library
            .enqueue_face_detection(photo_id, &wake)
            .map_err(|error| serde_json::to_value(error).unwrap())
    };

    assert_eq!(
        enqueue(&library, "absent").unwrap_err()["code"],
        "INVALID_REQUEST"
    );
    assert!(reader
        .jobs_by_state(JobState::Queued, None, NonZeroU16::MIN)
        .unwrap()
        .is_empty());
    let first = enqueue(&library, &photo.photo_id).unwrap();
    assert_eq!(first.spec.operation, "faces");
    assert_eq!(first.spec.configuration, "yunet/2023mar/cpu");
    assert_eq!(first.spec.source_id, "source");
    assert_eq!(first.spec.target_id, file.file_id);
    assert_eq!(first.spec.target_revision, file.revision);
    assert_eq!(first.checkpoint.state, JobState::Queued);
    assert!(published.try_recv().is_err());
    let paused = library.pause_face_job(&first.spec.job_id).unwrap().unwrap();
    assert_eq!(paused.checkpoint.state, JobState::Paused);
    assert_eq!(paused.sequence, first.sequence + 1);
    assert_eq!(paused.attempts, 0);
    assert_eq!(
        library.pause_face_job(&first.spec.job_id).unwrap().as_ref(),
        Some(&paused)
    );
    assert_eq!(
        published.try_recv().unwrap(),
        (
            first.spec.job_id.clone(),
            paused.sequence,
            paused.checkpoint
        )
    );
    assert!(published.try_recv().is_err());
    assert!(library.claim_face_batch(&first).unwrap().is_none());
    drop(reader);
    drop(library);

    let library = Library::open(&fixture.profile).unwrap();
    assert_eq!(enqueue(&library, &photo.photo_id).unwrap(), paused);
    // Changer seulement la révision cataloguée. La copie de la source ne bouge pas.
    library
        .write_background_jobs(|writer| {
            writer.apply_changes(&[CatalogChange::ReviseFile {
                file_id: &file.file_id,
                expected_revision: file.revision,
                new_revision: file.revision + 1,
                content_id: &file.content_id,
            }])
        })
        .unwrap();
    let revised = enqueue(&library, &photo.photo_id).unwrap();
    assert_ne!(revised.spec.job_id, paused.spec.job_id);
    assert_eq!(revised.spec.target_id, paused.spec.target_id);
    assert_eq!(revised.spec.target_revision, file.revision + 1);
    assert_eq!(enqueue(&library, &photo.photo_id).unwrap(), revised);

    let backend = ComputeBackend::Cpu;
    let now = NaiveDate::from_ymd_opt(2026, 12, 21)
        .unwrap()
        .and_hms_opt(22, 0, 0)
        .unwrap();
    let mut selected = None;
    library
        .dispatch_background_jobs(
            dispatcher,
            "faces",
            || now,
            |local_now, job| {
                assert_eq!(
                    BackgroundPolicy::Disabled.evaluate(Instant::now(), local_now, backend),
                    BackgroundDecision::Allowed
                );
                selected = Some(job);
                wake.stop();
                Ok(DispatchStep::NextBatch)
            },
        )
        .unwrap();
    assert_eq!(selected, Some(revised));
    assert!(matches!(library.face_detections(&photo.photo_id), Ok(None)));
    let after = fs::metadata(&copy).unwrap();
    assert_eq!(fs::read_dir(&fixture.source).unwrap().count(), 1);
    assert_eq!(before.len(), after.len());
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    assert_eq!(before.permissions(), after.permissions());
    assert_eq!(hash, blake3::hash(&fs::read(copy).unwrap()));
}

#[test]
fn manual_resume_wakes_an_idle_consumer_and_retries_only_the_selected_face() {
    use std::sync::mpsc;
    use std::time::Duration;

    let fixture = Fixture::new();
    let seed = Library::open(&fixture.profile).unwrap();
    seed.import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let seed_wake = BackgroundDispatcher::default().waker();
    let paused = |id: &str| {
        let job = seed
            .enqueue_background_job(
                &JobSpec {
                    job_id: id.into(),
                    source_id: "album".into(),
                    operation: "faces".into(),
                    target_id: id.into(),
                    target_revision: 1,
                    configuration: "yunet/2023mar/cpu".into(),
                },
                &seed_wake,
            )
            .unwrap();
        seed.checkpoint_background_job(
            &job,
            JobCheckpoint {
                state: JobState::Paused,
                ..job.checkpoint
            },
            &[],
        )
        .unwrap()
    };
    let selected = paused("selected");
    let other = paused("other");
    drop(seed);

    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let (events, published) = mpsc::channel();
    let library = Library::open_for_gallery(&fixture.profile, wake.clone(), move |job| {
        events
            .send((job.spec.job_id.clone(), job.sequence, job.checkpoint))
            .unwrap();
    })
    .unwrap();
    let (steps, received) = mpsc::channel();
    let timeout = Duration::from_secs(5);
    std::thread::scope(|scope| {
        let consumer = scope.spawn(|| {
            dispatcher
                .run(
                    || chrono::Local::now().naive_local(),
                    |_| {
                        let ready = library
                            .reader()?
                            .next_background_job("faces")
                            .map_err(io::Error::other)?;
                        steps.send(ready.map(|job| job.spec.job_id)).unwrap();
                        Ok::<_, io::Error>(DispatchStep::Idle)
                    },
                )
                .unwrap();
        });
        // Stop the waiter even if an assertion fails.
        struct Stop(BackgroundWake);
        impl Drop for Stop {
            fn drop(&mut self) {
                self.0.stop();
            }
        }
        let stop = Stop(wake);
        assert_eq!(received.recv_timeout(timeout).unwrap(), None);
        let resumed = library.resume_face_job("selected").unwrap().unwrap();
        assert_eq!(resumed.sequence, selected.sequence + 1);
        assert_eq!(resumed.checkpoint.state, JobState::Queued);
        assert_eq!(resumed.attempts, 0);
        assert_eq!(
            received.recv_timeout(timeout).unwrap().as_deref(),
            Some("selected")
        );
        assert_eq!(
            published.try_recv().unwrap(),
            ("selected".into(), resumed.sequence, resumed.checkpoint)
        );
        drop(stop);
        consumer.join().unwrap();
    });
    let mut reader = library.reader().unwrap();
    let queued = reader.job("selected").unwrap().unwrap();
    let running = library.claim_face_batch(&queued).unwrap().unwrap();
    assert_eq!(
        library.pause_face_job("selected").unwrap().as_ref(),
        Some(&running)
    );
    assert!(published.try_recv().is_err());
    let failed = library
        .checkpoint_background_job(
            &running,
            JobCheckpoint {
                state: JobState::Failed,
                failed: 1,
                ..running.checkpoint
            },
            &[],
        )
        .unwrap();
    let retry = library.resume_face_job("selected").unwrap().unwrap();
    assert_eq!(retry.sequence, failed.sequence + 1);
    assert_eq!(retry.attempts, 1);
    assert_eq!(retry.checkpoint, queued.checkpoint);
    assert!(library.resume_face_job("selected").unwrap().is_none());
    assert_eq!(reader.job("selected").unwrap(), Some(retry));
    assert_eq!(reader.job("other").unwrap(), Some(other));
}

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

#[cfg(windows)]
#[test]
#[ignore = "requires qualify-gpu-usage.py --catalog-test on the RTX 3090"]
fn gpu_catalog_batch_waits_then_computes_on_cuda() {
    use std::{path::PathBuf, sync::Arc, thread, time::Duration};

    let profile = PathBuf::from(std::env::var_os("PHOTO_FINDER_GPU_TEST_PROFILE").unwrap());
    let python = std::env::var_os("PHOTO_FINDER_GPU_TEST_PYTHON").unwrap();
    let fixture = Fixture::new();
    let manifest = source_manifest(&fixture.source);
    let library = Library::open(&fixture.profile).unwrap();
    library
        .import_with("source", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    drop(library);
    let snapshot = |job: &StoredJob| (job.spec.job_id.clone(), job.sequence, job.checkpoint);
    let (events, published) = std::sync::mpsc::channel();
    let library = Library::open_for_gallery(&fixture.profile, wake.clone(), move |job| {
        events.send(snapshot(job)).unwrap();
    })
    .unwrap();
    let operation = "synthetic-cuda";
    let spec = JobSpec {
        job_id: "matrix-batch".into(),
        operation: operation.into(),
        source_id: "source".into(),
        target_id: "matrix".into(),
        target_revision: 1,
        configuration: "cuda:0".into(),
    };
    let queued = library.enqueue_background_job(&spec, &wake).unwrap();
    let witness = library
        .enqueue_background_job(
            &JobSpec {
                operation: "another-operation".into(),
                job_id: "other-batch".into(),
                ..spec
            },
            &wake,
        )
        .unwrap();
    fs::create_dir_all(fixture.profile.join("config")).unwrap();
    fs::copy(
        profile.join("config/settings.json"),
        fixture.profile.join("config/settings.json"),
    )
    .unwrap();
    let library = Arc::new(library);
    let consumer = Arc::clone(&library);
    let worker = thread::spawn(move || {
        consumer.dispatch_qualification_cuda_jobs(dispatcher, &PathBuf::from(python))
    });
    let expected = serde_json::json!({
        "job_ids": [queued.spec.job_id],
        "reason": "load_too_high_or_not_yet_stable",
        "resource": "GPU"
    });
    let start = Instant::now();
    for _ in 0..5 {
        loop {
            let wait = serde_json::to_value(library.dispatched_job_wait().unwrap()).unwrap();
            if wait == expected {
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(40) && !worker.is_finished());
            thread::sleep(Duration::from_millis(50));
        }
        thread::sleep(Duration::from_millis(250));
    }
    assert_eq!(
        library
            .reader()
            .unwrap()
            .job(&queued.spec.job_id)
            .unwrap()
            .as_ref(),
        Some(&queued)
    );
    assert_eq!(queued.attempts, 0);
    assert!(published.try_recv().is_err());
    println!("Indexation: {expected}");
    fs::write(profile.join("observed-wait"), []).unwrap();
    let (id, seq, checkpoint) = published.recv_timeout(Duration::from_secs(30)).unwrap();
    assert!(profile.join("load-stopped").is_file());
    assert_eq!((id, seq), (queued.spec.job_id.clone(), queued.sequence + 1));
    assert_eq!(checkpoint.state, JobState::Running);
    assert!(library.dispatched_job_wait().unwrap().is_none());
    let completed = published.recv_timeout(Duration::from_secs(30)).unwrap();
    wake.stop();
    worker.join().unwrap().unwrap();
    drop(library);
    let reopened = Library::open(&fixture.profile).unwrap();
    let mut reader = reopened.reader().unwrap();
    let done = reader.job(&queued.spec.job_id).unwrap().unwrap();
    assert_eq!(completed, snapshot(&done));
    assert!(published.try_recv().is_err());
    println!(
        "Indexation: {} completed {}/{} at sequence {}",
        done.spec.job_id,
        done.checkpoint.completed,
        done.checkpoint.total.unwrap(),
        done.sequence
    );
    assert_eq!(done.checkpoint.state, JobState::Completed);
    assert_eq!(
        (
            done.attempts,
            done.checkpoint.completed,
            done.checkpoint.total
        ),
        (1, 1, Some(1))
    );
    assert_eq!(reader.job(&witness.spec.job_id).unwrap(), Some(witness));
    assert_eq!(source_manifest(&fixture.source), manifest);
}

#[test]
fn unavailable_gpu_wait_is_scoped_until_profile_switches_to_hours() {
    use crate::background_policy::UsageSample;
    use photo_finder_catalog::JobStage;
    use serde_json::json;
    use std::time::Duration;

    let fixture = Fixture::new();
    let before = source_manifest(&fixture.source);
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let library = Library::open_for_gallery(&fixture.profile, wake.clone(), |_| {}).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let enqueue = |id: &str, operation: &str| {
        library
            .enqueue_background_job(
                &JobSpec {
                    job_id: id.into(),
                    operation: operation.into(),
                    source_id: "album".into(),
                    target_id: id.into(),
                    target_revision: 1,
                    configuration: "qualification".into(),
                },
                &wake,
            )
            .unwrap()
    };
    let gpu = enqueue("gpu-batch", "synthetic-gpu");
    let witness = enqueue("witness", "synthetic-control");
    let mut reader = library.reader().unwrap();
    let pending = reader.unfinished_jobs(None).unwrap();
    let faces = reader.unfinished_face_jobs().unwrap();
    assert_eq!(faces.len(), 1);
    assert_eq!(faces[0].spec.operation, "faces");
    assert_eq!(pending.len(), 3);
    assert!(pending.contains(&faces[0]));
    for job in [&gpu, &witness] {
        assert!(pending.contains(job));
        assert_eq!(job.checkpoint.stage, JobStage::Discovery);
    }
    drop(reader);
    let usage = |enabled| {
        serde_json::from_value(json!({
            "enabled": enabled, "idleSeconds": 10, "cpuResume": 20, "cpuSuspend": 40,
            "gpuResume": 10, "gpuSuspend": 30
        }))
        .unwrap()
    };
    let windows =
        serde_json::from_value(json!([{"day":"Mon","start":"22:00","end":"23:00"}])).unwrap();
    library
        .save_background_settings(false, Some(windows), Some(usage(true)))
        .unwrap();
    let local = NaiveDate::from_ymd_opt(2026, 12, 21)
        .unwrap()
        .and_hms_opt(22, 30, 0)
        .unwrap();
    let now = Instant::now();
    let sample = UsageSample {
        idle_for: Some(Duration::from_secs(60)),
        cpu_percent: Some(0),
        gpu_percent: None,
    };
    let mut policy = library.face_policy.lock().unwrap();
    policy
        .as_mut()
        .unwrap()
        .observe(now - Duration::from_secs(4), sample);
    policy.as_mut().unwrap().observe(now, sample);
    drop(policy);

    let mut passes = 0;
    library.dispatch_background_jobs(dispatcher, &gpu.spec.operation, || local, |local, job| {
        passes += 1;
        assert!(passes <= 2);
        assert_eq!(job, gpu);
        if passes == 2 {
            let payload = serde_json::to_value(library.dispatched_job_wait()?)?;
            assert_eq!(payload, json!({"job_ids":["gpu-batch"],"reason":"load_unavailable","resource":"GPU"}));
            assert_eq!(job.attempts, 0);
            library.save_background_settings(true, None, Some(usage(false)))?;
        }
        let decision = library.face_policy.lock().unwrap().as_ref().unwrap()
            .evaluate(now, local, ComputeBackend::Gpu);
        if decision != BackgroundDecision::Allowed {
            return Ok(DispatchStep::Waiting(BatchWait::Policy(decision)));
        }
        assert_eq!(passes, 2);
        let running = library.checkpoint_background_job(&job, JobCheckpoint {
            state: JobState::Running, ..job.checkpoint
        }, &[])?;
        assert!(library.dispatched_job_wait()?.is_none());
        library.checkpoint_background_job(&running, JobCheckpoint {
            state: JobState::Completed, completed: 1, total: Some(1), ..running.checkpoint
        }, &[])?;
        wake.stop();
        Ok(DispatchStep::NextBatch)
    }).unwrap();
    drop(library);

    let reopened = Library::open(&fixture.profile).unwrap();
    assert!(matches!(
        BackgroundPolicy::from_profile(&fixture.profile).unwrap(),
        BackgroundPolicy::Hours(_)
    ));
    let mut reader = reopened.reader().unwrap();
    let done = reader.job(&gpu.spec.job_id).unwrap().unwrap();
    assert_eq!(done.checkpoint.state, JobState::Completed);
    assert_eq!(
        (
            done.attempts,
            done.checkpoint.completed,
            done.checkpoint.total
        ),
        (1, 1, Some(1))
    );
    let pending = reader.unfinished_jobs(None).unwrap();
    assert_eq!(pending.len(), 2);
    assert!(pending.contains(&witness));
    assert!(pending.contains(&faces[0]));
    assert_eq!(source_manifest(&fixture.source), before);
}

#[cfg(windows)]
#[test]
#[ignore = "requires PHOTO_FINDER_GPU_TEST_PYTHON with CUDA-enabled torch"]
fn cuda_adopts_schedule_edit_while_face_job_stays_paused() {
    use serde_json::json;
    use std::{path::PathBuf, sync::Arc, thread, time::Duration};

    let python = PathBuf::from(std::env::var_os("PHOTO_FINDER_GPU_TEST_PYTHON").unwrap());
    let fixture = Fixture::new();
    let before = source_manifest(&fixture.source);
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let (events, published) = std::sync::mpsc::channel();
    let library = Arc::new(
        Library::open_for_gallery(&fixture.profile, wake.clone(), move |job| {
            if job.spec.operation == "synthetic-cuda" {
                events.send((job.checkpoint, Instant::now())).unwrap();
            }
        })
        .unwrap(),
    );
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let faces = library.reader().unwrap().unfinished_face_jobs().unwrap();
    assert_eq!(faces.len(), 1);
    let paused = library
        .pause_face_job(&faces[0].spec.job_id)
        .unwrap()
        .unwrap();
    assert_eq!(paused.checkpoint.state, JobState::Paused);
    let usage = |enabled| {
        serde_json::from_value(json!({
            "enabled": enabled, "idleSeconds": u32::MAX, "cpuResume": 20, "cpuSuspend": 40,
            "gpuResume": 10, "gpuSuspend": 30
        }))
        .unwrap()
    };
    library
        .save_background_settings(false, None, Some(usage(true)))
        .unwrap();
    let gpu = library
        .enqueue_background_job(
            &JobSpec {
                job_id: "matrix-batch".into(),
                operation: "synthetic-cuda".into(),
                source_id: "album".into(),
                target_id: "matrix".into(),
                target_revision: 1,
                configuration: "cuda:0".into(),
            },
            &wake,
        )
        .unwrap();
    let consumer = Arc::clone(&library);
    let dispatch_started = Instant::now();
    let worker =
        thread::spawn(move || consumer.dispatch_qualification_cuda_jobs(dispatcher, &python));
    loop {
        if let Some(wait) = library.dispatched_job_wait().unwrap() {
            assert_eq!(wait.job_ids, vec![gpu.spec.job_id.clone()]);
            break;
        }
        assert!(dispatch_started.elapsed() < Duration::from_secs(30) && !worker.is_finished());
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        library
            .reader()
            .unwrap()
            .job(&gpu.spec.job_id)
            .unwrap()
            .as_ref(),
        Some(&gpu)
    );
    let search = || {
        let start = Instant::now();
        let hits = library
            .reader()
            .unwrap()
            .search_gallery("", Some("fixture"), None, NonZeroU16::MIN)
            .unwrap();
        assert_eq!(hits.entries.len(), 1);
        start.elapsed()
    };
    let waiting_search = search();
    let mut windows = Vec::new();
    for day in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] {
        windows.push(json!({"day":day,"start":"00:00","end":"12:00"}));
        windows.push(json!({"day":day,"start":"12:00","end":"00:00"}));
    }
    let open_schedule = || {
        library
            .save_background_settings(
                true,
                Some(serde_json::from_value(json!(windows)).unwrap()),
                Some(usage(false)),
            )
            .unwrap();
    };
    let allow_requested = Instant::now();
    open_schedule();
    let timeout = Duration::from_secs(30);
    let (running, admitted_at) = published.recv_timeout(timeout).unwrap();
    assert_eq!(running.state, JobState::Running);
    let next = library
        .enqueue_background_job(
            &JobSpec {
                job_id: "matrix-next".into(),
                target_id: "matrix-next".into(),
                ..gpu.spec.clone()
            },
            &wake,
        )
        .unwrap();
    let active_search = search();
    let suspend_requested = Instant::now();
    library
        .save_background_settings(false, None, Some(usage(true)))
        .unwrap();
    let policy_saved = Instant::now();
    let (done, finished_at) = published.recv_timeout(timeout).unwrap();
    assert_eq!(
        (done.state, done.completed, done.total),
        (JobState::Completed, 1, Some(1))
    );
    assert!(
        finished_at >= policy_saved,
        "policy edit must overlap the admitted batch"
    );
    loop {
        if let Some(wait) = library.dispatched_job_wait().unwrap() {
            assert_eq!(wait.job_ids, vec![next.spec.job_id.clone()]);
            break;
        }
        assert!(suspend_requested.elapsed() < timeout && !worker.is_finished());
        thread::sleep(Duration::from_millis(10));
    }
    let suspension = suspend_requested.elapsed();
    assert_eq!(
        library
            .reader()
            .unwrap()
            .job(&next.spec.job_id)
            .unwrap()
            .as_ref(),
        Some(&next)
    );
    eprintln!(
        "planned_wait_ms={} admission_after_edit_ms={} admitted_batch_ms={} suspension_observed_ms={} search_wait_ms={} search_running_ms={}",
        (allow_requested - dispatch_started).as_millis(), (admitted_at - allow_requested).as_millis(),
        (finished_at - admitted_at).as_millis(), suspension.as_millis(),
        waiting_search.as_millis(), active_search.as_millis()
    );

    if std::env::var_os("PHOTO_FINDER_OBSERVE_CUDA_RELEASE").is_some() {
        eprintln!("cuda_second_batch_waiting");
        let (send, receive) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let mut line = String::new();
            std::io::stdin().read_line(&mut line).unwrap();
            let _ = send.send(line);
        });
        assert_eq!(receive.recv_timeout(timeout).unwrap().trim(), "resume");
        eprintln!(
            "release_confirmed_after_suspend_request_ms={} after_first_checkpoint_ms={}",
            suspend_requested.elapsed().as_millis(),
            finished_at.elapsed().as_millis()
        );
    }

    // A closed window takes precedence over low usage on the next queued batch.
    use chrono::Datelike;
    let tomorrow = chrono::Local::now().weekday().succ().to_string();
    library
        .save_background_settings(
            true,
            Some(
                serde_json::from_value(json!([{
                    "day": tomorrow, "start": "12:34", "end": "12:35"
                }]))
                .unwrap(),
            ),
            Some(usage(true)),
        )
        .unwrap();
    let expected = json!({"day": tomorrow, "time": "12:34", "job_ids": [next.spec.job_id]});
    let changed = Instant::now();
    loop {
        if serde_json::to_value(library.dispatched_job_wait().unwrap()).unwrap() == expected {
            break;
        }
        assert!(changed.elapsed() < timeout && !worker.is_finished());
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        library
            .reader()
            .unwrap()
            .job(&next.spec.job_id)
            .unwrap()
            .as_ref(),
        Some(&next)
    );
    eprintln!("cuda_next_opening={expected}");

    open_schedule();
    assert_eq!(
        published.recv_timeout(timeout).unwrap().0.state,
        JobState::Running
    );
    let (resumed, _) = published.recv_timeout(timeout).unwrap();
    assert_eq!((resumed.state, resumed.completed), (JobState::Completed, 1));
    assert!(library.dispatched_job_wait().unwrap().is_none());
    wake.stop();
    worker.join().unwrap().unwrap();
    drop(library);

    let reopened = Library::open(&fixture.profile).unwrap();
    assert!(matches!(
        BackgroundPolicy::from_profile(&fixture.profile).unwrap(),
        BackgroundPolicy::Hours(_)
    ));
    let mut reader = reopened.reader().unwrap();
    let stored = reader.job(&gpu.spec.job_id).unwrap().unwrap();
    assert_eq!((stored.checkpoint, stored.attempts), (done, 1));
    let second = reader.job(&next.spec.job_id).unwrap().unwrap();
    assert_eq!((second.checkpoint, second.attempts), (resumed, 1));
    assert_eq!(reader.job(&paused.spec.job_id).unwrap(), Some(paused));
    assert_eq!(source_manifest(&fixture.source), before);
}

#[cfg(windows)]
#[test]
#[ignore = "requires PHOTO_FINDER_GPU_TEST_PYTHON with CUDA-enabled torch"]
fn cuda_rechecks_local_time_after_sleep_and_clock_rollback() {
    let python =
        std::path::PathBuf::from(std::env::var_os("PHOTO_FINDER_GPU_TEST_PYTHON").unwrap());
    let fixture = Fixture::new();
    let before = source_manifest(&fixture.source);
    let wake = BackgroundDispatcher::default().waker();
    let library = Library::open_for_gallery(&fixture.profile, wake.clone(), |_| {}).unwrap();
    library
        .import_with("album", &fixture.source, &fixture.identity, extract)
        .unwrap();
    let faces = library.reader().unwrap().unfinished_face_jobs().unwrap();
    assert_eq!(faces.len(), 1);
    let paused = library
        .pause_face_job(&faces[0].spec.job_id)
        .unwrap()
        .unwrap();
    assert_eq!(
        (paused.checkpoint.state, paused.attempts),
        (JobState::Paused, 0)
    );
    let enqueue = |id: &str, operation: &str| {
        library
            .enqueue_background_job(
                &JobSpec {
                    job_id: id.into(),
                    operation: operation.into(),
                    source_id: "album".into(),
                    target_id: id.into(),
                    target_revision: 1,
                    configuration: "qualification".into(),
                },
                &wake,
            )
            .unwrap()
    };
    let matrix = enqueue("matrix-batch", "synthetic-cuda");
    let witness = enqueue("other-batch", "synthetic-control");
    let windows = serde_json::json!([{"day":"Sun","start":"02:00","end":"02:15"}]);
    library
        .save_background_schedule(true, Some(serde_json::from_value(windows).unwrap()))
        .unwrap();
    drop(library);

    let opening = NaiveDate::from_ymd_opt(2026, 10, 25)
        .unwrap()
        .and_hms_opt(2, 0, 0)
        .unwrap();
    let after_sleep = opening + TimeDelta::minutes(59);
    let mut times = [opening - TimeDelta::milliseconds(20), after_sleep, opening].into_iter();
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let (send, events) = std::sync::mpsc::channel();
    let library = Library::open_for_gallery(&fixture.profile, wake.clone(), move |job| {
        send.send((job.spec.job_id.clone(), job.checkpoint.state, job.sequence))
            .unwrap();
    })
    .unwrap();
    let read = |job: &StoredJob| {
        library
            .reader()
            .unwrap()
            .job(&job.spec.job_id)
            .unwrap()
            .unwrap()
    };
    library
        .dispatch_qualification_cuda_jobs_at(dispatcher, &python, || {
            if let Some(local) = times.next() {
                assert_eq!(read(&matrix), matrix);
                assert_eq!(read(&witness), witness);
                assert_eq!(read(&paused), paused);
                if local == after_sleep {
                    wake.notify();
                }
                return local;
            }
            wake.stop();
            opening
        })
        .unwrap();
    let changes: Vec<_> = events.try_iter().collect();
    assert_eq!(changes.len(), 2);
    let finished = read(&matrix);
    assert_eq!(changes[0].0, matrix.spec.job_id);
    assert_eq!(changes[0].1, JobState::Running);
    assert_eq!(
        changes[1],
        (
            matrix.spec.job_id.clone(),
            JobState::Completed,
            finished.sequence
        )
    );
    assert_eq!(
        (
            finished.checkpoint.state,
            finished.checkpoint.completed,
            finished.attempts
        ),
        (JobState::Completed, 1, 1)
    );
    drop(library);

    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let library = Library::open_for_gallery(&fixture.profile, wake.clone(), |_| {
        panic!("unexpected publication after reopen")
    })
    .unwrap();
    library
        .dispatch_qualification_cuda_jobs_at(dispatcher, &python, || {
            wake.stop();
            opening
        })
        .unwrap();
    let mut reader = library.reader().unwrap();
    assert!(reader
        .next_background_job("synthetic-cuda")
        .unwrap()
        .is_none());
    for expected in [finished, paused, witness] {
        assert_eq!(reader.job(&expected.spec.job_id).unwrap(), Some(expected));
    }
    assert_eq!(source_manifest(&fixture.source), before);
}
