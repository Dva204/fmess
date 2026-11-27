//! Basic Do Not Disturb (DND) schedule for aMess Free.
//!
//! When quiet hours are active (either by weekday/time schedule or manual tray
//! override), incoming notifications do not pop up or play sound, while the
//! unread badge continues to update normally.

use chrono::{Datelike, Local, Timelike, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DndSchedule {
    /// Enable scheduled quiet hours.
    pub enabled: bool,
    /// Quick manual override toggled from the system tray.
    pub manual_override: bool,
    /// Minutes since midnight (0..1439) when quiet hours start, e.g. 22:00 = 1320.
    pub start_minute: u16,
    /// Minutes since midnight (0..1439) when quiet hours end, e.g. 07:00 = 420.
    pub end_minute: u16,
    /// Active days [Mon, Tue, Wed, Thu, Fri, Sat, Sun].
    pub days: [bool; 7],
}

impl Default for DndSchedule {
    fn default() -> Self {
        Self {
            enabled: false,
            manual_override: false,
            start_minute: 22 * 60,
            end_minute: 7 * 60,
            days: [true; 7],
        }
    }
}

impl DndSchedule {
    /// Returns true if notifications should be silenced right now.
    pub fn is_quiet_now(&self) -> bool {
        let now = Local::now();
        let day_idx = weekday_index(now.weekday());
        let minute = (now.hour() * 60 + now.minute()) as u16;
        self.is_quiet_at(day_idx, minute)
    }

    /// Deterministic check for a specific weekday index (0=Mon..6=Sun) and minute (0..1439).
    pub fn is_quiet_at(&self, day_idx: usize, minute: u16) -> bool {
        if self.manual_override {
            return true;
        }
        if !self.enabled || day_idx >= 7 {
            return false;
        }
        let start = self.start_minute % 1440;
        let end = self.end_minute % 1440;
        if start == end {
            return self.days[day_idx];
        }
        if start < end {
            // Same-day range, e.g. 09:00..17:00
            self.days[day_idx] && minute >= start && minute < end
        } else {
            // Overnight range, e.g. 22:00..07:00
            if minute >= start {
                self.days[day_idx]
            } else if minute < end {
                let prev_day = (day_idx + 6) % 7;
                self.days[prev_day]
            } else {
                false
            }
        }
    }
}

fn weekday_index(day: Weekday) -> usize {
    match day {
        Weekday::Mon => 0,
        Weekday::Tue => 1,
        Weekday::Wed => 2,
        Weekday::Thu => 3,
        Weekday::Fri => 4,
        Weekday::Sat => 5,
        Weekday::Sun => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_and_no_override_is_never_quiet() {
        let sched = DndSchedule::default();
        assert!(!sched.is_quiet_at(0, 23 * 60));
    }

    #[test]
    fn manual_override_always_silences() {
        let sched = DndSchedule {
            enabled: false,
            manual_override: true,
            ..Default::default()
        };
        assert!(sched.is_quiet_at(2, 12 * 60));
    }

    #[test]
    fn daytime_schedule_respects_days_and_hours() {
        let mut days = [false; 7];
        days[0] = true; // Monday only
        let sched = DndSchedule {
            enabled: true,
            manual_override: false,
            start_minute: 9 * 60,
            end_minute: 17 * 60,
            days,
        };
        assert!(sched.is_quiet_at(0, 9 * 60));
        assert!(sched.is_quiet_at(0, 16 * 60 + 59));
        assert!(!sched.is_quiet_at(0, 17 * 60));
        assert!(!sched.is_quiet_at(1, 12 * 60));
    }

    #[test]
    fn overnight_schedule_spans_midnight_using_previous_day() {
        let mut days = [false; 7];
        days[4] = true; // Friday night -> Saturday morning
        let sched = DndSchedule {
            enabled: true,
            manual_override: false,
            start_minute: 22 * 60,
            end_minute: 7 * 60,
            days,
        };
        assert!(sched.is_quiet_at(4, 22 * 60 + 30));
        assert!(sched.is_quiet_at(5, 6 * 60 + 30));
        assert!(!sched.is_quiet_at(5, 7 * 60));
        assert!(!sched.is_quiet_at(5, 23 * 60));
    }
}
