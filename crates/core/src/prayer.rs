//! Prayer times from the sun's position. Fajr and Isha at 18 degrees, Asr by the Hanafi rule,
//! which is the University of Islamic Sciences, Karachi convention.
use chrono::{Datelike, NaiveDate};

pub const NAMES: [&str; 5] = ["Fajr", "Dhuhr", "Asr", "Maghrib", "Isha"];

/// Minutes after local midnight, in the order of `NAMES`. `None` where the sun never reaches the angle.
pub fn times(date: NaiveDate, lat: f64, lon: f64, utc_offset_min: i32) -> [Option<u16>; 5] {
    let jd = date.num_days_from_ce() as f64 + 1721424.5;
    let noon = |t: f64| {
        let (_, eq) = sun(jd + t - lon / 360.0);
        12.0 + utc_offset_min as f64 / 60.0 - lon / 15.0 - eq
    };
    // two passes: the sun moves a little between noon and the prayer itself
    let at = |alt: &dyn Fn(f64) -> f64, sign: f64, guess: f64| -> Option<f64> {
        let mut t = guess;
        for _ in 0..3 {
            let (d, _) = sun(jd + (t - utc_offset_min as f64 / 60.0) / 24.0);
            let (l, a) = (lat.to_radians(), alt(d).to_radians());
            let c = (a.sin() - l.sin() * d.sin()) / (l.cos() * d.cos());
            if !(-1.0..=1.0).contains(&c) {
                return None;
            }
            t = noon(t / 24.0) + sign * c.acos().to_degrees() / 15.0;
        }
        Some(t)
    };
    let asr = |d: f64| (1.0 / (2.0 + (lat.to_radians() - d).abs().tan())).atan().to_degrees();
    let m = |t: Option<f64>| t.map(|h| ((h * 60.0).round() as i32).rem_euclid(1440) as u16);
    [
        m(at(&|_| -18.0, -1.0, 5.0)),
        // one minute after the sun crosses the meridian
        m(Some(noon(0.5) + 1.0 / 60.0)),
        m(at(&asr, 1.0, 15.0)),
        m(at(&|_| -0.833, 1.0, 18.0)),
        m(at(&|_| -18.0, 1.0, 19.0)),
    ]
}

/// Minutes after midnight at which dawn, morning, sunset and night begin: Fajr, sunrise, Maghrib and Isha.
/// Where the sun never gets there, a clock time stands in.
pub fn moments(date: NaiveDate, lat: f64, lon: f64, off: i32) -> [(&'static str, u16); 4] {
    let t = times(date, lat, lon, off);
    let sunset = t[3].unwrap_or(1080);
    // sunrise is as far before noon as sunset is after it
    let sunrise = t[1].filter(|_| t[3].is_some()).map_or(360, |n| (2 * n as i32 - 2 - sunset as i32).rem_euclid(1440) as u16);
    let night = t[4].filter(|n| *n > sunset).unwrap_or((sunset + 80).min(1439));
    [("fajr", t[0].filter(|f| *f < sunrise).unwrap_or(sunrise.saturating_sub(80))), ("morning", sunrise), ("maghrib", sunset), ("night", night)]
}

/// The next prayer after `minute`. After Isha this is tomorrow's Fajr.
pub fn next(date: NaiveDate, minute: u16, lat: f64, lon: f64, off: i32) -> Option<(&'static str, u16)> {
    let today = times(date, lat, lon, off);
    for (i, t) in today.iter().enumerate() {
        if let Some(t) = t {
            if *t > minute {
                return Some((NAMES[i], *t));
            }
        }
    }
    let tomorrow = times(date.succ_opt()?, lat, lon, off);
    tomorrow[0].map(|t| (NAMES[0], t))
}

/// The care Bangladesh's timetables take at both ends of a fast, in minutes.
pub const CARE: i32 = 3;

/// The end of sehri and the time of iftar that come next, and whether they are tomorrow's. Each is moved to the careful side.
pub fn fasting(date: NaiveDate, minute: u16, lat: f64, lon: f64, off: i32) -> Option<(u16, u16, bool)> {
    let on = |d| {
        let t = times(d, lat, lon, off);
        Some(((t[0]? as i32 - CARE).rem_euclid(1440) as u16, (t[3]? as i32 + CARE).rem_euclid(1440) as u16))
    };
    let (a, b) = on(date)?;
    if minute <= b {
        return Some((a, b, false));
    }
    on(date.succ_opt()?).map(|(a, b)| (a, b, true))
}

/// Declination in radians and the equation of time in hours.
fn sun(jd: f64) -> (f64, f64) {
    let d = jd - 2451545.0;
    let g = (357.529 + 0.98560028 * d).to_radians();
    let q = 280.459 + 0.98564736 * d;
    let l = (q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).to_radians();
    let e = (23.439 - 0.00000036 * d).to_radians();
    let ra = (e.cos() * l.sin()).atan2(l.cos()).to_degrees() / 15.0;
    let mut eq = q / 15.0 - ra;
    eq -= 24.0 * (eq / 24.0).round();
    ((e.sin() * l.sin()).asin(), eq)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn times_are_in_order_and_plausible() {
        for (lat, lon, off) in [(23.8103, 90.4125, 360), (21.4225, 39.8262, 180), (51.5, -0.12, 0), (-33.9, 18.4, 120)] {
            for m in 1..=12 {
                let t = times(NaiveDate::from_ymd_opt(2026, m, 15).unwrap(), lat, lon, off);
                let v: Vec<u16> = t.iter().flatten().copied().collect();
                // London has no true night around midsummer, so Isha may be missing there
                if v.len() == 5 && v[4] > v[3] {
                    assert!(v.windows(2).all(|w| w[0] < w[1]), "{lat} {m} {v:?}");
                }
                assert!((690..=800).contains(&t[1].unwrap()), "{lat} {m} {t:?}");
            }
        }
    }
    #[test]
    fn moments_follow_each_other() {
        for (lat, off) in [(23.81, 360), (51.5, 60), (69.6, 120)] {
            for m in 1..=12 {
                let v = moments(NaiveDate::from_ymd_opt(2026, m, 21).unwrap(), lat, off as f64 / 4.0, off);
                assert!(v.windows(2).all(|w| w[0].1 < w[1].1), "{lat} {m} {v:?}");
            }
        }
    }
    /// The Android app checks itself against the same list.
    #[test]
    fn dhaka_in_december() {
        let t = times(NaiveDate::from_ymd_opt(2026, 12, 23).unwrap(), 23.81, 90.41, 360);
        assert_eq!(t.map(|t| t.map(|t| format!("{:02}:{:02}", t / 60, t % 60)).unwrap()), ["05:16", "11:58", "15:41", "17:17", "18:38"]);
    }
    /// The Islamic Foundation's timetable for Dhaka in Ramadan 1448: sehri ends 5:18 and 4:57, iftar at 5:52 and 6:07 (The Financial Express).
    #[test]
    fn fasting_agrees_with_the_timetable_of_bangladesh() {
        for (m, d, sehri, iftar) in [(2, 9, 318, 1072), (3, 10, 297, 1087)] {
            let (a, b, _) = fasting(NaiveDate::from_ymd_opt(2027, m, d).unwrap(), 600, 23.81, 90.41, 360).unwrap();
            println!("{m}/{d}: {a} {sehri}, {b} {iftar}");
            assert!(a.abs_diff(sehri) <= 2 && b.abs_diff(iftar) <= 2, "{a} {b}");
        }
        let d = NaiveDate::from_ymd_opt(2027, 2, 9).unwrap();
        assert!(!fasting(d, 1070, 23.81, 90.41, 360).unwrap().2 && fasting(d, 1100, 23.81, 90.41, 360).unwrap().2);
    }
    #[test]
    fn next_rolls_over_to_fajr() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let (n, _) = next(d, 1430, 23.8103, 90.4125, 360).unwrap();
        assert_eq!(n, "Fajr");
    }
}
