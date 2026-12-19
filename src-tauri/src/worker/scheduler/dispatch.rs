use super::BatchWait;
use chrono::NaiveDateTime;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DispatchStep {
    NextBatch,
    Waiting(BatchWait),
    Idle,
}

#[derive(Default)]
struct State {
    notified: bool,
    stopped: bool,
}

#[derive(Default)]
struct Signal {
    state: Mutex<State>,
    changed: Condvar,
}

/// A producer updates its state before waking the dispatcher. Several updates
/// can share a wake because the dispatcher reads the current state at each step.
#[derive(Clone)]
pub struct BackgroundWake(Arc<Signal>);

impl BackgroundWake {
    pub fn is_stopped(&self) -> bool {
        self.0.state.lock().unwrap().stopped
    }

    pub fn notify(&self) {
        self.0.state.lock().unwrap().notified = true;
        self.0.changed.notify_one();
    }

    /// Finish the current step, then leave the loop without starting another lot.
    pub fn stop(&self) {
        self.0.state.lock().unwrap().stopped = true;
        self.0.changed.notify_one();
    }
}

/// Owns the wait loop for a single background consumer. The owner supplies a
/// fresh local clock reading and performs at most one bounded batch per step.
#[derive(Clone, Default)]
pub struct BackgroundDispatcher(Arc<Signal>);

impl BackgroundDispatcher {
    pub fn waker(&self) -> BackgroundWake {
        BackgroundWake(Arc::clone(&self.0))
    }

    pub fn run<E>(
        self,
        mut local_now: impl FnMut() -> NaiveDateTime,
        mut step: impl FnMut(NaiveDateTime) -> Result<DispatchStep, E>,
    ) -> Result<(), E> {
        let mut delay = Some(Duration::ZERO);
        while self.wait(delay) {
            let started = Instant::now();
            let now = local_now();
            delay = match step(now)? {
                DispatchStep::NextBatch => Some(Duration::ZERO),
                DispatchStep::Waiting(reason) => reason
                    .retry_after(now)
                    .map(|delay| delay.saturating_sub(started.elapsed())),
                DispatchStep::Idle => None,
            };
        }
        Ok(())
    }

    /// Waits for `delay` without reacting to notifications. Returns false once stopped.
    pub fn rest(&self, delay: Duration) -> bool {
        let state = self.0.state.lock().unwrap();
        let (state, _) = self
            .0
            .changed
            .wait_timeout_while(state, delay, |state| !state.stopped)
            .unwrap();
        !state.stopped
    }

    fn wait(&self, delay: Option<Duration>) -> bool {
        let state = self.0.state.lock().unwrap();
        let keep_waiting = |state: &mut State| !state.notified && !state.stopped;
        let mut state = match delay {
            Some(delay) if delay.is_zero() => state,
            Some(delay) => {
                self.0
                    .changed
                    .wait_timeout_while(state, delay, keep_waiting)
                    .unwrap()
                    .0
            }
            None => self.0.changed.wait_while(state, keep_waiting).unwrap(),
        };
        state.notified = false;
        !state.stopped
    }
}

#[cfg(test)]
mod tests;
