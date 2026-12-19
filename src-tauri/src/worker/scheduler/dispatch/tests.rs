use super::*;
use crate::background_policy::{BackgroundPolicy, ComputeBackend};
use crate::background_schedule::{WeeklySchedule, WeeklyWindow};
use crate::worker::scheduler::{Admission, BackgroundBlock, BatchOutcome, ScheduledBatch};
use chrono::{NaiveDate, TimeDelta, Weekday};
use std::cell::Cell;
use std::sync::mpsc;
use std::thread;

const LIMIT: Duration = Duration::from_secs(3);

fn opening() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 21)
        .unwrap()
        .and_hms_opt(22, 0, 0)
        .unwrap()
}

#[test]
fn deadline_reads_local_time_again_and_admits_one_cpu_batch() {
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let opening = opening();
    let delay = TimeDelta::milliseconds(25);
    let close = opening + TimeDelta::hours(1);
    let window = WeeklyWindow::new(Weekday::Mon, opening.time(), close.time()).unwrap();
    let mut policy = BackgroundPolicy::Hours(WeeklySchedule::new(vec![window]).unwrap());
    let admission = Admission::default();
    let reads = Cell::new(0);
    let mut batches = 0;
    let started = Instant::now();
    dispatcher
        .run(
            || {
                let read = reads.get();
                reads.set(read + 1);
                match read {
                    0 => opening - delay,
                    1 => opening,
                    2 => close,
                    _ => panic!("unexpected dispatch"),
                }
            },
            |local_now| {
                let outcome = admission.try_scheduled(
                    ScheduledBatch {
                        policy: &mut policy,
                        local_now,
                        backend: ComputeBackend::Cpu,
                        blocked_by: None,
                        run_now: false,
                    },
                    LIMIT,
                    |_| {
                        assert_eq!(local_now, opening);
                        assert!(started.elapsed() >= delay.to_std().unwrap());
                        batches += 1;
                        Ok(())
                    },
                )?;
                Ok::<_, crate::worker::WorkerError>(match outcome {
                    BatchOutcome::Waiting(reason) => {
                        if local_now == close {
                            wake.stop();
                        }
                        DispatchStep::Waiting(reason)
                    }
                    BatchOutcome::Finished(()) => DispatchStep::NextBatch,
                })
            },
        )
        .unwrap();
    assert_eq!(reads.get(), 3);
    assert_eq!(batches, 1);
}

#[test]
fn notifications_during_work_are_coalesced_and_stop_wakes_idle_dispatch() {
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let (observed, observations) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let task = thread::spawn(move || {
        let mut steps = 0;
        dispatcher.run(opening, |_| {
            steps += 1;
            observed.send(steps).unwrap();
            Ok::<_, ()>(match steps {
                1 => {
                    released.recv_timeout(LIMIT).unwrap();
                    DispatchStep::Waiting(BatchWait::Blocked(BackgroundBlock::ManualPause))
                }
                2 => DispatchStep::Waiting(BatchWait::Blocked(BackgroundBlock::SourceUnavailable)),
                3 => DispatchStep::Idle,
                _ => panic!("unexpected dispatch"),
            })
        })
    });
    assert_eq!(observations.recv_timeout(LIMIT), Ok(1));
    wake.notify();
    wake.notify();
    release.send(()).unwrap();
    assert_eq!(observations.recv_timeout(LIMIT), Ok(2));
    assert_eq!(
        observations.recv_timeout(Duration::from_millis(60)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    wake.notify();
    assert_eq!(observations.recv_timeout(LIMIT), Ok(3));
    wake.stop();
    assert_eq!(
        observations.recv_timeout(LIMIT),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
    task.join().unwrap().unwrap();
}

#[test]
fn stop_takes_priority_over_a_queued_wake_after_a_batch() {
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    let mut steps = 0;
    dispatcher
        .run(opening, |_| {
            steps += 1;
            wake.notify();
            wake.stop();
            Ok::<_, ()>(DispatchStep::NextBatch)
        })
        .unwrap();
    assert_eq!(steps, 1);
}

#[test]
fn rest_ignores_notifications_and_ends_on_stop() {
    let dispatcher = BackgroundDispatcher::default();
    let wake = dispatcher.waker();
    wake.notify();
    assert!(dispatcher.rest(Duration::from_millis(10)));
    wake.stop();
    let started = Instant::now();
    assert!(!dispatcher.rest(Duration::from_secs(60)));
    assert!(started.elapsed() < Duration::from_secs(5));
}
