//! Serialize one worker's inference, prioritizing interactive work at batch boundaries.
use super::{
    InferenceBatch, InferenceResults, PhotoBatch, PhotoResult, WorkerError, WorkerSession,
};
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

mod dispatch;
mod planning;
pub use dispatch::{BackgroundDispatcher, BackgroundWake, DispatchStep};
pub(crate) use planning::RestSampler;
pub use planning::{BackgroundBlock, BatchOutcome, BatchWait, ScheduledBatch};

/// Independently bound both queues so background producers cannot fill interactive capacity.
const MAX_WAITING_PER_QUEUE: usize = 64;

#[derive(Clone, Copy)]
enum Priority {
    Interactive,
    Background,
}

#[derive(Default)]
struct State {
    running: bool,
    stopped: bool,
    next_ticket: u64,
    interactive: VecDeque<u64>,
    background: VecDeque<u64>,
    rest: RestSampler,
}

impl State {
    fn queue(&mut self, priority: Priority) -> &mut VecDeque<u64> {
        match priority {
            Priority::Interactive => &mut self.interactive,
            Priority::Background => &mut self.background,
        }
    }

    fn next(&self) -> Option<&u64> {
        self.interactive.front().or_else(|| self.background.front())
    }

    fn start(&mut self) {
        self.running = true;
        self.rest = RestSampler::default();
    }
}

#[derive(Default)]
struct Admission {
    state: Mutex<State>,
    changed: Condvar,
}

struct Permit<'a>(&'a Admission);

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().running = false;
        self.0.changed.notify_all();
    }
}

impl Admission {
    fn stop(&self) {
        self.state.lock().unwrap().stopped = true;
        self.changed.notify_all();
    }

    fn acquire(&self, priority: Priority, deadline: Instant) -> Result<Permit<'_>, WorkerError> {
        let mut state = self.state.lock().unwrap();
        if state.stopped {
            return Err(WorkerError::Closed);
        }
        if state.queue(priority).len() == MAX_WAITING_PER_QUEUE {
            return Err(WorkerError::Busy);
        }
        let ticket = state.next_ticket;
        state.next_ticket = ticket.checked_add(1).ok_or(WorkerError::Busy)?;
        state.queue(priority).push_back(ticket);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if state.stopped || remaining.is_zero() {
                state.queue(priority).retain(|t| *t != ticket);
                self.changed.notify_all();
                return Err(if state.stopped {
                    WorkerError::Closed
                } else {
                    WorkerError::TimedOut
                });
            }
            if !state.running && state.next() == Some(&ticket) {
                state.queue(priority).pop_front();
                state.start();
                return Ok(Permit(self));
            }
            state = self.changed.wait_timeout(state, remaining).unwrap().0;
        }
    }

    fn run<T>(
        &self,
        priority: Priority,
        timeout: Duration,
        work: impl FnOnce(Duration) -> Result<T, WorkerError>,
    ) -> Result<T, WorkerError> {
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(WorkerError::InvalidRequest)?;
        let _permit = self.acquire(priority, deadline)?;
        self.execute(deadline, work)
    }

    fn execute<T>(
        &self,
        deadline: Instant,
        work: impl FnOnce(Duration) -> Result<T, WorkerError>,
    ) -> Result<T, WorkerError> {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(WorkerError::TimedOut);
        }
        let result = work(remaining);
        if matches!(result, Err(WorkerError::Closed | WorkerError::TimedOut)) {
            // An expired active computation can still occupy Python. Prevent a hidden
            // backlog in its pipe until the owner replaces this session.
            self.stop();
        }
        result
    }
}

/// Share one scheduler among producers (for example via Arc). It owns the session
/// so all work on that worker crosses the same admission boundary.
pub struct WorkerScheduler {
    worker: Mutex<Session>,
    admission: Admission,
}

enum Session {
    Ready(WorkerSession),
    Pending(Box<dyn FnMut(Duration) -> Result<WorkerSession, WorkerError> + Send>),
}

impl WorkerScheduler {
    pub fn new(worker: WorkerSession) -> Self {
        Self {
            worker: Mutex::new(Session::Ready(worker)),
            admission: Admission::default(),
        }
    }

    /// Open the session on the first admitted request. The factory receives
    /// the remaining execution budget, including negotiation and model loading.
    pub fn lazy(
        open: impl FnMut(Duration) -> Result<WorkerSession, WorkerError> + Send + 'static,
    ) -> Self {
        Self {
            worker: Mutex::new(Session::Pending(Box::new(open))),
            admission: Admission::default(),
        }
    }

    /// Called only with an admission permit. Startup and inference share a budget.
    fn with_worker<T>(
        &self,
        timeout: Duration,
        work: impl FnOnce(&WorkerSession, Duration) -> Result<T, WorkerError>,
    ) -> Result<T, WorkerError> {
        let started = Instant::now();
        let mut session = self.worker.lock().unwrap();
        if let Session::Pending(open) = &mut *session {
            *session = Session::Ready(open(timeout)?);
        }
        let Session::Ready(worker) = &*session else {
            unreachable!("session has been opened")
        };
        let remaining = timeout.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            return Err(WorkerError::TimedOut);
        }
        work(worker, remaining)
    }

    pub fn infer_photo_batch<'a>(
        &self,
        batch: PhotoBatch<'a>,
        timeout: Duration,
    ) -> Result<Vec<PhotoResult<'a>>, WorkerError> {
        self.admission.run(Priority::Background, timeout, |budget| {
            self.with_worker(budget, |worker, remaining| {
                worker.infer_photo_batch(batch, remaining)
            })
        })
    }

    /// Attempt one batch without queuing while the scheduling conditions are unmet.
    /// The caller can retry on its next timer or availability event.
    pub fn try_infer_scheduled<'a>(
        &self,
        batch: PhotoBatch<'a>,
        request: ScheduledBatch<'_>,
        timeout: Duration,
    ) -> Result<BatchOutcome<Vec<PhotoResult<'a>>>, WorkerError> {
        self.admission.try_scheduled(request, timeout, |budget| {
            self.with_worker(budget, |worker, remaining| {
                worker.infer_photo_batch(batch, remaining)
            })
        })
    }

    pub fn infer_interactive(
        &self,
        batch: &InferenceBatch<'_>,
        vector_dimension: Option<usize>,
        timeout: Duration,
    ) -> Result<InferenceResults, WorkerError> {
        self.admission
            .run(Priority::Interactive, timeout, |budget| {
                self.with_worker(budget, |worker, remaining| {
                    worker.infer(batch, vector_dimension, remaining)?.wait()
                })
            })
    }

    /// Reject new and waiting work immediately. The active call retains its deadline.
    pub fn stop(&self) {
        self.admission.stop();
    }
}

#[cfg(test)]
pub(super) mod tests;
