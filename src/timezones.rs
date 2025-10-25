//! Outils de fuseaux horaires et formatage

use chrono::{Local, TimeZone, Utc, DateTime};
use chrono_tz::Tz;

#[derive(Debug, Clone)]
pub enum Zone {
    Local,
    Tz(Tz),
}

#[derive(Debug, Clone)]
pub struct WorldClock {
    pub label: String,
    pub zone: Zone,
}

pub fn parse_zone(s: &str) -> Option<Zone> {
    if s.eq_ignore_ascii_case("local") { return Some(Zone::Local); }
    s.parse::<Tz>().ok().map(Zone::Tz)
}

pub fn now_in_zone(zone: &Zone) -> DateTime<Utc> {
    match zone {
        Zone::Local => Local::now().with_timezone(&Utc),
        Zone::Tz(tz) => tz.from_utc_datetime(&Utc::now().naive_utc()).with_timezone(&Utc),
    }
}

pub fn format_time(now_utc: DateTime<Utc>, zone: &Zone, use_24h: bool, show_seconds: bool) -> String {
    let fmt = match (use_24h, show_seconds) {
        (true, true) => "%H:%M:%S",
        (true, false) => "%H:%M",
        (false, true) => "%I:%M:%S %p",
        (false, false) => "%I:%M %p",
    };
    match zone {
        Zone::Local => now_utc.with_timezone(&Local).format(fmt).to_string(),
        Zone::Tz(tz) => now_utc.with_timezone(tz).format(fmt).to_string(),
    }
}

pub fn format_date(now_utc: DateTime<Utc>, zone: &Zone, pattern: &str) -> String {
    let chrono_pattern = map_date_pattern(pattern);
    match zone {
        Zone::Local => now_utc.with_timezone(&Local).format(&chrono_pattern).to_string(),
        Zone::Tz(tz) => now_utc.with_timezone(tz).format(&chrono_pattern).to_string(),
    }
}

// Mapping simple des patterns CLDR-ish vers chrono
fn map_date_pattern(p: &str) -> String {
    p.replace("EEEE", "%A")
        .replace("EEE", "%a")
        .replace("MMMM", "%B")
        .replace("MMM", "%b")
        .replace("MM", "%m")
        .replace("dd", "%d")
        .replace("yyyy", "%Y")
}
