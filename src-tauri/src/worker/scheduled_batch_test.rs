#[test]
#[ignore = "recette Windows avec CPython embarqué et inference_probe.py à côté du binaire"]
fn scheduled_cpu_batches() {
    use crate::background_policy::{
        BackgroundDecision, BackgroundPolicy, ComputeBackend, LoadThresholds, LowUsage,
    };
    use crate::background_schedule::{WeeklySchedule, WeeklyWindow};
    use crate::worker::{
        photo_batches,
        recovery::{BatchRecovery, RecoveryCheckpoint, RecoveryError, RecoveryState},
        scheduler::{
            BackgroundBlock, BackgroundDispatcher, BatchOutcome, BatchWait, DispatchStep,
            ScheduledBatch, WorkerScheduler,
        },
        AnalysisSpec, PhotoInput, PhotoRevision,
    };
    use chrono::{Days, NaiveDate, TimeDelta, Weekday};
    use std::{
        collections::BTreeSet,
        num::NonZeroUsize,
        sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        },
    };

    let exe = std::env::current_exe().unwrap();
    let runtime = exe.parent().unwrap().join("worker-runtime");
    let starts = Arc::new(AtomicUsize::new(0));
    let start_count = Arc::clone(&starts);
    let scheduler = WorkerScheduler::lazy(move |budget| {
        start_count.fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        let child = launch(&runtime, "-I -B -S -u inference_probe.py").unwrap();
        let worker = connect_with_preview(child, Vec::new(), budget.saturating_sub(started.elapsed()))?;
        assert_eq!(worker.capabilities().devices, ["cpu"]);
        Ok(worker)
    });
    let spec = AnalysisSpec {
        kind: "synthetic",
        model: "synthetic",
        model_version: "v1",
        vector_dimension: Some(2),
    };
    const fn photo(id: &'static str) -> PhotoInput<'static> {
        PhotoInput {
            revision: PhotoRevision {
                photo_id: id,
                file_id: id,
                content_id: id,
                file_revision: 1,
            },
            input_ref: "sequence",
        }
    }
    static PHOTOS: [PhotoInput<'static>; 2] = [photo("first"), photo("second")];
    let mut jobs = photo_batches(&PHOTOS, spec, NonZeroUsize::MIN)
        .unwrap()
        .map(BatchRecovery::new);
    let mut first = jobs.next().unwrap();
    let mut second = jobs.next().unwrap();

    let monday = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
    let time = |hour, minute| monday.and_hms_opt(hour, minute, 0).unwrap();
    let close = time(7, 0) + Days::new(1);
    let mut policy = BackgroundPolicy::Hours(
        WeeklySchedule::new(vec![WeeklyWindow::new(
            Weekday::Mon,
            time(22, 0).time(),
            close.time(),
        )
        .unwrap()])
        .unwrap(),
    );
    let timeout = Duration::from_secs(5);
    let mut attempt = |job: &mut BatchRecovery<'static>,
                       local_now,
                       blocked_by,
                       run_now,
                       checkpoint: &mut dyn FnMut(&RecoveryCheckpoint<'static>) -> Result<(), &'static str>| {
        job.process_scheduled(
            &scheduler,
            ScheduledBatch {
                policy: &mut policy,
                local_now,
                backend: ComputeBackend::Cpu,
                blocked_by,
                run_now,
            },
            timeout,
            checkpoint,
        )
    };

    let mut published = BTreeSet::new();
    let mut publish = |expected_id, expected_call, stage: &RecoveryCheckpoint<'_>| {
        let [result] = stage.finished.as_slice() else {
            panic!("expected exactly one result");
        };
        assert_eq!(result.revision.photo_id, expected_id);
        assert_eq!(result.output.as_ref().unwrap()["vector"][1], expected_call);
        assert!(published.insert(result.revision.photo_id.to_owned()));
        Ok(())
    };
    let mut early = |_: &RecoveryCheckpoint<'static>| panic!("unexpected checkpoint");
    let mut fail = |_: &RecoveryCheckpoint<'_>| Err("checkpoint rolled back");
    let mut publish_first = |stage: &RecoveryCheckpoint<'_>| publish("first", 1, stage);
    let outside = BatchOutcome::Waiting(BatchWait::Policy(BackgroundDecision::WaitUntil {
        day: Weekday::Mon,
        time: time(22, 0).time(),
    }));

    assert_eq!(
        attempt(&mut first, time(21, 59), None, false, &mut early).unwrap(),
        outside
    );
    let pause = Some(BackgroundBlock::ManualPause);
    assert_eq!(
        attempt(&mut first, time(22, 0), pause, true, &mut early).unwrap(),
        BatchOutcome::Waiting(BatchWait::Blocked(BackgroundBlock::ManualPause))
    );
    assert_eq!(starts.load(Ordering::Relaxed), 0);
    assert!(matches!(
        attempt(&mut first, time(22, 0), None, false, &mut fail),
        Err(RecoveryError::Checkpoint("checkpoint rolled back"))
    ));
    assert_eq!(starts.load(Ordering::Relaxed), 1);
    assert_eq!(
        attempt(&mut second, time(22, 0), pause, true, &mut early).unwrap(),
        BatchOutcome::Waiting(BatchWait::Blocked(BackgroundBlock::ManualPause))
    );
    assert_eq!(
        attempt(&mut first, close, pause, false, &mut publish_first).unwrap(),
        BatchOutcome::Finished(RecoveryState::Complete)
    );
    assert_eq!(
        attempt(&mut second, close, None, false, &mut early).unwrap(),
        outside
    );

    let thresholds = LoadThresholds::new(20, 40).unwrap();
    let mut low_usage = BackgroundPolicy::LowUsage(
        LowUsage::new(timeout, timeout, timeout, thresholds, thresholds).unwrap(),
    );
    let mut observe_cpu = || {
        second
            .process_scheduled(
                &scheduler,
                ScheduledBatch {
                    policy: &mut low_usage,
                    local_now: close,
                    backend: ComputeBackend::Cpu,
                    blocked_by: None,
                    run_now: false,
                },
                timeout,
                early,
            )
            .unwrap()
    };
    let BatchOutcome::Waiting(BatchWait::Sampling(rest)) = observe_cpu() else {
        panic!("Windows CPU counters need a rest interval")
    };
    assert_eq!(BatchWait::Sampling(rest).retry_after(close), Some(rest));
    std::thread::sleep(rest);
    assert!(matches!(
        observe_cpu(),
        BatchOutcome::Waiting(BatchWait::Policy(BackgroundDecision::WaitForLowUsage(_)))
    ));

    let mut publish_second = |stage: &RecoveryCheckpoint<'_>| publish("second", 2, stage);
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let next_opening = time(22, 0) + Days::new(7);
    let mut readings = [next_opening - TimeDelta::milliseconds(25), next_opening].into_iter();
    dispatcher
        .run(
            || readings.next().expect("only the opening needs a retry"),
            |now| {
                Ok::<_, RecoveryError<&'static str>>(match attempt(
                    &mut second,
                    now,
                    None,
                    false,
                    &mut publish_second,
                )? {
                    BatchOutcome::Waiting(reason) => DispatchStep::Waiting(reason),
                    BatchOutcome::Finished(RecoveryState::Complete) => {
                        assert_eq!(now, next_opening);
                        wake.stop();
                        DispatchStep::Idle
                    }
                    outcome => panic!("expected completion, got {outcome:?}"),
                })
            },
        )
        .unwrap();
    assert_eq!(readings.len(), 0);
    assert_eq!(
        attempt(&mut second, time(22, 0), None, false, &mut early).unwrap(),
        BatchOutcome::Finished(RecoveryState::Complete)
    );
    assert_eq!(published.len(), 2);
    assert_eq!(starts.load(Ordering::Relaxed), 1);
}
