use super::*;
use crate::background_policy::{LoadThresholds, LowUsage, LowUsageWait};
use crate::background_schedule::{WeeklySchedule, WeeklyWindow};
use crate::worker::scheduler::Priority;
use chrono::{NaiveDate, Weekday};

const TIMEOUT: Duration = Duration::from_secs(2);

fn monday(hour: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 21)
        .unwrap()
        .and_hms_opt(hour, 0, 0)
        .unwrap()
}

fn request(policy: &mut BackgroundPolicy, hour: u32) -> ScheduledBatch<'_> {
    ScheduledBatch {
        policy,
        local_now: monday(hour),
        backend: ComputeBackend::Cpu,
        blocked_by: None,
        run_now: false,
    }
}

fn hours() -> WeeklySchedule {
    WeeklySchedule::new(vec![WeeklyWindow::new(
        Weekday::Mon,
        monday(22).time(),
        monday(7).time(),
    )
    .unwrap()])
    .unwrap()
}

#[test]
fn retry_delay_tracks_the_next_local_opening_and_rechecks_clock_changes() {
    let opening = monday(22);
    let wait = BatchWait::Policy(BackgroundDecision::WaitUntil {
        day: Weekday::Mon,
        time: opening.time(),
    });
    let last_half_second = chrono::TimeDelta::milliseconds(500);
    assert_eq!(
        wait.retry_after(opening - last_half_second),
        Some(Duration::from_millis(500))
    );
    assert_eq!(wait.retry_after(opening), Some(Duration::ZERO));
    assert_eq!(
        wait.retry_after(opening + last_half_second),
        Some(CLOCK_RECHECK)
    );
    assert_eq!(
        wait.retry_after(opening - Days::new(1)),
        Some(CLOCK_RECHECK)
    );
}

#[test]
fn retry_delay_distinguishes_events_from_sampling_and_worker_availability() {
    let now = monday(22);
    for reason in [
        BackgroundBlock::ManualPause,
        BackgroundBlock::SourceUnavailable,
        BackgroundBlock::ResourcesUnavailable,
    ] {
        assert_eq!(BatchWait::Blocked(reason).retry_after(now), None);
    }
    let rest = Duration::from_millis(42);
    assert_eq!(BatchWait::Sampling(rest).retry_after(now), Some(rest));
    assert_eq!(BatchWait::WorkerBusy.retry_after(now), Some(REST_INTERVAL));
    let load = BatchWait::Policy(BackgroundDecision::WaitForLowUsage(
        LowUsageWait::LoadTooHighOrNotYetStable(ComputeBackend::Cpu),
    ));
    assert_eq!(load.retry_after(now), Some(REST_INTERVAL));
}

#[test]
fn scheduled_cpu_batches_recheck_the_calendar_and_leave_interactive_work_available() {
    let admission = Admission::default();
    let mut policy = BackgroundPolicy::Hours(hours());
    let expected = BatchWait::Policy(BackgroundDecision::WaitUntil {
        day: Weekday::Mon,
        time: monday(22).time(),
    });
    fn no_work(_: Duration) -> Result<u8, WorkerError> {
        panic!("no CPU batch is admissible")
    }
    assert_eq!(
        admission.try_scheduled(request(&mut policy, 21), TIMEOUT, no_work),
        Ok(BatchOutcome::Waiting(expected))
    );
    assert_eq!(
        admission.run(Priority::Interactive, TIMEOUT, |_| Ok(42)),
        Ok(42)
    );
    assert_eq!(
        admission.try_scheduled(request(&mut policy, 22), TIMEOUT, |_| Ok(1)),
        Ok(BatchOutcome::Finished(1))
    );
    assert_eq!(
        admission.try_scheduled(
            ScheduledBatch {
                local_now: monday(7) + chrono::Days::new(1),
                ..request(&mut policy, 7)
            },
            TIMEOUT,
            no_work,
        ),
        Ok(BatchOutcome::Waiting(expected))
    );
}

#[test]
fn blocking_conditions_precede_an_override_and_a_running_batch_retains_its_permit() {
    let admission = Admission::default();
    let mut policy = BackgroundPolicy::Hours(hours());
    for reason in [
        BackgroundBlock::ManualPause,
        BackgroundBlock::ResourcesUnavailable,
        BackgroundBlock::SourceUnavailable,
    ] {
        let request = ScheduledBatch {
            run_now: true,
            blocked_by: Some(reason),
            ..request(&mut policy, 21)
        };
        assert_eq!(
            admission.try_scheduled(request, TIMEOUT, |_| panic!("blocked")),
            Ok(BatchOutcome::<()>::Waiting(BatchWait::Blocked(reason)))
        );
    }
    let override_request = ScheduledBatch {
        run_now: true,
        ..request(&mut policy, 21)
    };
    assert_eq!(
        admission.try_scheduled(override_request, TIMEOUT, |_| {
            let mut other = BackgroundPolicy::Disabled;
            assert_eq!(
                admission.try_scheduled(request(&mut other, 21), TIMEOUT, |_| panic!("running")),
                Ok(BatchOutcome::<()>::Waiting(BatchWait::WorkerBusy))
            );
            Ok(1)
        }),
        Ok(BatchOutcome::Finished(1))
    );
    assert!(matches!(
        admission.try_scheduled(request(&mut policy, 21), TIMEOUT, |_| panic!("no override")),
        Ok(BatchOutcome::<()>::Waiting(BatchWait::Policy(
            BackgroundDecision::WaitUntil { .. }
        )))
    ));
}

#[test]
fn a_cpu_batch_requires_a_fresh_rest_sample_after_interactive_or_background_work() {
    let admission = Admission::default();
    let thresholds = LoadThresholds::new(20, 40).unwrap();
    let mut policy = BackgroundPolicy::LowUsage(
        LowUsage::new(TIMEOUT, TIMEOUT, TIMEOUT, thresholds, thresholds).unwrap(),
    );
    let probe = |rest: &mut RestSampler, now| {
        assert!(rest.0.is_none());
        assert_eq!(
            rest.observe(now, ComputeBackend::Cpu).unwrap_err(),
            REST_INTERVAL
        );
        Err(REST_INTERVAL)
    };
    for priority in [Priority::Interactive, Priority::Background] {
        assert_eq!(
            admission.try_scheduled_with(request(&mut policy, 22), TIMEOUT, probe, |_| {
                panic!("still sampling")
            }),
            Ok(BatchOutcome::<()>::Waiting(BatchWait::Sampling(
                REST_INTERVAL
            )))
        );
        let active = |rest: &mut RestSampler, _| {
            assert!(rest.0.is_some());
            Ok(UsageSample {
                idle_for: Some(Duration::ZERO),
                cpu_percent: Some(0),
                gpu_percent: None,
            })
        };
        assert_eq!(
            admission.try_scheduled_with(request(&mut policy, 22), TIMEOUT, active, |_| {
                panic!("session active")
            }),
            Ok(BatchOutcome::<()>::Waiting(BatchWait::Policy(
                BackgroundDecision::WaitForLowUsage(LowUsageWait::UserActivity)
            )))
        );
        assert_eq!(admission.run(priority, TIMEOUT, |_| Ok(())), Ok(()));
    }
}

#[test]
fn missing_gpu_measurement_defers_the_batch_until_hours_mode_is_selected() {
    let admission = Admission::default();
    let thresholds = LoadThresholds::new(25, 75).unwrap();
    let quiet = Duration::from_secs(1);
    let mut policy = BackgroundPolicy::LowUsage(
        LowUsage::new(
            quiet,
            quiet,
            Duration::from_secs(60),
            thresholds,
            thresholds,
        )
        .unwrap(),
    );
    let idle = UsageSample {
        idle_for: Some(Duration::from_secs(120)),
        cpu_percent: Some(0),
        gpu_percent: Some(0),
    };
    let now = Instant::now();
    policy.observe(now - quiet, idle);
    policy.observe(now, idle);
    assert_eq!(
        policy.evaluate(now, monday(22), ComputeBackend::Gpu),
        BackgroundDecision::Allowed
    );

    for _ in 0..2 {
        let batch = ScheduledBatch {
            backend: ComputeBackend::Gpu,
            ..request(&mut policy, 22)
        };
        let outcome = admission.try_scheduled_with(
            batch,
            TIMEOUT,
            |_, _| {
                Ok(UsageSample {
                    gpu_percent: None,
                    ..idle
                })
            },
            |_| panic!("GPU measurement is missing"),
        );
        assert_eq!(
            outcome,
            Ok(BatchOutcome::<()>::Waiting(BatchWait::Policy(
                BackgroundDecision::WaitForLowUsage(LowUsageWait::LoadUnavailable(
                    ComputeBackend::Gpu
                ))
            )))
        );
    }

    let mut policy = BackgroundPolicy::Hours(hours());
    let batch = ScheduledBatch {
        backend: ComputeBackend::Gpu,
        ..request(&mut policy, 22)
    };
    assert_eq!(
        admission.try_scheduled_with(
            batch,
            TIMEOUT,
            |_, _| panic!("hours mode must not require telemetry"),
            |_| Ok(42),
        ),
        Ok(BatchOutcome::Finished(42))
    );
}

#[cfg(windows)]
#[test]
#[ignore = "requires qualify-gpu-usage.py --admission-test on the RTX 3090"]
fn gpu_batch_waits_for_external_load_then_runs_at_rest() {
    let profile =
        std::path::PathBuf::from(std::env::var_os("PHOTO_FINDER_GPU_TEST_PROFILE").unwrap());
    let mut policy = BackgroundPolicy::from_profile(&profile).unwrap();
    let admission = Admission::default();
    let start = Instant::now();
    let mut gpu_waits = 0;
    loop {
        assert!(
            start.elapsed() < Duration::from_secs(40),
            "GPU admission timed out"
        );
        let batch = ScheduledBatch {
            backend: ComputeBackend::Gpu,
            ..request(&mut policy, 22)
        };
        let outcome = admission
            .try_scheduled(batch, TIMEOUT, |_| {
                assert!(
                    profile.join("load-stopped").is_file(),
                    "admitted under load"
                );
                Ok(())
            })
            .unwrap();
        match outcome {
            BatchOutcome::Finished(()) => {
                assert!(gpu_waits >= 5);
                println!("GPU batch admitted after load stopped; {gpu_waits} waits under load");
                return;
            }
            BatchOutcome::Waiting(wait) => {
                if !profile.join("load-stopped").exists()
                    && matches!(
                        wait,
                        BatchWait::Policy(BackgroundDecision::WaitForLowUsage(
                            LowUsageWait::LoadTooHighOrNotYetStable(ComputeBackend::Gpu)
                        ))
                    )
                {
                    gpu_waits += 1;
                    if gpu_waits == 5 {
                        std::fs::write(profile.join("observed-wait"), []).unwrap();
                    }
                }
                std::thread::sleep(wait.retry_after(monday(22)).unwrap());
            }
        }
    }
}
