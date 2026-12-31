//! Today's dates and prayer times, in the shape the interface shows them.
use chrono::{Datelike, Duration, NaiveDate};
use riwaq_core::{dates, prayer, zone};
use serde::Serialize;

#[derive(Serialize)]
pub struct Facts {
    date: String,
    hd: u8,
    month: String,
    year: i32,
    span: String,
    /// The Gregorian day on which this Hijri month began, after the local adjustment.
    first: String,
    len: u8,
    ram: u32,
    ramy: i32,
    pr: Vec<(&'static str, String)>,
    /// The end of sehri and the time of iftar, today and tomorrow.
    fast: Vec<(String, String)>,
    /// The day of the Islamic calendar, if today is one, and how far into it we are.
    occ: Option<(&'static str, u32)>,
    /// When dawn, morning, sunset and night begin.
    mo: Vec<(&'static str, String)>,
}

pub fn today(adjust: i8, lat: f64, lon: f64, tz: &str) -> Facts {
    let now = zone::now(tz);
    on(now.date_naive(), adjust, lat, lon, now.offset().local_minus_utc() / 60)
}

fn on(day: NaiveDate, adjust: i8, lat: f64, lon: f64, offset: i32) -> Facts {
    let (hd, hm, year) = dates::hijri(day, adjust);
    let first = day - Duration::days(hd as i64 - 1);
    let len = if dates::hijri(first + Duration::days(29), adjust).1 == hm { 30 } else { 29 };
    let last = first + Duration::days(len as i64 - 1);
    let span = match (first.year() == last.year(), first.month() == last.month()) {
        (true, true) => first.format("%B %Y").to_string(),
        (true, false) => format!("{} to {}", first.format("%B"), last.format("%B %Y")),
        _ => format!("{} to {}", first.format("%B %Y"), last.format("%B %Y")),
    };
    let label = dates::hijri_label(day, adjust);
    let month = label.split_once(' ').and_then(|(_, r)| r.rsplit_once(' ')).map(|(m, _)| m.to_string()).unwrap_or_default();
    let (ram, ramy) = dates::days_to_ramadan(day, adjust);
    let clock = |t: u16| format!("{:02}:{:02}", t / 60, t % 60);
    let pr = ["Fajr", "Dhuhr", "Asr", "Maghrib", "Isha"]
        .into_iter()
        .zip(prayer::times(day, lat, lon, offset))
        .filter_map(|(n, t)| t.map(|t| (n, clock(t))))
        .collect();
    let fast = [day, day + Duration::days(1)].into_iter().filter_map(|d| prayer::fasting(d, 0, lat, lon, offset)).map(|(a, b, _)| (clock(a), clock(b))).collect();
    let mo = prayer::moments(day, lat, lon, offset).map(|(n, t)| (n, clock(t))).to_vec();
    Facts { occ: dates::occasion(day, adjust), mo, date: day.format("%A, %-d %B").to_string(), hd, month, year, span, first: first.to_string(), len, ram, ramy, pr, fast }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_the_design() {
        let f = on(NaiveDate::from_ymd_opt(2026, 12, 23).unwrap(), 0, 23.81, 90.41, 360);
        assert_eq!((f.date.as_str(), f.hd, f.month.as_str(), f.year), ("Wednesday, 23 December", 14, "Rajab", 1448));
        assert_eq!((f.first.as_str(), f.span.as_str(), f.ram), ("2026-12-10", "December 2026 to January 2027", 47));
        assert_eq!((f.pr.len(), f.mo.len(), f.occ), (5, 4, Some(("white", 1))));
    }
}
