use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTimeUtc {
    pub year: i32,
    pub month: u32,  // 1..=12
    pub day: u32,    // 1..=31
    pub hour: u32,   // 0..=23
    pub minute: u32, // 0..=59
    pub weekday: u32, // 0=Sun .. 6=Sat
}

impl DateTimeUtc {
    pub fn now() -> Self {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        Self::from_unix_secs(secs)
    }

    /// Parses YYYY-MM-DDTHH:MM:SSZ (UTC, years 0001–9999) to the containing minute.
    pub fn parse_utc_timestamp(value: &str) -> Result<Self, &'static str> {
        let format_error = "expected YYYY-MM-DDTHH:MM:SSZ";
        let bytes = value.as_bytes();
        if bytes.len() != 20
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || bytes[10] != b'T'
            || bytes[13] != b':'
            || bytes[16] != b':'
            || bytes[19] != b'Z'
        {
            return Err(format_error);
        }
        let number = |part: &[u8]| {
            part.iter()
                .try_fold(0u32, |acc, &b| {
                    b.is_ascii_digit().then(|| acc * 10 + u32::from(b - b'0'))
                })
                .ok_or(format_error)
        };
        let year = number(&bytes[..4])? as i32;
        let month = number(&bytes[5..7])?;
        let day = number(&bytes[8..10])?;
        let hour = number(&bytes[11..13])?;
        let minute = number(&bytes[14..16])?;
        let second = number(&bytes[17..19])?;
        if year == 0 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return Err("invalid UTC calendar date");
        }
        if hour > 23 || minute > 59 || second > 59 {
            return Err("invalid UTC time");
        }
        let secs = days_from_civil(year, month, day) * 86400
            + i64::from(hour) * 3600
            + i64::from(minute) * 60
            + i64::from(second);
        let date = Self::from_unix_secs(secs);
        // Reject inputs the calendar conversion would normalize, such as April 31.
        if (date.year, date.month, date.day) != (year, month, day) {
            return Err("invalid UTC calendar date");
        }
        Ok(date)
    }

    pub fn from_unix_secs(secs: i64) -> Self {
        let days = secs.div_euclid(86400);
        let rem = secs.rem_euclid(86400);
        let hour = (rem / 3600) as u32;
        let minute = ((rem % 3600) / 60) as u32;
        // 1970-01-01 was Thursday (4)
        let weekday = (days + 4).rem_euclid(7) as u32;
        let (year, month, day) = civil_from_days(days);
        Self {
            year,
            month,
            day,
            hour,
            minute,
            weekday,
        }
    }

    pub fn to_unix_secs(&self) -> i64 {
        let days = days_from_civil(self.year, self.month, self.day);
        days * 86400 + (self.hour as i64) * 3600 + (self.minute as i64) * 60
    }

    pub fn add_minutes(&self, mins: i64) -> Self {
        Self::from_unix_secs(self.to_unix_secs() + mins * 60)
    }

    pub fn format_iso(&self) -> String {
        let wd = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][self.weekday as usize];
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02} UTC ({})",
            self.year, self.month, self.day, self.hour, self.minute, wd
        )
    }
}

/// Howard Hinnant's civil-from-days algorithm (UTC Gregorian calendar).
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m as u32, d as u32)
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = m as u64;
    let d = d as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + (doe as i64) - 719468
}
