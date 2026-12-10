// ZIP stores times as local calendar dates (MS-DOS times), everything else as seconds
// since 1970: converting between them needs the computer's time zone.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A local calendar date and time
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Civil {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

pub(crate) fn from_unix(seconds: i64) -> SystemTime {
    if seconds >= 0 {
        UNIX_EPOCH + Duration::from_secs(seconds as u64)
    } else {
        UNIX_EPOCH - Duration::from_secs(seconds.unsigned_abs())
    }
}

pub(crate) fn to_unix(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    }
}

#[cfg(unix)]
pub(crate) fn to_local(time: SystemTime) -> Option<Civil> {
    let t = to_unix(time) as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers are valid for the call; localtime_r is thread-safe
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return None;
    }
    Some(Civil {
        year: tm.tm_year + 1900,
        month: (tm.tm_mon + 1) as u8,
        day: tm.tm_mday as u8,
        hour: tm.tm_hour as u8,
        minute: tm.tm_min as u8,
        second: tm.tm_sec.min(59) as u8,
    })
}

#[cfg(unix)]
pub(crate) fn from_local(c: Civil) -> Option<SystemTime> {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    tm.tm_year = c.year - 1900;
    tm.tm_mon = c.month as i32 - 1;
    tm.tm_mday = c.day as i32;
    tm.tm_hour = c.hour as i32;
    tm.tm_min = c.minute as i32;
    tm.tm_sec = c.second as i32;
    tm.tm_isdst = -1; // let the time zone decide
    // SAFETY: `tm` is a valid, initialised struct
    let t = unsafe { libc::mktime(&mut tm) };
    (t != -1).then(|| from_unix(t as i64))
}

#[cfg(windows)]
pub(crate) fn to_local(time: SystemTime) -> Option<Civil> {
    let utc = time::OffsetDateTime::from(time);
    let local = utc.to_offset(time::UtcOffset::local_offset_at(utc).ok()?);
    Some(Civil {
        year: local.year(),
        month: local.month() as u8,
        day: local.day(),
        hour: local.hour(),
        minute: local.minute(),
        second: local.second(),
    })
}

#[cfg(windows)]
pub(crate) fn from_local(c: Civil) -> Option<SystemTime> {
    let month = time::Month::try_from(c.month).ok()?;
    let date = time::Date::from_calendar_date(c.year, month, c.day).ok()?;
    let clock = time::Time::from_hms(c.hour, c.minute, c.second).ok()?;
    let naive = time::PrimitiveDateTime::new(date, clock);
    let offset = time::UtcOffset::local_offset_at(naive.assume_utc()).ok()?;
    Some(naive.assume_offset(offset).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_time_round_trips() {
        let t = from_unix(1_700_000_000);
        assert_eq!(from_local(to_local(t).unwrap()), Some(t));
    }
}
