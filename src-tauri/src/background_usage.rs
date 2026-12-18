//! Windows workload observations during a rest between heavy batches.

use std::time::Duration;

use windows_sys::Win32::{
    Foundation::FILETIME,
    System::{
        SystemInformation::GetTickCount,
        Threading::{GetActiveProcessorGroupCount, GetSystemTimes},
    },
    UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
};

use crate::background_policy::UsageSample;

/// One uninterrupted interval while Photo Finder and its workers rest.
///
/// Start after all local heavy work has finished. Discard before any new work
/// starts and begin a fresh interval after work, sleep or resume. Sample at
/// the scheduler's normal cadence. The sampler does not block or count its
/// own process's CPU time separately from the system counters.
pub struct WindowsRestUsage {
    previous_cpu: Option<CpuTimes>,
}

impl WindowsRestUsage {
    pub fn begin() -> Self {
        Self {
            previous_cpu: cpu_times(),
        }
    }

    pub fn sample(&mut self) -> UsageSample {
        let current_cpu = cpu_times();
        let previous_cpu = std::mem::replace(&mut self.previous_cpu, current_cpu);
        UsageSample {
            idle_for: session_idle(),
            cpu_percent: current_cpu
                .zip(previous_cpu)
                .and_then(|(current, previous)| current.busy_percent_since(previous)),
            gpu_percent: None,
        }
    }
}

fn session_idle() -> Option<Duration> {
    let mut last_input = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // The pointer addresses a writable LASTINPUTINFO with its size initialized.
    if unsafe { GetLastInputInfo(&mut last_input) } == 0 {
        return None;
    }
    // The input timestamp and current tick use the same wrapping 32-bit clock.
    let now = unsafe { GetTickCount() };
    Some(idle_duration(now, last_input.dwTime))
}

fn idle_duration(now: u32, last_input: u32) -> Duration {
    Duration::from_millis(u64::from(now.wrapping_sub(last_input)))
}

#[derive(Clone, Copy)]
struct CpuTimes {
    idle: u64,
    kernel: u64,
    user: u64,
}

impl CpuTimes {
    fn busy_percent_since(self, previous: Self) -> Option<u8> {
        let idle = self.idle.checked_sub(previous.idle)?;
        let kernel = self.kernel.checked_sub(previous.kernel)?;
        let user = self.user.checked_sub(previous.user)?;
        // Windows already includes idle time in the kernel counter.
        let total = kernel.checked_add(user)?;
        if total == 0 || idle > kernel {
            return None;
        }
        let busy = u128::from(total - idle);
        let total = u128::from(total);
        Some(((busy * 100 + total / 2) / total) as u8)
    }
}

fn cpu_times() -> Option<CpuTimes> {
    // GetSystemTimes covers only the calling thread's primary group on
    // systems with several processor groups. A partial load is unavailable.
    if unsafe { GetActiveProcessorGroupCount() } != 1 {
        return None;
    }
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // The three pointers address distinct writable FILETIME values.
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return None;
    }
    Some(CpuTimes {
        idle: file_time(idle),
        kernel: file_time(kernel),
        user: file_time(user),
    })
}

fn file_time(value: FILETIME) -> u64 {
    (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counters(idle: u64, kernel: u64, user: u64) -> CpuTimes {
        CpuTimes { idle, kernel, user }
    }

    #[test]
    fn session_idle_handles_tick_wrap() {
        assert_eq!(idle_duration(120, 100), Duration::from_millis(20));
        assert_eq!(idle_duration(12, u32::MAX - 7), Duration::from_millis(20));
    }

    #[test]
    fn cpu_load_uses_counter_deltas_and_excludes_idle() {
        let previous = counters(800, 900, 200);
        assert_eq!(
            counters(850, 970, 230).busy_percent_since(previous),
            Some(50)
        );
        assert_eq!(
            counters(900, 1000, 200).busy_percent_since(previous),
            Some(0)
        );
        assert_eq!(
            counters(800, 970, 230).busy_percent_since(previous),
            Some(100)
        );
        assert_eq!(
            counters(802, 903, 200).busy_percent_since(previous),
            Some(33)
        );
    }

    #[test]
    fn cpu_load_is_unavailable_without_a_valid_interval() {
        let previous = counters(80, 90, 20);
        for current in [
            previous,
            counters(79, 91, 21),
            counters(80, 89, 21),
            counters(80, 91, 19),
            counters(82, 91, 21),
        ] {
            assert_eq!(current.busy_percent_since(previous), None);
        }
    }

    #[test]
    #[ignore = "recette Windows en session interactive et sur un seul groupe de processeurs"]
    fn windows_cpu_rest_in_interactive_session() {
        use crate::background_policy::{
            BackgroundDecision, BackgroundPolicy, ComputeBackend, LoadThresholds, LowUsage,
            LowUsageWait,
        };
        use std::{thread, time::Instant};

        assert_eq!(unsafe { GetActiveProcessorGroupCount() }, 1);
        let mut rest = WindowsRestUsage::begin();
        let interval = Duration::from_millis(250);
        thread::sleep(interval);
        let reading = rest.sample();
        let idle = reading.idle_for.expect("session Windows interactive");
        let cpu = reading.cpu_percent.expect("mesure CPU Windows disponible");
        assert!(cpu <= 100);
        assert_eq!(reading.gpu_percent, None);

        let thresholds = LoadThresholds::new(95, 100).unwrap();
        let mut policy = BackgroundPolicy::LowUsage(
            LowUsage::new(interval, interval, interval * 8, thresholds, thresholds).unwrap(),
        );
        let now = Instant::now();
        let local = chrono::NaiveDate::from_ymd_opt(2026, 12, 18)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();
        policy.observe(now, reading);
        let expected = if idle < interval {
            LowUsageWait::UserActivity
        } else {
            LowUsageWait::LoadTooHighOrNotYetStable(ComputeBackend::Cpu)
        };
        assert_eq!(
            policy.evaluate(now, local, ComputeBackend::Cpu),
            BackgroundDecision::WaitForLowUsage(expected)
        );
        println!("backend CPU, inactivité Windows {idle:?}, charge CPU {cpu} %, GPU absent");
    }
}
