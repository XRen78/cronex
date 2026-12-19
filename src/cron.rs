use crate::datetime::DateTimeUtc;

#[derive(Debug, Clone)]
pub struct CronSchedule {
    pub raw: String,
    pub minutes: Vec<u32>,
    pub hours: Vec<u32>,
    pub days_of_month: Vec<u32>,
    pub months: Vec<u32>,
    pub days_of_week: Vec<u32>,
    pub dom_any: bool,
    pub dow_any: bool,
}

impl CronSchedule {
    pub fn parse(expr: &str) -> Result<Self, String> {
        let normalized = match expr.trim() {
            "@yearly" | "@annually" => "0 0 1 1 *",
            "@monthly" => "0 0 1 * *",
            "@weekly" => "0 0 * * 0",
            "@daily" | "@midnight" => "0 0 * * *",
            "@hourly" => "0 * * * *",
            other => other,
        };

        let parts: Vec<&str> = normalized.split_whitespace().collect();
        if parts.len() != 5 {
            return Err(format!(
                "Expected 5 cron fields (min hour dom month dow), got {}",
                parts.len()
            ));
        }

        let minutes = parse_field(parts[0], 0, 59, false)?;
        let hours = parse_field(parts[1], 0, 23, false)?;
        let days_of_month = parse_field(parts[2], 1, 31, false)?;
        let months = parse_field(parts[3], 1, 12, false)?;
        let days_of_week = parse_field(parts[4], 0, 7, true)?;

        Ok(Self {
            raw: expr.trim().to_string(),
            minutes,
            hours,
            days_of_month,
            months,
            days_of_week,
            dom_any: parts[2] == "*",
            dow_any: parts[4] == "*",
        })
    }

    pub fn matches(&self, dt: &DateTimeUtc) -> bool {
        if !self.minutes.contains(&dt.minute)
            || !self.hours.contains(&dt.hour)
            || !self.months.contains(&dt.month)
        {
            return false;
        }
        let dom_ok = self.days_of_month.contains(&dt.day);
        let dow_ok = self.days_of_week.contains(&dt.weekday);
        match (self.dom_any, self.dow_any) {
            (true, true) => true,
            (false, true) => dom_ok,
            (true, false) => dow_ok,
            (false, false) => dom_ok || dow_ok,
        }
    }

    pub fn next_runs(&self, from: DateTimeUtc, count: usize) -> Vec<DateTimeUtc> {
        let mut results = Vec::with_capacity(count);
        let mut cur = from.add_minutes(1);
        // Cap search at 4 years (~2.1M minutes) to guarantee termination
        let max_steps = 4 * 366 * 24 * 60;
        for _ in 0..max_steps {
            if self.matches(&cur) {
                results.push(cur);
                if results.len() >= count {
                    break;
                }
            }
            cur = cur.add_minutes(1);
        }
        results
    }

    pub fn explain(&self) -> String {
        let min_desc = describe_list(&self.minutes, 0, 59, "every minute", "at minute");
        let hour_desc = describe_list(&self.hours, 0, 23, "every hour", "past hour");
        let dom_desc = if self.dom_any {
            "every day".to_string()
        } else {
            format!("on day(s) {} of the month", join_nums(&self.days_of_month))
        };
        let month_desc = if self.months.len() == 12 {
            "every month".to_string()
        } else {
            let names = [
                "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov",
                "Dec",
            ];
            let list: Vec<&str> = self.months.iter().map(|&m| names[m as usize]).collect();
            format!("in {}", list.join(", "))
        };
        let dow_desc = if self.dow_any {
            String::new()
        } else {
            let names = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
            let list: Vec<&str> = self.days_of_week.iter().map(|&d| names[d as usize]).collect();
            format!(", on {}", list.join(", "))
        };

        format!(
            "Runs {}, {}, {}, {}{}.",
            min_desc, hour_desc, dom_desc, month_desc, dow_desc
        )
    }
}

fn parse_field(spec: &str, min: u32, max: u32, wrap_sunday: bool) -> Result<Vec<u32>, String> {
    let mut vals = Vec::new();
    for segment in spec.split(',') {
        let (range_part, step) = if let Some((l, r)) = segment.split_once('/') {
            let s = r
                .parse::<u32>()
                .map_err(|_| format!("Invalid step '{}'", r))?;
            if s == 0 {
                return Err("Step cannot be 0".into());
            }
            (l, s)
        } else {
            (segment, 1)
        };

        let (start, end) = if range_part == "*" {
            (min, if wrap_sunday { 6 } else { max })
        } else if let Some((a, b)) = range_part.split_once('-') {
            let lo = parse_num(a, min, max)?;
            let hi = parse_num(b, min, max)?;
            if lo > hi {
                return Err(format!("Range start {} > end {} in '{}'", lo, hi, segment));
            }
            (lo, hi)
        } else {
            let n = parse_num(range_part, min, max)?;
            if segment.contains('/') {
                (n, if wrap_sunday { 6 } else { max })
            } else {
                (n, n)
            }
        };

        let mut cur = start;
        while cur <= end {
            let v = if wrap_sunday && cur == 7 { 0 } else { cur };
            vals.push(v);
            cur += step;
        }
    }

    vals.sort_unstable();
    vals.dedup();
    if vals.is_empty() {
        return Err(format!("Field '{}' produced no values", spec));
    }
    Ok(vals)
}

fn parse_num(s: &str, min: u32, max: u32) -> Result<u32, String> {
    let n = s
        .parse::<u32>()
        .map_err(|_| format!("Invalid cron number '{}'", s))?;
    if n < min || n > max {
        return Err(format!("Value {} out of range {}..={}", n, min, max));
    }
    Ok(n)
}

fn describe_list(vals: &[u32], min: u32, max: u32, all_label: &str, prefix: &str) -> String {
    if vals.len() == (max - min + 1) as usize {
        return all_label.to_string();
    }
    format!("{} {}", prefix, join_nums(vals))
}

fn join_nums(vals: &[u32]) -> String {
    vals.iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_computes_next_runs() {
        let sched = CronSchedule::parse("*/15 9-17 * * 1-5").unwrap();
        assert_eq!(sched.minutes, vec![0, 15, 30, 45]);
        assert_eq!(sched.days_of_week, vec![1, 2, 3, 4, 5]);
        // 2026-12-21 is a Monday
        let start = DateTimeUtc {
            year: 2026,
            month: 12,
            day: 21,
            hour: 8,
            minute: 50,
            weekday: 1,
        };
        let runs = sched.next_runs(start, 3);
        assert_eq!(runs.len(), 3);
        assert_eq!((runs[0].hour, runs[0].minute), (9, 0));
        assert_eq!((runs[1].hour, runs[1].minute), (9, 15));
        assert_eq!((runs[2].hour, runs[2].minute), (9, 30));
    }
}
