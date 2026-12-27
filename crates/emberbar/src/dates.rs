//! Date answers: `days until 25 dec`, `today + 30 days`, `what day is 14 march`.

const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// Day 0, 1 January 1970, was a Thursday.
const WEEKDAYS: [&str; 7] = ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"];

pub struct Answer {
    pub title: String,
    pub detail: String,
    pub copy: String,
}

/// Days since 1 January 1970 for a real date, else None.
pub fn day_number(y: i64, m: i64, d: i64) -> Option<i64> {
    if !(1..=9999).contains(&y) || !(1..=12).contains(&m) || d < 1 || d > month_len(y, m) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

/// The (year, month, day) of a day number.
fn civil(n: i64) -> (i64, i64, i64) {
    let z = n + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}

fn month_len(y: i64, m: i64) -> i64 {
    match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn show(n: i64) -> String {
    let (y, m, d) = civil(n);
    format!("{}, {d} {} {y}", WEEKDAYS[n.rem_euclid(7) as usize], MONTHS[m as usize - 1])
}

fn plural(n: i64, unit: &str) -> String {
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

/// Which year a date without one means.
#[derive(Clone, Copy)]
enum Near {
    Next,
    Last,
}

/// `25 dec`, `dec 25 2027`, `2027-03-14`, `14.3.2027`, `christmas`, `tomorrow`.
fn date(s: &str, today: i64, near: Near) -> Option<i64> {
    match s {
        "today" | "now" => return Some(today),
        "tomorrow" => return Some(today + 1),
        "yesterday" => return Some(today - 1),
        _ => {}
    }
    let num = |w: &str| w.parse::<u32>().ok().map(i64::from);
    for (sep, iso) in [('-', true), ('.', false)] {
        let p: Vec<&str> = s.split(sep).collect();
        if let [a, b, c] = p[..] {
            let (y, d) = if iso { (a, c) } else { (c, a) };
            return if y.len() == 4 { day_number(num(y)?, num(b)?, num(d)?) } else { None };
        }
    }
    let (d, m, y) = match s {
        "christmas" | "xmas" => (25, 12, None),
        "christmas eve" => (24, 12, None),
        "new year" | "new years" | "new year's" | "new year's day" => (1, 1, None),
        "new year's eve" | "new years eve" => (31, 12, None),
        "halloween" => (31, 10, None),
        "valentine's day" | "valentines day" | "valentines" => (14, 2, None),
        _ => {
            let s = s.replace(',', " ");
            let w: Vec<&str> = s.split_whitespace().filter(|w| !matches!(*w, "of" | "the")).collect();
            let month = |w: &str| {
                let hit = w.len() >= 3 && w.is_ascii();
                MONTHS.iter().position(|m| hit && (m.to_lowercase().starts_with(w) || w == "sept")).map(|i| if w == "sept" { 9 } else { i as i64 + 1 })
            };
            let day = |w: &str| num(["st", "nd", "rd", "th"].iter().find_map(|e| w.strip_suffix(e)).unwrap_or(w));
            let (a, b, y) = match w[..] {
                [a, b] => (a, b, None),
                [a, b, y] if y.len() == 4 => (a, b, Some(num(y)?)),
                _ => return None,
            };
            match (month(a), month(b)) {
                (Some(m), None) => (day(b)?, m, y),
                (None, Some(m)) => (day(a)?, m, y),
                _ => return None,
            }
        }
    };
    if let Some(y) = y {
        return day_number(y, m, d);
    }
    let this = civil(today).0;
    // 29 February can be up to eight years away.
    (0..=8).find_map(|k| match near {
        Near::Next => day_number(this + k, m, d).filter(|n| *n >= today),
        Near::Last => day_number(this - k, m, d).filter(|n| *n <= today),
    })
}

/// `n` days, weeks, months or years after a day.
fn shift(from: i64, n: i64, unit: &str) -> Option<i64> {
    if n.abs() > 100_000 {
        return None;
    }
    let months = match unit {
        "d" | "day" | "days" => return Some(from + n).filter(|n| (1..=9999).contains(&civil(*n).0)),
        "w" | "week" | "weeks" => return Some(from + n * 7).filter(|n| (1..=9999).contains(&civil(*n).0)),
        "month" | "months" => n,
        "y" | "year" | "years" => n * 12,
        _ => return None,
    };
    let (y, m, d) = civil(from);
    let t = y * 12 + m - 1 + months;
    let (y, m) = (t.div_euclid(12), t.rem_euclid(12) + 1);
    // A month after 31 January is the last day of February.
    day_number(y, m, d.min(month_len(y, m)))
}

/// `30 days` or `30d`.
fn amount(s: &str) -> Option<(i64, &str)> {
    let s = s.trim();
    let end = s.find(|c: char| !c.is_ascii_digit())?;
    Some((s[..end].parse::<u32>().ok()?.into(), s[end..].trim()))
}

/// The answer to a question about dates; `today` is a `day_number`.
pub fn answer(q: &str, today: i64) -> Option<Answer> {
    let q = q.trim().trim_end_matches('?').to_lowercase().replace('\u{2019}', "'");
    let q = q.split_whitespace().collect::<Vec<_>>().join(" ");
    let after = |starts: &[&str]| starts.iter().find_map(|p| q.strip_prefix(p));

    if let Some(rest) = after(&["days until ", "days till ", "days til ", "days to ", "how long until ", "how many days until "]) {
        let to = date(rest, today, Near::Next)?;
        let n = to - today;
        return Some(match n {
            0 => Answer { title: "Today".into(), detail: show(to), copy: "0".into() },
            n if n < 0 => Answer { title: format!("{} ago", plural(-n, "day")), detail: show(to), copy: (-n).to_string() },
            n => Answer { title: plural(n, "day"), detail: format!("Until {}", show(to)), copy: n.to_string() },
        });
    }
    if let Some(rest) = after(&["days since ", "how long since ", "how many days since "]) {
        let from = date(rest, today, Near::Last)?;
        let n = today - from;
        return (n >= 0).then(|| Answer { title: plural(n, "day"), detail: format!("Since {}", show(from)), copy: n.to_string() });
    }

    let day = |n: i64| {
        let s = show(n);
        let detail = match n - today {
            0 => "Today".into(),
            1 => "Tomorrow".into(),
            -1 => "Yesterday".into(),
            k if k > 0 => format!("In {}", plural(k, "day")),
            k => format!("{} ago", plural(-k, "day")),
        };
        Some(Answer { title: s.clone(), detail, copy: s })
    };
    if matches!(q.as_str(), "today" | "tomorrow" | "yesterday") {
        return day(date(&q, today, Near::Next)?);
    }
    if let Some(rest) = after(&["what day is ", "what day was ", "what date is "]) {
        let near = if q.starts_with("what day was") { Near::Last } else { Near::Next };
        return day(date(rest, today, near)?);
    }
    if let Some((n, unit)) = q.strip_suffix(" from now").or_else(|| q.strip_suffix(" from today")).and_then(amount) {
        return day(shift(today, n, unit)?);
    }
    if let Some((n, unit)) = q.strip_suffix(" ago").and_then(amount) {
        return day(shift(today, -n, unit)?);
    }
    // `today + 30 days`, `25 dec - 2 weeks`; the sign is the last one, since
    // dates such as 2027-03-14 have dashes too.
    let at = q.rfind(['+', '-'])?;
    let (n, unit) = amount(&q[at + 1..])?;
    let from = date(q[..at].trim(), today, Near::Next)?;
    day(shift(from, if q[at..].starts_with('-') { -n } else { n }, unit)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar() {
        assert_eq!(day_number(1970, 1, 1), Some(0));
        assert_eq!(day_number(2000, 3, 1), Some(11_017));
        assert_eq!(day_number(2027, 2, 29), None);
        // Every day from 1899 to 2101, in order and back again.
        let mut n = day_number(1899, 1, 1).unwrap();
        for y in 1899..=2101 {
            for m in 1..=12 {
                for d in 1..=month_len(y, m) {
                    assert_eq!(day_number(y, m, d), Some(n));
                    assert_eq!(civil(n), (y, m, d));
                    n += 1;
                }
            }
        }
    }

    #[test]
    fn answers() {
        let today = day_number(2026, 12, 28).unwrap();
        let a = |q: &str| answer(q, today).map(|a| a.title);
        let is = |q: &str, want: &str| assert_eq!(a(q).as_deref(), Some(want), "{q}");
        is("today", "Monday, 28 December 2026");
        is("days until 25 dec", "362 days");
        is("days until new year", "4 days");
        is("Days until Christmas?", "362 days");
        is("days until 28 december", "Today");
        is("days to 29 feb", "428 days");
        is("days until 2027-01-01", "4 days");
        is("days until 1.1.2027", "4 days");
        is("days until 25 dec 2026", "3 days ago");
        is("days since christmas", "3 days");
        is("days since sept 1st", "118 days");
        is("today + 30 days", "Wednesday, 27 January 2027");
        is("today+2w", "Monday, 11 January 2027");
        is("2027-01-31 + 1 month", "Sunday, 28 February 2027");
        is("29 feb 2028 + 1 year", "Wednesday, 28 February 2029");
        is("march 14, 2027 - 1 day", "Saturday, 13 March 2027");
        is("3 weeks ago", "Monday, 7 December 2026");
        is("10 days from now", "Thursday, 7 January 2027");
        is("what day is 14 march", "Sunday, 14 March 2027");
        for q in [
            "", "christmas", "days", "days until", "days until rome", "10 - 2", "today - 2", "2027-03-14", "today + 5 km", "days until 31 feb",
            "a-b", "report-3 days", "today + 99999999999 days", "today + 100000 years", "years ago", "days since 2030-01-01", "days until \u{e9}\u{e9} 5",
        ] {
            assert_eq!(a(q), None, "{q}");
        }
    }
}
