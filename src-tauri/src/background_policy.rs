//! Admission policy for heavy background batches, evaluated independently of I/O.

use std::time::{Duration, Instant};

use chrono::{NaiveDateTime, NaiveTime, Weekday};

use crate::background_schedule::{ScheduleDecision, WeeklySchedule};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputeBackend {
    Cpu,
    Gpu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundDecision {
    Allowed,
    WaitUntil { day: Weekday, time: NaiveTime },
    WaitForLowUsage(LowUsageWait),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LowUsageWait {
    UserActivity,
    ActivityUnavailable,
    LoadUnavailable(ComputeBackend),
    LoadTooHighOrNotYetStable(ComputeBackend),
}

pub enum BackgroundPolicy {
    Disabled,
    Hours(WeeklySchedule),
    LowUsage(LowUsage),
    HoursAndLowUsage(WeeklySchedule, LowUsage),
}

impl BackgroundPolicy {
    pub(crate) fn from_profile(profile: &std::path::Path) -> std::io::Result<Self> {
        use serde::Deserialize;
        use std::{fs, io};

        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Settings {
            version: u32,
            background_schedule: Option<ScheduleSettings>,
        }
        #[derive(Deserialize)]
        struct ScheduleSettings {
            enabled: bool,
            windows: Vec<Window>,
        }
        #[derive(Deserialize)]
        struct Window {
            day: String,
            start: String,
            end: String,
        }

        let bytes = match fs::read(profile.join("config/settings.json")) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::Disabled),
            Err(error) => return Err(error),
        };
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Planification invalide.");
        let settings: Settings = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        if settings.version != 1 {
            return Err(invalid());
        }
        let Some(schedule) = settings.background_schedule.filter(|s| s.enabled) else {
            return Ok(Self::Disabled);
        };
        let mut windows = Vec::new();
        for window in schedule.windows {
            let time =
                |value: &str| NaiveTime::parse_from_str(value, "%H:%M").map_err(|_| invalid());
            windows.push(
                crate::background_schedule::WeeklyWindow::new(
                    window.day.parse().map_err(|_| invalid())?,
                    time(&window.start)?,
                    time(&window.end)?,
                )
                .map_err(|_| invalid())?,
            );
        }
        Ok(Self::Hours(
            WeeklySchedule::new(windows).map_err(|_| invalid())?,
        ))
    }

    pub(crate) fn requires_usage(&self) -> bool {
        matches!(self, Self::LowUsage(_) | Self::HoursAndLowUsage(_, _))
    }

    /// Supply each fresh observation once, even while the calendar is closed.
    pub fn observe(&mut self, now: Instant, sample: UsageSample) {
        match self {
            Self::LowUsage(usage) | Self::HoursAndLowUsage(_, usage) => usage.observe(now, sample),
            Self::Disabled | Self::Hours(_) => {}
        }
    }

    /// Evaluate immediately before a batch. A GPU batch also needs a free CPU.
    pub fn evaluate(
        &self,
        now: Instant,
        local_now: NaiveDateTime,
        backend: ComputeBackend,
    ) -> BackgroundDecision {
        let (schedule, usage) = match self {
            Self::Disabled => (None, None),
            Self::Hours(schedule) => (Some(schedule), None),
            Self::LowUsage(usage) => (None, Some(usage)),
            Self::HoursAndLowUsage(schedule, usage) => (Some(schedule), Some(usage)),
        };
        if let Some(ScheduleDecision::WaitUntil { day, time }) =
            schedule.map(|schedule| schedule.evaluate(local_now))
        {
            return BackgroundDecision::WaitUntil { day, time };
        }
        if let Some(Err(wait)) = usage.map(|usage| usage.check(now, backend)) {
            return BackgroundDecision::WaitForLowUsage(wait);
        }
        BackgroundDecision::Allowed
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LowUsageError {
    InvalidThresholds,
    ZeroDuration,
}

#[derive(Debug, Clone, Copy)]
pub struct LoadThresholds {
    resume: u8,
    suspend: u8,
}

impl LoadThresholds {
    pub fn new(resume: u8, suspend: u8) -> Result<Self, LowUsageError> {
        if resume >= suspend || suspend > 100 {
            return Err(LowUsageError::InvalidThresholds);
        }
        Ok(Self { resume, suspend })
    }
}

/// Post-interaction idle time and external loads in percent. The sampler must
/// exclude Photo Finder and its workers, or measure during a rest between batches.
/// Missing measurements are represented by `None`.
#[derive(Debug, Clone, Copy)]
pub struct UsageSample {
    pub idle_for: Option<Duration>,
    pub cpu_percent: Option<u8>,
    pub gpu_percent: Option<u8>,
}

pub struct LowUsage {
    minimum_idle: Duration,
    quiet_for: Duration,
    max_sample_gap: Duration,
    cpu_thresholds: LoadThresholds,
    gpu_thresholds: LoadThresholds,
    last_observation: Option<Instant>,
    activity_wait: Option<LowUsageWait>,
    cpu: LoadState,
    gpu: LoadState,
}

impl LowUsage {
    pub fn new(
        minimum_idle: Duration,
        quiet_for: Duration,
        max_sample_gap: Duration,
        cpu_thresholds: LoadThresholds,
        gpu_thresholds: LoadThresholds,
    ) -> Result<Self, LowUsageError> {
        if minimum_idle.is_zero() || quiet_for.is_zero() || max_sample_gap.is_zero() {
            return Err(LowUsageError::ZeroDuration);
        }
        Ok(Self {
            minimum_idle,
            quiet_for,
            max_sample_gap,
            cpu_thresholds,
            gpu_thresholds,
            last_observation: None,
            activity_wait: None,
            cpu: LoadState::default(),
            gpu: LoadState::default(),
        })
    }

    fn observation_age(&self, now: Instant) -> Option<Duration> {
        now.checked_duration_since(self.last_observation?)
            .filter(|&age| age <= self.max_sample_gap)
    }

    fn observe(&mut self, now: Instant, sample: UsageSample) {
        let uninterrupted = self
            .observation_age(now)
            .zip(sample.idle_for)
            .is_some_and(|(age, idle)| age <= idle);
        self.last_observation = Some(now);
        self.activity_wait = match sample.idle_for {
            None => Some(LowUsageWait::ActivityUnavailable),
            Some(idle) if idle < self.minimum_idle => Some(LowUsageWait::UserActivity),
            Some(_) => None,
        };
        if !uninterrupted || self.activity_wait.is_some() {
            self.cpu = LoadState::default();
            self.gpu = LoadState::default();
        }
        if self.activity_wait.is_none() {
            self.cpu
                .observe(now, sample.cpu_percent, self.cpu_thresholds, self.quiet_for);
            self.gpu
                .observe(now, sample.gpu_percent, self.gpu_thresholds, self.quiet_for);
        }
    }

    fn check(&self, now: Instant, backend: ComputeBackend) -> Result<(), LowUsageWait> {
        if self.observation_age(now).is_none() {
            return Err(LowUsageWait::ActivityUnavailable);
        }
        if let Some(wait) = self.activity_wait {
            return Err(wait);
        }
        self.cpu.check(ComputeBackend::Cpu)?;
        if backend == ComputeBackend::Gpu {
            self.gpu.check(ComputeBackend::Gpu)?;
        }
        Ok(())
    }
}

#[derive(Default)]
struct LoadState {
    previous_percent: Option<u8>,
    quiet_since: Option<Instant>,
    admitted: bool,
}

impl LoadState {
    fn observe(
        &mut self,
        now: Instant,
        percent: Option<u8>,
        thresholds: LoadThresholds,
        quiet_for: Duration,
    ) {
        let Some(percent) = percent.filter(|&value| value <= 100) else {
            *self = Self::default();
            return;
        };
        // Compare twice the two-sample mean to preserve half-percent readings.
        let previous = self.previous_percent.replace(percent).unwrap_or(percent);
        let twice_mean = u16::from(previous) + u16::from(percent);
        if self.admitted {
            if twice_mean >= 2 * u16::from(thresholds.suspend) {
                self.admitted = false;
                self.quiet_since = None;
            }
        } else if twice_mean <= 2 * u16::from(thresholds.resume) {
            let quiet_since = *self.quiet_since.get_or_insert(now);
            self.admitted = now.duration_since(quiet_since) >= quiet_for;
        } else {
            self.quiet_since = None;
        }
    }

    fn check(&self, resource: ComputeBackend) -> Result<(), LowUsageWait> {
        if self.previous_percent.is_none() {
            return Err(LowUsageWait::LoadUnavailable(resource));
        }
        if !self.admitted {
            return Err(LowUsageWait::LoadTooHighOrNotYetStable(resource));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background_schedule::WeeklyWindow;
    use chrono::NaiveDate;
    use BackgroundDecision::{Allowed, WaitForLowUsage, WaitUntil};
    use ComputeBackend::{Cpu, Gpu};
    use LowUsageWait::{
        ActivityUnavailable, LoadTooHighOrNotYetStable, LoadUnavailable, UserActivity,
    };

    fn seconds(value: u64) -> Duration {
        Duration::from_secs(value)
    }

    fn local(hour: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 21)
            .unwrap()
            .and_hms_opt(hour, 0, 0)
            .unwrap()
    }

    fn schedule() -> WeeklySchedule {
        WeeklySchedule::new(vec![WeeklyWindow::new(
            Weekday::Mon,
            local(22).time(),
            local(7).time(),
        )
        .unwrap()])
        .unwrap()
    }

    fn low_usage() -> LowUsage {
        LowUsage::new(
            seconds(5),
            seconds(4),
            seconds(5),
            LoadThresholds::new(20, 40).unwrap(),
            LoadThresholds::new(10, 30).unwrap(),
        )
        .unwrap()
    }

    fn sample(cpu: u8, gpu: Option<u8>) -> UsageSample {
        UsageSample {
            idle_for: Some(seconds(30)),
            cpu_percent: Some(cpu),
            gpu_percent: gpu,
        }
    }

    #[test]
    fn requires_distinct_percent_thresholds_and_nonzero_observation_durations() {
        for (resume, suspend) in [(20, 20), (40, 20), (100, 101)] {
            assert_eq!(
                LoadThresholds::new(resume, suspend).unwrap_err(),
                LowUsageError::InvalidThresholds
            );
        }
        let thresholds = LoadThresholds::new(0, 100).unwrap();
        assert!(matches!(
            LowUsage::new(
                seconds(5),
                Duration::ZERO,
                seconds(5),
                thresholds,
                thresholds
            ),
            Err(LowUsageError::ZeroDuration)
        ));
    }

    #[test]
    fn cpu_admission_waits_for_stable_low_usage_and_uses_hysteresis() {
        let mut policy = BackgroundPolicy::LowUsage(low_usage());
        let start = Instant::now();
        let busy = WaitForLowUsage(LoadTooHighOrNotYetStable(Cpu));
        for (second, load, expected) in [
            (0, 20, busy),
            (2, 20, busy),
            (4, 20, Allowed),
            (5, 40, Allowed), // Mean of 20 and 40 stays below the suspension threshold.
            (6, 40, busy),
            (7, 10, busy), // Mean of 40 and 10 is still too high to resume.
            (8, 10, busy),
            (10, 10, busy),
            (12, 10, Allowed),
        ] {
            let now = start + seconds(second);
            policy.observe(now, sample(load, None));
            assert_eq!(policy.evaluate(now, local(12), Cpu), expected, "{second}s");
        }
    }

    #[test]
    fn returning_activity_and_sampling_gaps_restart_qualification() {
        let mut policy = BackgroundPolicy::LowUsage(low_usage());
        let start = Instant::now();
        let ready = start + seconds(4);
        policy.observe(start, sample(0, None));
        policy.observe(ready, sample(0, None));
        assert_eq!(policy.evaluate(ready, local(12), Cpu), Allowed);

        let active = ready + seconds(1);
        policy.observe(
            active,
            UsageSample {
                idle_for: Some(Duration::ZERO),
                ..sample(0, None)
            },
        );
        assert_eq!(
            policy.evaluate(active, local(12), Cpu),
            WaitForLowUsage(UserActivity)
        );

        let idle_again = active + seconds(5);
        policy.observe(idle_again, sample(0, None));
        let resumed = idle_again + seconds(4);
        policy.observe(resumed, sample(0, None));
        assert_eq!(policy.evaluate(resumed, local(12), Cpu), Allowed);

        let stale = resumed + seconds(6);
        assert_eq!(
            policy.evaluate(stale, local(12), Cpu),
            WaitForLowUsage(ActivityUnavailable)
        );
        policy.observe(stale, sample(0, None));
        assert_eq!(
            policy.evaluate(stale, local(12), Cpu),
            WaitForLowUsage(LoadTooHighOrNotYetStable(Cpu))
        );
    }

    #[test]
    fn missing_cpu_or_activity_measurements_block_and_reset_cpu_qualification() {
        let mut policy = BackgroundPolicy::LowUsage(low_usage());
        let start = Instant::now();
        let step = |seconds_after_start| start + seconds(seconds_after_start);
        policy.observe(start, sample(0, None));
        policy.observe(step(4), sample(0, None));
        policy.observe(step(5), sample(101, None));
        assert_eq!(
            policy.evaluate(step(5), local(12), Cpu),
            WaitForLowUsage(LoadUnavailable(Cpu))
        );
        policy.observe(step(6), sample(0, None));
        assert_eq!(
            policy.evaluate(step(6), local(12), Cpu),
            WaitForLowUsage(LoadTooHighOrNotYetStable(Cpu))
        );
        policy.observe(
            step(7),
            UsageSample {
                idle_for: None,
                ..sample(0, None)
            },
        );
        assert_eq!(
            policy.evaluate(step(7), local(12), Cpu),
            WaitForLowUsage(ActivityUnavailable)
        );
    }

    #[test]
    fn cpu_fallback_ignores_missing_or_busy_gpu_samples() {
        let mut policy = BackgroundPolicy::LowUsage(low_usage());
        let start = Instant::now();
        policy.observe(start, sample(0, None));
        let now = start + seconds(4);
        policy.observe(now, sample(0, None));
        assert_eq!(policy.evaluate(now, local(12), Cpu), Allowed);
        assert_eq!(
            policy.evaluate(now, local(12), Gpu),
            WaitForLowUsage(LoadUnavailable(Gpu))
        );
        // A simulated GPU reading tests only the policy, with no GPU execution.
        let now = now + seconds(1);
        policy.observe(now, sample(0, Some(99)));
        assert_eq!(policy.evaluate(now, local(12), Cpu), Allowed);
        assert_eq!(
            policy.evaluate(now, local(12), Gpu),
            WaitForLowUsage(LoadTooHighOrNotYetStable(Gpu))
        );
        policy.observe(start + seconds(6), sample(0, Some(0)));
        policy.observe(start + seconds(7), sample(0, Some(0)));
        let now = start + seconds(11);
        policy.observe(now, sample(0, Some(0)));
        assert_eq!(policy.evaluate(now, local(12), Gpu), Allowed);
        let now = start + seconds(12);
        policy.observe(now, sample(90, Some(0)));
        assert_eq!(
            policy.evaluate(now, local(12), Gpu),
            WaitForLowUsage(LoadTooHighOrNotYetStable(Cpu))
        );
    }

    #[test]
    fn combined_policy_requires_both_conditions() {
        let mut policy = BackgroundPolicy::HoursAndLowUsage(schedule(), low_usage());
        let start = Instant::now();
        policy.observe(start, sample(0, None));
        assert_eq!(
            policy.evaluate(start, local(22), Cpu),
            WaitForLowUsage(LoadTooHighOrNotYetStable(Cpu))
        );
        let now = start + seconds(4);
        policy.observe(now, sample(0, None));
        assert_eq!(
            policy.evaluate(now, local(21), Cpu),
            WaitUntil {
                day: Weekday::Mon,
                time: local(22).time()
            }
        );
        assert_eq!(policy.evaluate(now, local(22), Cpu), Allowed);
        let next = now + seconds(1);
        policy.observe(next, sample(90, None));
        assert_eq!(
            policy.evaluate(next, local(22), Cpu),
            WaitForLowUsage(LoadTooHighOrNotYetStable(Cpu))
        );
    }

    #[test]
    fn hours_only_and_disabled_do_not_require_activity_samples() {
        let now = Instant::now();
        let hours = BackgroundPolicy::Hours(schedule());
        assert_eq!(
            hours.evaluate(now, local(21), Cpu),
            WaitUntil {
                day: Weekday::Mon,
                time: local(22).time()
            }
        );
        assert_eq!(hours.evaluate(now, local(22), Cpu), Allowed);
        assert_eq!(
            BackgroundPolicy::Disabled.evaluate(now, local(21), Cpu),
            Allowed
        );
    }
}
