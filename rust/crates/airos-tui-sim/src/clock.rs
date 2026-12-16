//! The wall clock, as the Python simulator reads it: `time.time()`, `time.strftime` of local time
//! in the system's zone (jiff, AD-31: `TZ`, then `/etc/localtime`, no bundled database), and the
//! `Date` header of `http.server`; and `time.sleep`.

use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// `time.time()`.
pub fn now() -> f64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs_f64(),
        Err(before) => -before.duration().as_secs_f64(),
    }
}

/// `time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(t))`: the second `t` falls in (its
/// floor), in the system's time zone.
pub fn local_time(t: f64) -> Result<String, String> {
    let second = t.floor();
    let error = || format!("OverflowError: timestamp out of range for platform time_t: {t}");
    if !second.is_finite() {
        return Err(error());
    }
    let stamp = Timestamp::from_second(second as i64).map_err(|_| error())?;
    let zoned = stamp.to_zoned_datetime(TimeZone::system());
    Ok(zoned.strftime("%Y-%m-%d %H:%M:%S").to_string())
}

/// `email.utils.formatdate(t, usegmt=True)`: `Mon, 14 Dec 2026 12:00:00 GMT`, the time rounded
/// to the microsecond first, as `datetime.fromtimestamp` does.
pub fn http_date(t: f64) -> String {
    let micros = (t * 1e6).round_ties_even();
    let stamp = Timestamp::from_microsecond(micros as i64).unwrap_or(Timestamp::UNIX_EPOCH);
    stamp
        .to_zoned_datetime(TimeZone::UTC)
        .strftime("%a, %d %b %Y %H:%M:%S GMT")
        .to_string()
}

/// `time.sleep(seconds)`, or the Python's exception for a time it cannot sleep.
pub(crate) fn sleep(seconds: f64) -> Result<(), String> {
    if seconds.is_nan() {
        return Err("ValueError: Invalid value NaN (not a number)".into());
    }
    if seconds < 0.0 {
        return Err("ValueError: sleep length must be non-negative".into());
    }
    // (Python counts the time in nanoseconds of an i64)
    let wait = Duration::try_from_secs_f64(seconds)
        .ok()
        .filter(|_| seconds * 1e9 < 9.223_372_036_854_775e18)
        .ok_or_else(|| "OverflowError: timestamp out of range for C PyTime_t".to_owned())?;
    thread::sleep(wait);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_date_is_formatdate() {
        assert_eq!(
            http_date(1765000000.9999997),
            "Sat, 06 Dec 2025 05:46:41 GMT"
        );
        assert_eq!(http_date(0.0), "Thu, 01 Jan 1970 00:00:00 GMT");
    }
}
