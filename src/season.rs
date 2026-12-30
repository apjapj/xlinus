//! The holidays: from 18 December to 6 January the penguinistas wear Santa
//! hats, say the odd seasonal line, and snow falls on the menu.

use std::sync::atomic::{AtomicBool, Ordering};

static FESTIVE: AtomicBool = AtomicBool::new(false);

/// Month (1-12) and day of a Unix time, in UTC.
pub(crate) fn month_day(unix_secs: f64) -> (u32, u32) {
    // Howard Hinnant's civil-from-days.
    let z = (unix_secs / 86_400.0).floor() as i64 + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (m as u32, d as u32)
}

pub(crate) fn festive_on(month: u32, day: u32) -> bool {
    (month == 12 && day >= 18) || (month == 1 && day <= 6)
}

/// Sets the season from the clock, once at start.
pub(crate) fn set_from_clock(unix_secs: f64) {
    let (m, d) = month_day(unix_secs);
    set_festive(festive_on(m, d));
}

pub(crate) fn set_festive(on: bool) {
    FESTIVE.store(on, Ordering::Relaxed);
}

pub(crate) fn festive() -> bool {
    FESTIVE.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_season_runs_from_mid_december_to_epiphany() {
        assert_eq!(month_day(0.0), (1, 1));
        assert_eq!(month_day(1_798_588_800.0), (12, 30)); // 2026-12-30
        assert_eq!(month_day(1_772_323_200.0), (3, 1)); // 2026-03-01, after a 28-day February
        assert!(festive_on(12, 18) && festive_on(12, 31) && festive_on(1, 6));
        assert!(!festive_on(12, 17) && !festive_on(1, 7) && !festive_on(7, 1));
    }
}
