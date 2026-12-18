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
        assert_eq!(rest.observe(now).unwrap_err(), REST_INTERVAL);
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
