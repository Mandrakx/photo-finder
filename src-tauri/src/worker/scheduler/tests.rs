use super::*;
use std::sync::mpsc;
use std::thread;

const LIMIT: Duration = Duration::from_secs(5);

// The tests release the active permit only after all designated producers have
// actually registered. Thread launch order alone is not an admission guarantee.
fn wait_for_queue(admission: &Admission, interactive: usize, background: usize) {
    let deadline = Instant::now() + LIMIT;
    loop {
        {
            let state = admission.state.lock().unwrap();
            if state.interactive.len() == interactive && state.background.len() == background {
                return;
            }
        }
        assert!(
            Instant::now() < deadline,
            "producers did not reach admission"
        );
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn interactive_producers_pass_waiting_batches_in_fifo_order_then_background_resumes() {
    let admission = Admission::default();
    let (events, order) = mpsc::channel();
    let (finish, release) = mpsc::channel();
    thread::scope(|scope| {
        let gate = &admission;
        let output = &events;
        let first = scope.spawn(move || {
            gate.run(Priority::Background, LIMIT, |_| {
                output.send("batch-1").unwrap();
                release.recv_timeout(LIMIT).unwrap();
                Ok(())
            })
        });
        assert_eq!(order.recv_timeout(LIMIT).unwrap(), "batch-1");
        let run = |priority, label| {
            admission.run(priority, LIMIT, |_| {
                events.send(label).unwrap();
                Ok(())
            })
        };
        let b2 = scope.spawn(move || run(Priority::Background, "batch-2"));
        wait_for_queue(&admission, 0, 1);
        let b3 = scope.spawn(move || run(Priority::Background, "batch-3"));
        wait_for_queue(&admission, 0, 2);
        let q1 = scope.spawn(move || run(Priority::Interactive, "query-1"));
        wait_for_queue(&admission, 1, 2);
        let q2 = scope.spawn(move || run(Priority::Interactive, "query-2"));
        wait_for_queue(&admission, 2, 2);
        finish.send(()).unwrap();
        for job in [first, b2, b3, q1, q2] {
            job.join().unwrap().unwrap();
        }
        assert_eq!(
            order.try_iter().collect::<Vec<_>>(),
            ["query-1", "query-2", "batch-2", "batch-3"]
        );
    });
}

#[test]
fn stop_wakes_both_queues_and_prevents_further_work() {
    let admission = Admission::default();
    let active = admission
        .acquire(Priority::Background, Instant::now() + LIMIT)
        .unwrap();
    thread::scope(|scope| {
        let queued = |priority| {
            admission.run(priority, LIMIT, |_| -> Result<(), WorkerError> {
                panic!("stopped job ran")
            })
        };
        let q = scope.spawn(move || queued(Priority::Interactive));
        let b = scope.spawn(move || queued(Priority::Background));
        wait_for_queue(&admission, 1, 1);
        admission.stop();
        assert_eq!(q.join().unwrap(), Err(WorkerError::Closed));
        assert_eq!(b.join().unwrap(), Err(WorkerError::Closed));
    });
    drop(active);
    assert_eq!(
        admission.run(Priority::Interactive, LIMIT, |_| Ok(())),
        Err(WorkerError::Closed)
    );
}

#[test]
fn a_queue_timeout_or_invalid_request_does_not_consume_the_next_turn() {
    let admission = Admission::default();
    let active = admission
        .acquire(Priority::Background, Instant::now() + LIMIT)
        .unwrap();
    let expired = admission.run(
        Priority::Interactive,
        Duration::from_millis(10),
        |_| -> Result<(), WorkerError> { panic!("expired job ran") },
    );
    assert_eq!(expired, Err(WorkerError::TimedOut));
    wait_for_queue(&admission, 0, 0);
    drop(active);
    let invalid = admission.run(Priority::Interactive, LIMIT, |_| {
        Err::<(), _>(WorkerError::InvalidRequest)
    });
    assert_eq!(invalid, Err(WorkerError::InvalidRequest));
    assert_eq!(
        admission.run(Priority::Background, LIMIT, |remaining| Ok(
            remaining <= LIMIT
        )),
        Ok(true)
    );
}

#[test]
fn failed_transport_or_expired_active_work_prevents_further_dispatch() {
    for error in [WorkerError::TimedOut, WorkerError::Closed] {
        let admission = Admission::default();
        assert!(admission
            .run(Priority::Background, LIMIT, |_| Err::<(), _>(error))
            .is_err());
        assert_eq!(
            admission.run(Priority::Interactive, LIMIT, |_| Ok(())),
            Err(WorkerError::Closed)
        );
    }
}

// Called by the deployed Windows LPAC qualification with its synthetic backend.
// Its monotonically increasing counter observes Python execution, independent
// of the order in which the caller threads wake up after receiving a response.
#[cfg(windows)]
pub(in crate::worker) fn confined_order(
    worker: WorkerSession,
    photo: crate::worker::PhotoInput<'_>,
    spec: crate::worker::AnalysisSpec<'_>,
) {
    use crate::worker::{photo_batches, InferenceInput, InferenceItem, PhotoInput};
    use std::num::NonZeroUsize;

    let scheduler = WorkerScheduler::new(worker);
    let inputs = [PhotoInput {
        input_ref: "sequence",
        ..photo
    }];
    let batch = photo_batches(&inputs, spec, NonZeroUsize::MIN)
        .unwrap()
        .next()
        .unwrap();
    let items = [InferenceItem {
        item_id: "query",
        input: InferenceInput::Text("sequence"),
    }];
    let query = InferenceBatch {
        model: spec.model,
        model_version: spec.model_version,
        items: &items,
    };
    let active = scheduler
        .admission
        .acquire(Priority::Background, Instant::now() + LIMIT)
        .unwrap();
    thread::scope(|scope| {
        let background = scope.spawn(|| scheduler.infer_photo_batch(batch, LIMIT));
        wait_for_queue(&scheduler.admission, 0, 1);
        let interactive = scope.spawn(|| scheduler.infer_interactive(&query, Some(2), LIMIT));
        wait_for_queue(&scheduler.admission, 1, 1);
        let first = scheduler
            .with_worker(LIMIT, |worker, remaining| {
                worker.infer_photo_batch(batch, remaining)
            })
            .unwrap();
        drop(active);
        let query = interactive.join().unwrap().unwrap();
        let resumed = background.join().unwrap().unwrap();
        let order = first[0].output.as_ref().unwrap()["vector"][1]
            .as_u64()
            .unwrap();
        assert_eq!(query["query"].as_ref().unwrap()["vector"][1], order + 1);
        assert_eq!(resumed[0].output.as_ref().unwrap()["vector"][1], order + 2);
        assert_eq!(resumed[0].revision, photo.revision);
    });
    scheduler.stop();
}
