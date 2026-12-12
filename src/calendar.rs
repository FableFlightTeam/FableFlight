//! The game's calendar: which day of the week it is where something is,
//! for the traffic's weekday and weekend rhythms (cars.rs `activity`), the
//! small airfields' busier weekends (airlife.rs) and the evenings with a
//! match on (stadiums.rs).
//!
//! The game keeps the day of the year (`Game::doy`, today's by default or
//! --day) and the UTC hour, not the year: the year is taken to be the
//! current one, so the weekdays are this year's. Public holidays are not
//! known (they count as the weekdays they fall on).

use std::sync::OnceLock;

/// Days from 1970-01-01 to a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// The year a day (since 1970-01-01) falls in.
fn year_of(days: i64) -> i64 {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 { y + 1 } else { y }
}

/// 1 January of this year, in days since 1970-01-01.
fn year_start() -> i64 {
    static S: OnceLock<i64> = OnceLock::new();
    *S.get_or_init(|| {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
        days_from_civil(year_of((secs / 86400.0).floor() as i64), 1, 1)
    })
}

/// The local date where it is `utc` o'clock (hours) on day `doy` of the
/// year at longitude `lon` (degrees), in days since 1970-01-01, and the
/// local (solar) hour.
pub fn local_day(doy: f64, utc: f64, lon: f64) -> (i64, f64) {
    let local = utc + lon / 15.0;
    (year_start() + doy.floor() as i64 + (local / 24.0).floor() as i64, local.rem_euclid(24.0))
}

/// Day of the week, 0 Monday .. 6 Sunday, of a day since 1970-01-01 (a Thursday).
pub fn weekday_of(day: i64) -> u32 {
    (day + 3).rem_euclid(7) as u32
}

/// Day of the week (0 Monday .. 6 Sunday) and the local hour, there and then.
pub fn weekday(doy: f64, utc: f64, lon: f64) -> (u32, f64) {
    let (d, h) = local_day(doy, utc, lon);
    (weekday_of(d), h)
}

pub fn is_weekend(wd: u32) -> bool {
    wd >= 5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_and_weekdays() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(weekday_of(0), 3, "1970-01-01 was a Thursday");
        // 2026-12-02 is a Wednesday; 2024-02-29 a Thursday.
        assert_eq!(weekday_of(days_from_civil(2026, 12, 2)), 2);
        assert_eq!(weekday_of(days_from_civil(2024, 2, 29)), 3);
        assert_eq!(year_of(days_from_civil(2026, 12, 31)), 2026);
        assert_eq!(year_of(days_from_civil(2027, 1, 1)), 2027);
        assert_eq!(year_of(days_from_civil(2028, 2, 29)), 2028);
    }

    #[test]
    fn the_local_day_turns_over_at_local_midnight() {
        // 23:00 UTC is already the next day east of 15 E.
        let (d0, h0) = local_day(100.0, 23.0, 0.0);
        let (d1, h1) = local_day(100.0, 23.0, 30.0);
        assert_eq!(d1, d0 + 1);
        assert!((h0 - 23.0).abs() < 1e-9 && (h1 - 1.0).abs() < 1e-9);
        let (d2, _) = local_day(100.0, 2.0, -120.0);
        assert_eq!(d2, d0 - 1);
    }
}
