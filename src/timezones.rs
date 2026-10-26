//! Outils de fuseaux horaires, formatage localisé et métadonnées d'horloges monde.

use chrono::{DateTime, Datelike, Local, Offset, Timelike, Utc, Weekday};
use chrono_tz::Tz;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Zone {
    Local,
    Tz(Tz),
}

#[derive(Debug, Clone)]
pub struct WorldClock {
    pub label: String,
    pub timezone_id: String,
    pub zone: Zone,
}

/// Informations détaillées calculées pour une horloge à un instant donné.
#[derive(Debug, Clone)]
pub struct ClockSnapshot {
    pub hours_str: String,
    pub minutes_str: String,
    pub seconds_str: String,
    pub am_pm: Option<String>,
    pub date_str: String,
    pub utc_offset_str: String,
    pub relative_offset_str: String,
    pub day_shift_str: String,
    pub is_daytime: bool,
    pub week_number: u32,
    pub day_of_year: u32,
    pub second: u32,
}

pub fn parse_zone(s: &str) -> Option<Zone> {
    if s.eq_ignore_ascii_case("local") {
        return Some(Zone::Local);
    }
    s.parse::<Tz>().ok().map(Zone::Tz)
}

/// Calcule toutes les informations d'affichage pour un fuseau donné.
pub fn snapshot(
    now_utc: DateTime<Utc>,
    zone: &Zone,
    use_24h: bool,
    date_pattern: &str,
    locale: &str,
) -> ClockSnapshot {
    let local_dt = now_utc.with_timezone(&Local);
    let local_offset_secs = local_dt.offset().fix().local_minus_utc();
    let local_date = local_dt.date_naive();

    let (hour24, minute, second, target_date, target_offset_secs, weekday, month, day, year, iso_week, ordinal) =
        match zone {
            Zone::Local => (
                local_dt.hour(),
                local_dt.minute(),
                local_dt.second(),
                local_dt.date_naive(),
                local_offset_secs,
                local_dt.weekday(),
                local_dt.month(),
                local_dt.day(),
                local_dt.year(),
                local_dt.iso_week().week(),
                local_dt.ordinal(),
            ),
            Zone::Tz(tz) => {
                let zdt = now_utc.with_timezone(tz);
                let off = zdt.offset().fix().local_minus_utc();
                (
                    zdt.hour(),
                    zdt.minute(),
                    zdt.second(),
                    zdt.date_naive(),
                    off,
                    zdt.weekday(),
                    zdt.month(),
                    zdt.day(),
                    zdt.year(),
                    zdt.iso_week().week(),
                    zdt.ordinal(),
                )
            }
        };

    let (display_hour, am_pm) = if use_24h {
        (hour24, None)
    } else {
        let period = if hour24 >= 12 { "PM" } else { "AM" };
        let h12 = match hour24 % 12 {
            0 => 12,
            h => h,
        };
        (h12, Some(period.to_string()))
    };

    let hours_str = format!("{:02}", display_hour);
    let minutes_str = format!("{:02}", minute);
    let seconds_str = format!("{:02}", second);

    let date_str = if locale.to_lowercase().starts_with("fr") {
        format_date_fr(weekday, day, month, year, date_pattern)
    } else {
        format_date(now_utc, zone, date_pattern)
    };

    let utc_offset_str = format_utc_offset(target_offset_secs);
    let diff_secs = target_offset_secs - local_offset_secs;
    let relative_offset_str = format_relative_offset(diff_secs, locale);

    let day_diff = (target_date - local_date).num_days();
    let is_fr = locale.to_lowercase().starts_with("fr");
    let day_shift_str = match day_diff {
        0 => {
            if is_fr {
                "Aujourd'hui".to_string()
            } else {
                "Today".to_string()
            }
        }
        1 => {
            if is_fr {
                "Demain".to_string()
            } else {
                "Tomorrow".to_string()
            }
        }
        -1 => {
            if is_fr {
                "Hier".to_string()
            } else {
                "Yesterday".to_string()
            }
        }
        d if d > 0 => format!("+{}j", d),
        d => format!("{}j", d),
    };

    let is_daytime = (6..20).contains(&hour24);

    ClockSnapshot {
        hours_str,
        minutes_str,
        seconds_str,
        am_pm,
        date_str,
        utc_offset_str,
        relative_offset_str,
        day_shift_str,
        is_daytime,
        week_number: iso_week,
        day_of_year: ordinal,
        second,
    }
}

fn format_utc_offset(offset_secs: i32) -> String {
    let sign = if offset_secs >= 0 { '+' } else { '-' };
    let abs = offset_secs.abs();
    let hours = abs / 3600;
    let mins = (abs % 3600) / 60;
    format!("UTC{}{:02}:{:02}", sign, hours, mins)
}

fn format_relative_offset(diff_secs: i32, locale: &str) -> String {
    let is_fr = locale.to_lowercase().starts_with("fr");
    if diff_secs == 0 {
        return if is_fr {
            "Même heure".to_string()
        } else {
            "Same time".to_string()
        };
    }
    let sign = if diff_secs > 0 { '+' } else { '-' };
    let abs = diff_secs.abs();
    let hours = abs / 3600;
    let mins = (abs % 3600) / 60;
    if mins == 0 {
        format!("{}{}h", sign, hours)
    } else {
        format!("{}{}h{:02}", sign, hours, mins)
    }
}

fn format_date_fr(weekday: Weekday, day: u32, month: u32, year: i32, pattern: &str) -> String {
    let day_full = match weekday {
        Weekday::Mon => "Lundi",
        Weekday::Tue => "Mardi",
        Weekday::Wed => "Mercredi",
        Weekday::Thu => "Jeudi",
        Weekday::Fri => "Vendredi",
        Weekday::Sat => "Samedi",
        Weekday::Sun => "Dimanche",
    };
    let day_short = match weekday {
        Weekday::Mon => "Lun.",
        Weekday::Tue => "Mar.",
        Weekday::Wed => "Mer.",
        Weekday::Thu => "Jeu.",
        Weekday::Fri => "Ven.",
        Weekday::Sat => "Sam.",
        Weekday::Sun => "Dim.",
    };
    let month_full = match month {
        1 => "Janvier",
        2 => "Février",
        3 => "Mars",
        4 => "Avril",
        5 => "Mai",
        6 => "Juin",
        7 => "Juillet",
        8 => "Août",
        9 => "Septembre",
        10 => "Octobre",
        11 => "Novembre",
        12 => "Décembre",
        _ => "",
    };
    let month_short = match month {
        1 => "Janv.",
        2 => "Févr.",
        3 => "Mars",
        4 => "Avr.",
        5 => "Mai",
        6 => "Juin",
        7 => "Juil.",
        8 => "Août",
        9 => "Sept.",
        10 => "Oct.",
        11 => "Nov.",
        12 => "Déc.",
        _ => "",
    };

    // Remplacement par jetons pour éviter les collisions de sous-chaînes
    let mut out = pattern.to_string();
    out = out.replace("EEEE", "{DAY_FULL}");
    out = out.replace("EEE", "{DAY_SHORT}");
    out = out.replace("MMMM", "{MONTH_FULL}");
    out = out.replace("MMM", "{MONTH_SHORT}");
    out = out.replace("MM", "{MONTH_NUM}");
    out = out.replace("dd", "{DAY_PAD}");
    out = out.replace("d", "{DAY_NUM}");
    out = out.replace("yyyy", "{YEAR}");

    out.replace("{DAY_FULL}", day_full)
        .replace("{DAY_SHORT}", day_short)
        .replace("{MONTH_FULL}", month_full)
        .replace("{MONTH_SHORT}", month_short)
        .replace("{MONTH_NUM}", &format!("{:02}", month))
        .replace("{DAY_PAD}", &format!("{:02}", day))
        .replace("{DAY_NUM}", &format!("{}", day))
        .replace("{YEAR}", &format!("{}", year))
}

pub fn format_date(now_utc: DateTime<Utc>, zone: &Zone, pattern: &str) -> String {
    let chrono_pattern = map_date_pattern(pattern);
    match zone {
        Zone::Local => now_utc.with_timezone(&Local).format(&chrono_pattern).to_string(),
        Zone::Tz(tz) => now_utc.with_timezone(tz).format(&chrono_pattern).to_string(),
    }
}

fn map_date_pattern(p: &str) -> String {
    p.replace("EEEE", "%A")
        .replace("EEE", "%a")
        .replace("MMMM", "%B")
        .replace("MMM", "%b")
        .replace("MM", "%m")
        .replace("dd", "%d")
        .replace("d", "%e")
        .replace("yyyy", "%Y")
}

/// Catalogue de villes mondiales populaires pour l'ajout rapide dans l'UI.
pub const PRESET_CITIES: &[(&str, &str)] = &[
    ("Paris", "Europe/Paris"),
    ("Londres", "Europe/London"),
    ("New York", "America/New_York"),
    ("Tokyo", "Asia/Tokyo"),
    ("Sydney", "Australia/Sydney"),
    ("Dubaï", "Asia/Dubai"),
    ("Los Angeles", "America/Los_Angeles"),
    ("Singapour", "Asia/Singapore"),
    ("Séoul", "Asia/Seoul"),
    ("Montréal", "America/Toronto"),
    ("São Paulo", "America/Sao_Paulo"),
    ("La Réunion", "Indian/Reunion"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_snapshot_fr_localization() {
        let dt = Utc.with_ymd_and_hms(2026, 10, 26, 14, 15, 30).unwrap();
        let zone = parse_zone("Europe/Paris").unwrap();
        let snap = snapshot(dt, &zone, true, "EEEE d MMMM yyyy", "fr-FR");
        assert!(snap.date_str.contains("Lundi"));
        assert!(snap.date_str.contains("Octobre"));
        assert!(snap.date_str.contains("2026"));
        assert_eq!(snap.minutes_str, "15");
        assert_eq!(snap.seconds_str, "30");
    }

    #[test]
    fn test_preset_cities_valid_iana() {
        for (_, tz_id) in PRESET_CITIES {
            assert!(
                parse_zone(tz_id).is_some(),
                "Fuseau IANA invalide dans PRESET_CITIES: {}",
                tz_id
            );
        }
    }
}

