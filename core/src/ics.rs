//! Lessenrooster uit een ICS-agenda (link of bestand), bv. een rooster dat je school als
//! "agenda exporteren / abonneren" aanbiedt. We lezen alleen titel, plaats en tijden.
//! Tijden zonder tijdzone of met TZID behandelen we als lokale tijd; tijden met Z (UTC)
//! zetten we om met de opgegeven tijdzone-verschuiving.
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Local {
    /// Dagnummer sinds 1970-01-01.
    pub day: i64,
    /// Minuten sinds middernacht.
    pub min: i64,
}

impl Local {
    pub fn total(&self) -> i64 {
        self.day * 1440 + self.min
    }
    pub fn from_total(t: i64) -> Self {
        Self { day: t.div_euclid(1440), min: t.rem_euclid(1440) }
    }
    pub fn iso(&self) -> String {
        let (y, m, d) = civil(self.day);
        format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:00", self.min / 60, self.min % 60)
    }
}

/// Dagnummer → (jaar, maand, dag). Howard Hinnant.
pub fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[derive(Debug, Clone, Default)]
struct Rule {
    daily: bool,
    interval: i64,
    count: Option<i64>,
    until: Option<i64>,
    byday: Vec<i64>, // 0 = maandag
}

#[derive(Debug, Clone)]
struct Event {
    start: Local,
    dur: i64,
    summary: String,
    location: String,
    rule: Option<Rule>,
    exdates: Vec<i64>,
    all_day: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Occurrence {
    /// Lokale tijd, bv. "2026-11-26T08:30:00".
    pub start: String,
    pub end: String,
    pub summary: String,
    pub location: String,
}

fn unescape(s: &str) -> String {
    s.replace("\\n", " ").replace("\\N", " ").replace("\\,", ",").replace("\\;", ";").replace("\\\\", "\\").trim().to_string()
}

/// "20260901T083000Z", "20260901T083000" of "20260901" → (lokale tijd, hele dag?).
fn parse_dt(value: &str, tz_offset_min: i64) -> Option<(Local, bool)> {
    let v = value.trim();
    let num = |a: usize, b: usize| v.get(a..b)?.parse::<i64>().ok();
    let day = days_from_civil(num(0, 4)?, num(4, 6)?, num(6, 8)?);
    if v.len() == 8 {
        return Some((Local { day, min: 0 }, true));
    }
    if v.as_bytes().get(8) != Some(&b'T') {
        return None;
    }
    let min = num(9, 11)? * 60 + num(11, 13)?;
    let t = Local { day, min };
    Some((if v.ends_with('Z') { Local::from_total(t.total() + tz_offset_min) } else { t }, false))
}

fn weekday(day: i64) -> i64 {
    (day + 3).rem_euclid(7) // 1970-01-01 was een donderdag
}

/// Leest de agenda. `tz_offset_min` = minuten t.o.v. UTC (Brussel in de winter: +60).
fn parse(ics: &str, tz_offset_min: i64) -> Vec<Event> {
    // Regels die met een spatie beginnen horen bij de vorige regel (RFC 5545 "folding").
    let mut lines: Vec<String> = Vec::new();
    for raw in ics.replace("\r\n", "\n").split('\n') {
        if (raw.starts_with(' ') || raw.starts_with('\t')) && !lines.is_empty() {
            lines.last_mut().unwrap().push_str(&raw[1..]);
        } else {
            lines.push(raw.to_string());
        }
    }
    let mut out = Vec::new();
    let mut cur: Option<(Option<(Local, bool)>, Option<Local>, Option<i64>, String, String, Option<Rule>, Vec<i64>)> = None;
    for line in lines {
        if line == "BEGIN:VEVENT" {
            cur = Some((None, None, None, String::new(), String::new(), None, vec![]));
            continue;
        }
        if line == "END:VEVENT" {
            if let Some((Some((start, all_day)), end, dur, summary, location, rule, exdates)) = cur.take() {
                let dur = dur.or_else(|| end.map(|e| e.total() - start.total())).unwrap_or(if all_day { 1440 } else { 60 }).max(0);
                out.push(Event { start, dur, summary, location, rule, exdates, all_day });
            }
            continue;
        }
        let Some(ev) = cur.as_mut() else { continue };
        let Some((key, value)) = line.split_once(':') else { continue };
        let name = key.split(';').next().unwrap_or("").to_uppercase();
        match name.as_str() {
            "DTSTART" => ev.0 = parse_dt(value, tz_offset_min),
            "DTEND" => ev.1 = parse_dt(value, tz_offset_min).map(|x| x.0),
            "DURATION" => {
                let v = value.trim_start_matches(['P', 'T']);
                let mut total = 0;
                let mut n = String::new();
                for c in v.chars() {
                    match c {
                        '0'..='9' => n.push(c),
                        'D' => { total += n.parse::<i64>().unwrap_or(0) * 1440; n.clear(); }
                        'H' => { total += n.parse::<i64>().unwrap_or(0) * 60; n.clear(); }
                        'M' => { total += n.parse::<i64>().unwrap_or(0); n.clear(); }
                        _ => n.clear(),
                    }
                }
                ev.2 = Some(total);
            }
            "SUMMARY" => ev.3 = unescape(value),
            "LOCATION" => ev.4 = unescape(value),
            "EXDATE" => ev.6.extend(value.split(',').filter_map(|v| parse_dt(v, tz_offset_min)).map(|(l, _)| l.day)),
            "RRULE" => {
                let mut r = Rule { interval: 1, ..Default::default() };
                let mut ok = false;
                for part in value.split(';') {
                    let Some((k, v)) = part.split_once('=') else { continue };
                    match k {
                        "FREQ" => { ok = v == "WEEKLY" || v == "DAILY"; r.daily = v == "DAILY"; }
                        "INTERVAL" => r.interval = v.parse().unwrap_or(1).max(1),
                        "COUNT" => r.count = v.parse().ok(),
                        "UNTIL" => r.until = parse_dt(v, tz_offset_min).map(|x| x.0.day),
                        "BYDAY" => r.byday = v.split(',').filter_map(|d| ["MO", "TU", "WE", "TH", "FR", "SA", "SU"].iter().position(|x| d.ends_with(x)).map(|p| p as i64)).collect(),
                        _ => {}
                    }
                }
                if ok {
                    ev.5 = Some(r);
                }
            }
            _ => {}
        }
    }
    out
}

/// Alle lessen tussen `from` en `to` (lokale tijd), gesorteerd. Hele-dag-items slaan we over.
pub fn occurrences(ics: &str, tz_offset_min: i64, from: Local, to: Local) -> Vec<Occurrence> {
    let mut out = Vec::new();
    for e in parse(ics, tz_offset_min).into_iter().filter(|e| !e.all_day) {
        let mut push = |start: Local| {
            let end = Local::from_total(start.total() + e.dur);
            if end > from && start < to && !e.exdates.contains(&start.day) {
                out.push(Occurrence { start: start.iso(), end: end.iso(), summary: e.summary.clone(), location: e.location.clone() });
            }
        };
        match &e.rule {
            None => push(e.start),
            Some(r) => {
                let mut n = 0;
                let step = if r.daily { 1 } else { 7 } * r.interval;
                let days: Vec<i64> = if !r.daily && !r.byday.is_empty() { r.byday.clone() } else { vec![weekday(e.start.day)] };
                let week0 = e.start.day - weekday(e.start.day);
                let mut base = if r.daily { e.start.day } else { week0 };
                // Maximaal 3 jaar vooruit rekenen.
                while base <= to.day && base <= e.start.day + 1100 {
                    let candidates: Vec<i64> = if r.daily { vec![base] } else { days.iter().map(|d| base + d).collect() };
                    for d in candidates {
                        if d < e.start.day || r.until.is_some_and(|u| d > u) {
                            continue;
                        }
                        n += 1;
                        if r.count.is_some_and(|c| n > c) {
                            break;
                        }
                        push(Local { day: d, min: e.start.min });
                    }
                    if r.count.is_some_and(|c| n >= c) || r.until.is_some_and(|u| base > u) {
                        break;
                    }
                    base += step;
                }
            }
        }
    }
    out.sort_by(|a, b| a.start.cmp(&b.start));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICS: &str = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nDTSTART;TZID=Europe/Brussels:20260907T083000\r\nDTEND;TZID=Europe/Brussels:20260907T103000\r\nRRULE:FREQ=WEEKLY;BYDAY=MO,TH;UNTIL=20261220T000000Z\r\nEXDATE;TZID=Europe/Brussels:20261102T083000\r\nSUMMARY:Netwerken\\, theorie\r\nLOCATION:Lokaal B.2.\r\n 14\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20261126T130000Z\r\nDURATION:PT1H30M\r\nSUMMARY:Cybersecurity\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20261126\r\nSUMMARY:Vrije dag\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    fn at(y: i64, m: i64, d: i64, h: i64, mi: i64) -> Local {
        Local { day: days_from_civil(y, m, d), min: h * 60 + mi }
    }

    #[test]
    fn dates_roundtrip() {
        assert_eq!(civil(days_from_civil(2026, 11, 26)), (2026, 11, 26));
        assert_eq!(weekday(days_from_civil(2026, 11, 26)), 3, "donderdag");
        assert_eq!(at(2026, 11, 26, 8, 30).iso(), "2026-11-26T08:30:00");
    }

    #[test]
    fn weekly_lessons_with_exceptions_and_utc_events() {
        let week = occurrences(ICS, 60, at(2026, 11, 23, 0, 0), at(2026, 11, 30, 0, 0));
        let s: Vec<(&str, &str)> = week.iter().map(|o| (o.start.as_str(), o.summary.as_str())).collect();
        assert_eq!(
            s,
            [
                ("2026-11-23T08:30:00", "Netwerken, theorie"),
                ("2026-11-26T08:30:00", "Netwerken, theorie"),
                ("2026-11-26T14:00:00", "Cybersecurity"),
            ],
            "{week:?}"
        );
        assert_eq!(week[0].location, "Lokaal B.2.14", "gevouwen regel");
        assert_eq!(week[2].end, "2026-11-26T15:30:00");
        let ex = occurrences(ICS, 60, at(2026, 11, 2, 0, 0), at(2026, 11, 3, 0, 0));
        assert!(ex.is_empty(), "EXDATE op 2 november");
        assert!(occurrences(ICS, 60, at(2027, 1, 4, 0, 0), at(2027, 1, 11, 0, 0)).is_empty(), "na UNTIL");
    }

    #[test]
    fn garbage_is_ignored() {
        assert!(occurrences("hallo", 0, at(2026, 1, 1, 0, 0), at(2027, 1, 1, 0, 0)).is_empty());
        let bad = "BEGIN:VEVENT\nDTSTART:kapot\nSUMMARY:x\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20260101T100000\nRRULE:FREQ=DAILY;COUNT=3\nSUMMARY:y\nEND:VEVENT";
        let o = occurrences(bad, 0, at(2026, 1, 1, 0, 0), at(2026, 2, 1, 0, 0));
        assert_eq!(o.len(), 3);
    }
}
