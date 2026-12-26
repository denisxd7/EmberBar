//! Small things worked out from what's typed: unit conversion (`10 km to mi`),
//! durations for timers (`1h30m tea`) and website addresses (`github.com`).

/// (names, what it measures, size in that measure's base unit)
const UNITS: &[(&[&str], &str, f64)] = &[
    (&["mm", "millimeter", "millimeters", "millimetre", "millimetres"], "length", 0.001),
    (&["cm", "centimeter", "centimeters", "centimetre", "centimetres"], "length", 0.01),
    (&["m", "meter", "meters", "metre", "metres"], "length", 1.0),
    (&["km", "kilometer", "kilometers", "kilometre", "kilometres"], "length", 1000.0),
    (&["in", "inch", "inches"], "length", 0.0254),
    (&["ft", "foot", "feet"], "length", 0.3048),
    (&["yd", "yard", "yards"], "length", 0.9144),
    (&["mi", "mile", "miles"], "length", 1609.344),
    (&["mg", "milligram", "milligrams"], "mass", 1e-6),
    (&["g", "gram", "grams"], "mass", 0.001),
    (&["kg", "kilo", "kilos", "kilogram", "kilograms"], "mass", 1.0),
    (&["t", "tonne", "tonnes"], "mass", 1000.0),
    (&["oz", "ounce", "ounces"], "mass", 0.028349523125),
    (&["lb", "lbs", "pound", "pounds"], "mass", 0.45359237),
    (&["ml", "milliliter", "milliliters", "millilitre", "millilitres"], "volume", 0.001),
    (&["l", "liter", "liters", "litre", "litres"], "volume", 1.0),
    (&["cup", "cups"], "volume", 0.2365882365),
    (&["pt", "pint", "pints"], "volume", 0.473176473),
    (&["gal", "gallon", "gallons"], "volume", 3.785411784),
    (&["kmh", "km/h", "kph"], "speed", 1.0 / 3.6),
    (&["mph", "mi/h"], "speed", 0.44704),
    (&["m/s", "mps"], "speed", 1.0),
    (&["kn", "knot", "knots"], "speed", 1852.0 / 3600.0),
    (&["b", "byte", "bytes"], "data", 1.0),
    (&["kb"], "data", 1e3),
    (&["mb"], "data", 1e6),
    (&["gb"], "data", 1e9),
    (&["tb"], "data", 1e12),
    (&["kib"], "data", 1024.0),
    (&["mib"], "data", 1048576.0),
    (&["gib"], "data", 1073741824.0),
    (&["tib"], "data", 1099511627776.0),
    (&["s", "sec", "secs", "second", "seconds"], "time", 1.0),
    (&["min", "mins", "minute", "minutes"], "time", 60.0),
    (&["h", "hr", "hrs", "hour", "hours"], "time", 3600.0),
    (&["day", "days"], "time", 86400.0),
    (&["week", "weeks"], "time", 604800.0),
];

/// "72.5", and "1,5" the way much of Europe writes 1.5; "1,000" is a thousand.
fn number(s: &str) -> Option<f64> {
    let decimal_comma = s.matches(',').count() == 1 && !s.contains('.') && s.split(',').nth(1).is_some_and(|d| d.len() != 3);
    let s = if decimal_comma { s.replace(',', ".") } else { s.replace(',', "") };
    s.parse().ok().filter(|v: &f64| v.is_finite())
}

/// Split "10km" into its number and what follows.
fn leading_number(s: &str) -> Option<(f64, &str)> {
    let end = s
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || c == ',' || (i == 0 && c == '-')))
        .map_or(s.len(), |(i, _)| i);
    Some((number(&s[..end])?, s[end..].trim()))
}

fn temperature(u: &str) -> Option<char> {
    match u.trim_start_matches('\u{B0}') {
        "c" | "celsius" => Some('C'),
        "f" | "fahrenheit" => Some('F'),
        "k" | "kelvin" => Some('K'),
        _ => None,
    }
}

/// `10 km to mi`: the answer as (number, unit).
pub fn units(q: &str) -> Option<(String, String)> {
    let q = q.trim().to_lowercase();
    let (v, rest) = leading_number(&q)?;
    let words: Vec<&str> = rest.split_whitespace().collect();
    let [from, "to" | "in" | "as", to] = words[..] else { return None };
    if let (Some(a), Some(b)) = (temperature(from), temperature(to)) {
        let c = match a {
            'F' => (v - 32.0) / 1.8,
            'K' => v - 273.15,
            _ => v,
        };
        let r = match b {
            'F' => c * 1.8 + 32.0,
            'K' => c + 273.15,
            _ => c,
        };
        return Some((tidy(r), if b == 'K' { "K".into() } else { format!("\u{B0}{b}") }));
    }
    let find = |u: &str| UNITS.iter().find(|(names, ..)| names.contains(&u));
    let (a, b) = (find(from)?, find(to)?);
    (a.1 == b.1).then(|| (tidy(v * a.2 / b.2), to.to_string()))
}

/// Four decimals are plenty, except for numbers too small to show in them.
fn tidy(v: f64) -> String {
    let v = if v.abs() >= 0.1 { (v * 1e4).round() / 1e4 } else { v };
    emberbar_core::calc::format(if v == 0.0 { 0.0 } else { v })
}

/// `1h30m tea`, `10 min tea` or `10 tea` (minutes): seconds and the label.
pub fn duration(args: &str) -> Option<(u64, String)> {
    let unit = |u: &str| match u {
        "s" | "sec" | "secs" | "second" | "seconds" => Some(1.0),
        "m" | "min" | "mins" | "minute" | "minutes" => Some(60.0),
        "h" | "hr" | "hrs" | "hour" | "hours" => Some(3600.0),
        _ => None,
    };
    // "1h30m" as one word.
    let packed = |w: &str| {
        let mut rest = w;
        let mut total = 0.0;
        while !rest.is_empty() {
            let (n, tail) = leading_number(rest)?;
            let end = tail.find(|c: char| !c.is_alphabetic()).unwrap_or(tail.len());
            total += n * unit(&tail[..end])?;
            rest = &tail[end..];
        }
        Some(total)
    };
    let words: Vec<&str> = args.split_whitespace().collect();
    let (mut i, mut total) = (0, 0.0);
    while let Some(w) = words.get(i) {
        let w = w.to_lowercase();
        if let Some(t) = packed(&w) {
            total += t;
            i += 1;
        } else if let Some(n) = number(&w) {
            if let Some(u) = words.get(i + 1).and_then(|u| unit(&u.to_lowercase())) {
                total += n * u;
                i += 2;
            } else if i == 0 {
                total = n * 60.0;
                i = 1;
                break;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    (1.0..=86_400.0).contains(&total).then(|| (total.round() as u64, words[i..].join(" ")))
}

/// "1 h 30 min", "45 s".
pub fn span(secs: u64) -> String {
    let parts = [(secs / 3600, "h"), (secs / 60 % 60, "min"), (secs % 60, "s")];
    let s: Vec<String> = parts.iter().filter(|(n, _)| *n > 0).map(|(n, u)| format!("{n} {u}")).collect();
    if s.is_empty() { "now".into() } else { s.join(" ") }
}

/// A typed website address, ready to open. Endings that are also common file
/// types (`main.rs`, `notes.md`, `build.sh`) don't count.
pub fn website(q: &str) -> Option<String> {
    const ENDINGS: &[&str] = &[
        "com", "org", "net", "io", "dev", "app", "ai", "gg", "tv", "me", "co", "info", "biz", "xyz", "online", "site", "store", "shop",
        "tech", "cloud", "edu", "gov", "eu", "uk", "us", "ca", "au", "nz", "ie", "ro", "de", "fr", "es", "it", "nl", "be", "at", "ch",
        "se", "no", "dk", "fi", "cz", "sk", "hu", "gr", "pt", "bg", "in", "jp", "kr", "br", "mx",
    ];
    let q = q.trim();
    if q.is_empty() || q.contains(|c: char| c.is_whitespace() || c == '\\' || c == '@') {
        return None;
    }
    let lower = q.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://")) {
        return (!rest.is_empty()).then(|| q.to_string());
    }
    let host = lower.split(['/', '?', '#']).next()?;
    let (host, port) = host.split_once(':').map_or((host, None), |(h, p)| (h, Some(p)));
    if port.is_some_and(|p| p.parse::<u16>().is_err()) {
        return None;
    }
    if host == "localhost" && (port.is_some() || lower.len() > host.len()) {
        return Some(format!("http://{q}"));
    }
    let labels: Vec<&str> = host.split('.').collect();
    let ok = labels.len() >= 2
        && labels.iter().all(|l| !l.is_empty() && l.chars().all(|c| c.is_alphanumeric() || c == '-'))
        && ENDINGS.contains(labels.last()?);
    ok.then(|| format!("https://{q}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts() {
        let u = |q: &str| units(q).map(|(n, u)| format!("{n} {u}"));
        assert_eq!(u("10 km to mi").as_deref(), Some("6.2137 mi"));
        assert_eq!(u("5in in cm").as_deref(), Some("12.7 cm"));
        assert_eq!(u("72 F to C").as_deref(), Some("22.2222 \u{B0}C"));
        assert_eq!(u("-40 c to f").as_deref(), Some("-40 \u{B0}F"));
        assert_eq!(u("1,5 kg to g").as_deref(), Some("1500 g"));
        assert_eq!(u("1,000 m to km").as_deref(), Some("1 km"));
        assert_eq!(u("5 gb to mb").as_deref(), Some("5000 mb"));
        assert_eq!(u("1 mm to km").as_deref(), Some("0.000001 km"));
        for q in ["10 km to kg", "km to mi", "10 km", "3 days in rome", "10 to 5", ""] {
            assert_eq!(u(q), None, "{q}");
        }
    }

    #[test]
    fn durations() {
        let d = |s: &str, secs: u64, label: &str| assert_eq!(duration(s), Some((secs, label.to_string())), "{s}");
        d("10", 600, "");
        d("10 tea", 600, "tea");
        d("10m 5 eggs", 600, "5 eggs");
        d("1h30m Call Mum", 5400, "Call Mum");
        d("1 hour 5 min", 3900, "");
        d("90s", 90, "");
        d("1.5h", 5400, "");
        for s in ["", "tea", "0", "-5", "48h", "10x"] {
            assert_eq!(duration(s), None, "{s}");
        }
        assert_eq!(span(5400), "1 h 30 min");
        assert_eq!(span(45), "45 s");
    }

    #[test]
    fn websites() {
        let w = |q: &str| website(q);
        assert_eq!(w("github.com").as_deref(), Some("https://github.com"));
        assert_eq!(w("GitHub.com/Kryzern?tab=A").as_deref(), Some("https://GitHub.com/Kryzern?tab=A"));
        assert_eq!(w("localhost:3000").as_deref(), Some("http://localhost:3000"));
        assert_eq!(w("http://x.y/z").as_deref(), Some("http://x.y/z"));
        for q in ["main.rs", "notes.md", "report.pdf", "3.14", "github", "localhost", "a@b.com", ".com", "a..com", "x.com:abc", "ext:com", "hi x.com"] {
            assert_eq!(w(q), None, "{q}");
        }
    }
}
