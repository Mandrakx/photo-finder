use super::{Admission, Permit, WorkerError};
use crate::background_policy::{BackgroundDecision, BackgroundPolicy, ComputeBackend, UsageSample};
use chrono::{Datelike, Days, NaiveDateTime};
use std::time::{Duration, Instant};

/// A stop condition supplied by the dispatcher for this job.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BackgroundBlock {
    ManualPause,
    ResourcesUnavailable,
    SourceUnavailable,
}

pub struct ScheduledBatch<'a> {
    pub policy: &'a mut BackgroundPolicy,
    pub local_now: NaiveDateTime,
    pub backend: ComputeBackend,
    pub blocked_by: Option<BackgroundBlock>,
    pub run_now: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BatchWait {
    Blocked(BackgroundBlock),
    WorkerBusy,
    Sampling(Duration),
    Policy(BackgroundDecision),
}

#[derive(Debug, Eq, PartialEq)]
pub enum BatchOutcome<T> {
    Finished(T),
    Waiting(BatchWait),
}

const REST_INTERVAL: Duration = Duration::from_millis(250);
const CLOCK_RECHECK: Duration = Duration::from_secs(60);

impl BatchWait {
    /// Delay until the next attempt in the absence of an external event. Use
    /// the same wall-clock reading as for admission, and read it again on wake.
    /// A blocked job is reconsidered on an event that can change its blocker.
    pub fn retry_after(self, local_now: NaiveDateTime) -> Option<Duration> {
        match self {
            Self::Blocked(_) => None,
            Self::Sampling(remaining) => Some(remaining),
            Self::WorkerBusy | Self::Policy(BackgroundDecision::WaitForLowUsage(_)) => {
                Some(REST_INTERVAL)
            }
            Self::Policy(BackgroundDecision::WaitUntil { day, time }) => {
                let today = local_now.weekday().num_days_from_monday();
                let mut days = (7 + day.num_days_from_monday() - today) % 7;
                if days == 0 && time < local_now.time() {
                    days = 7;
                }
                let until_start = local_now
                    .date()
                    .checked_add_days(Days::new(u64::from(days)))
                    .and_then(|date| (date.and_time(time) - local_now).to_std().ok());
                Some(until_start.unwrap_or(CLOCK_RECHECK).min(CLOCK_RECHECK))
            }
            Self::Policy(BackgroundDecision::Allowed) => None,
        }
    }
}

/// Discarded whenever any work starts on this scheduler, including interactive work.
#[derive(Default)]
pub(crate) struct RestSampler(Option<RestWindow>);

struct RestWindow {
    started: Instant,
    #[cfg(windows)]
    counters: crate::background_usage::WindowsRestUsage,
}

impl RestSampler {
    pub(crate) fn wait_for_cpu(
        &mut self,
        policy: &mut BackgroundPolicy,
        local_now: NaiveDateTime,
    ) -> Option<BatchWait> {
        self.wait_for_backend(policy, local_now, ComputeBackend::Cpu)
    }

    pub(crate) fn wait_for_backend(
        &mut self,
        policy: &mut BackgroundPolicy,
        local_now: NaiveDateTime,
        backend: ComputeBackend,
    ) -> Option<BatchWait> {
        ScheduledBatch {
            policy,
            local_now,
            backend,
            blocked_by: None,
            run_now: false,
        }
        .wait(self, |rest, now| rest.observe(now, backend))
    }

    fn observe(&mut self, now: Instant, backend: ComputeBackend) -> Result<UsageSample, Duration> {
        let Some(window) = self.0.as_mut() else {
            self.0 = Some(RestWindow {
                started: now,
                #[cfg(windows)]
                counters: crate::background_usage::WindowsRestUsage::begin(),
            });
            return Err(REST_INTERVAL);
        };
        let remaining = REST_INTERVAL.saturating_sub(now.duration_since(window.started));
        if !remaining.is_zero() {
            return Err(remaining);
        }
        window.started = now;

        #[cfg(windows)]
        return Ok(window.counters.sample_for(backend));
        #[cfg(not(windows))]
        Ok(UsageSample {
            idle_for: None,
            cpu_percent: None,
            gpu_percent: None,
        })
    }
}

impl Admission {
    pub(super) fn try_scheduled<T>(
        &self,
        request: ScheduledBatch<'_>,
        timeout: Duration,
        work: impl FnOnce(Duration) -> Result<T, WorkerError>,
    ) -> Result<BatchOutcome<T>, WorkerError> {
        let backend = request.backend;
        self.try_scheduled_with(
            request,
            timeout,
            |rest, now| rest.observe(now, backend),
            work,
        )
    }

    fn try_scheduled_with<T>(
        &self,
        request: ScheduledBatch<'_>,
        timeout: Duration,
        observe: impl FnOnce(&mut RestSampler, Instant) -> Result<UsageSample, Duration>,
        work: impl FnOnce(Duration) -> Result<T, WorkerError>,
    ) -> Result<BatchOutcome<T>, WorkerError> {
        let mut state = self.state.lock().unwrap();
        if state.stopped {
            return Err(WorkerError::Closed);
        }
        if let Some(reason) = request.blocked_by {
            return Ok(BatchOutcome::Waiting(BatchWait::Blocked(reason)));
        }
        if state.running || state.next().is_some() {
            return Ok(BatchOutcome::Waiting(BatchWait::WorkerBusy));
        }
        if let Some(wait) = request.wait(&mut state.rest, observe) {
            return Ok(BatchOutcome::Waiting(wait));
        }
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(WorkerError::InvalidRequest)?;
        if timeout.is_zero() {
            return Err(WorkerError::TimedOut);
        }
        state.start();
        drop(state);
        let _permit = Permit(self);
        self.execute(deadline, work).map(BatchOutcome::Finished)
    }
}

impl ScheduledBatch<'_> {
    fn wait(
        self,
        rest: &mut RestSampler,
        observe: impl FnOnce(&mut RestSampler, Instant) -> Result<UsageSample, Duration>,
    ) -> Option<BatchWait> {
        if self.run_now {
            return None;
        }
        let now = Instant::now();
        let mut sampling = None;
        if self.policy.requires_usage() {
            match observe(rest, now) {
                Ok(sample) => self.policy.observe(now, sample),
                Err(remaining) => sampling = Some(remaining),
            }
        }
        let decision = self.policy.evaluate(now, self.local_now, self.backend);
        if matches!(decision, BackgroundDecision::WaitUntil { .. }) {
            return Some(BatchWait::Policy(decision));
        }
        if let Some(remaining) = sampling {
            return Some(BatchWait::Sampling(remaining));
        }
        match decision {
            BackgroundDecision::Allowed => None,
            decision => Some(BatchWait::Policy(decision)),
        }
    }
}

#[cfg(test)]
mod tests;
