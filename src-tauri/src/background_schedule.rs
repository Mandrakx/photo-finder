//! Weekly time windows for admitting heavy background batches.

use chrono::{Datelike, NaiveDateTime, NaiveTime, Weekday};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleError {
    EmptySchedule,
    ZeroLengthWindow,
}

/// A window starting on `day`. An end time before the start belongs to the next day.
#[derive(Debug, Clone, Copy)]
pub struct WeeklyWindow {
    day: Weekday,
    start: NaiveTime,
    end: NaiveTime,
}

impl WeeklyWindow {
    pub fn new(day: Weekday, start: NaiveTime, end: NaiveTime) -> Result<Self, ScheduleError> {
        if start == end {
            return Err(ScheduleError::ZeroLengthWindow);
        }
        Ok(Self { day, start, end })
    }

    fn contains(self, day: Weekday, time: NaiveTime) -> bool {
        if self.start < self.end {
            return day == self.day && (self.start..self.end).contains(&time);
        }
        (day == self.day && time >= self.start) || (day == self.day.succ() && time < self.end)
    }

    fn days_until_start(self, day: Weekday, time: NaiveTime) -> u32 {
        let days = (7 + self.day.num_days_from_monday() - day.num_days_from_monday()) % 7;
        if days == 0 && self.start < time {
            return 7;
        }
        days
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleDecision {
    Allowed,
    WaitUntil { day: Weekday, time: NaiveTime },
}

#[derive(Debug, Clone)]
pub struct WeeklySchedule {
    windows: Vec<WeeklyWindow>,
}

impl WeeklySchedule {
    pub fn new(windows: Vec<WeeklyWindow>) -> Result<Self, ScheduleError> {
        if windows.is_empty() {
            return Err(ScheduleError::EmptySchedule);
        }
        Ok(Self { windows })
    }

    /// Evaluate a fresh local clock reading at a batch boundary. The next opening
    /// is a wall-clock condition, so callers should re-evaluate after clock changes
    /// and wake events instead of treating it as an elapsed sleep duration.
    pub fn evaluate(&self, local_now: NaiveDateTime) -> ScheduleDecision {
        let day = local_now.weekday();
        let time = local_now.time();
        if self.windows.iter().any(|window| window.contains(day, time)) {
            return ScheduleDecision::Allowed;
        }
        let next = self
            .windows
            .iter()
            .min_by_key(|window| (window.days_until_start(day, time), window.start))
            .expect("weekly schedule has at least one window");
        ScheduleDecision::WaitUntil {
            day: next.day,
            time: next.start,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use Weekday::{Mon, Sun, Tue, Wed};

    fn time(hour: u32, minute: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(hour, minute, 0).unwrap()
    }

    fn at(day_of_month: u32, hour: u32, minute: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, day_of_month)
            .unwrap()
            .and_time(time(hour, minute))
    }

    fn window(day: Weekday, from: u32, to: u32) -> WeeklyWindow {
        WeeklyWindow::new(day, time(from, 0), time(to, 0)).unwrap()
    }

    fn wait_until(day: Weekday, hour: u32) -> ScheduleDecision {
        ScheduleDecision::WaitUntil {
            day,
            time: time(hour, 0),
        }
    }

    #[test]
    fn rejects_empty_schedules_and_zero_length_windows() {
        assert_eq!(
            WeeklySchedule::new(vec![]).unwrap_err(),
            ScheduleError::EmptySchedule
        );
        assert_eq!(
            WeeklyWindow::new(Mon, time(22, 30), time(22, 30)).unwrap_err(),
            ScheduleError::ZeroLengthWindow
        );
    }

    #[test]
    fn monday_night_admits_batches_until_tuesday_morning() {
        let schedule = WeeklySchedule::new(vec![window(Mon, 22, 7)]).unwrap();
        assert_eq!(schedule.evaluate(at(21, 21, 59)), wait_until(Mon, 22));
        assert_eq!(schedule.evaluate(at(21, 22, 0)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(22, 0, 0)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(22, 6, 59)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(22, 7, 0)), wait_until(Mon, 22));
        assert_eq!(schedule.evaluate(at(22, 22, 0)), wait_until(Mon, 22));
    }

    #[test]
    fn sunday_night_wraps_to_monday() {
        let schedule = WeeklySchedule::new(vec![window(Sun, 22, 2)]).unwrap();
        assert_eq!(schedule.evaluate(at(20, 22, 0)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(21, 1, 59)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(21, 2, 0)), wait_until(Sun, 22));
    }

    #[test]
    fn keeps_the_configured_minutes_in_the_next_opening() {
        let window = WeeklyWindow::new(Mon, time(21, 25), time(23, 45)).unwrap();
        let schedule = WeeklySchedule::new(vec![window]).unwrap();
        let next = ScheduleDecision::WaitUntil {
            day: Mon,
            time: time(21, 25),
        };
        assert_eq!(schedule.evaluate(at(21, 21, 24)), next);
        assert_eq!(schedule.evaluate(at(21, 21, 25)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(21, 23, 45)), next);
    }

    #[test]
    fn overlapping_windows_are_admitted_and_the_next_opening_is_chronological() {
        let schedule = WeeklySchedule::new(vec![
            window(Wed, 8, 11),
            window(Mon, 17, 18),
            window(Mon, 10, 12),
            window(Mon, 8, 11),
            window(Tue, 14, 15),
        ])
        .unwrap();
        assert_eq!(schedule.evaluate(at(21, 7, 59)), wait_until(Mon, 8));
        assert_eq!(schedule.evaluate(at(21, 8, 0)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(21, 11, 0)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(21, 12, 0)), wait_until(Mon, 17));
        assert_eq!(schedule.evaluate(at(21, 18, 0)), wait_until(Tue, 14));
        assert_eq!(schedule.evaluate(at(23, 11, 0)), wait_until(Mon, 8));
    }

    #[test]
    fn rechecks_the_local_time_after_a_clock_jump() {
        let schedule = WeeklySchedule::new(vec![window(Mon, 8, 10)]).unwrap();
        assert_eq!(schedule.evaluate(at(21, 9, 0)), ScheduleDecision::Allowed);
        assert_eq!(schedule.evaluate(at(21, 10, 15)), wait_until(Mon, 8));
        assert_eq!(schedule.evaluate(at(21, 9, 15)), ScheduleDecision::Allowed);
    }
}
