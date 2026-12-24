use chrono::{Datelike, Duration, NaiveDate, Weekday};
use icu_calendar::{cal::Hijri, Date, Gregorian};

const MONTHS: [&str; 12] = [
    "Muharram", "Safar", "Rabi al-Awwal", "Rabi al-Thani", "Jumada al-Ula", "Jumada al-Akhirah",
    "Rajab", "Sha’ban", "Ramadan", "Shawwal", "Dhu al-Qa’dah", "Dhu al-Hijjah",
];

/// Day, month and year in the Umm al-Qura calendar. `adjust` moves it for local moon sighting.
pub fn hijri(date: NaiveDate, adjust: i8) -> (u8, u8, i32) {
    let d = date + Duration::days(adjust as i64);
    let g: Date<Gregorian> = Date::try_new_gregorian(d.year(), d.month() as u8, d.day() as u8).expect("valid date");
    let h = g.to_calendar(Hijri::new_umm_al_qura());
    (h.day_of_month().0, h.month().ordinal, h.year().extended_year())
}

pub fn hijri_label(date: NaiveDate, adjust: i8) -> String {
    let (d, m, y) = hijri(date, adjust);
    format!("{d} {} {y}", MONTHS[(m as usize - 1).min(11)])
}

/// Days until 1 Ramadan and the year it falls in. Zero while it is Ramadan.
pub fn days_to_ramadan(date: NaiveDate, adjust: i8) -> (u32, i32) {
    for n in 0..400 {
        let (_, m, y) = hijri(date + Duration::days(n), adjust);
        if m == 9 {
            return (n as u32, y);
        }
    }
    (0, 0)
}

/// The day's place in the Islamic calendar, if it has one: a name and how many days (or Fridays) into it we are.
pub fn occasion(date: NaiveDate, adjust: i8) -> Option<(&'static str, u32)> {
    let (d, m, _) = hijri(date, adjust);
    let d = d as u32;
    Some(match (m, d) {
        (9, 1..=20) => ("ramadan", d - 1),
        (9, _) => ("lastten", d - 21),
        (10, 1..=3) => ("eidfitr", d - 1),
        (12, 1..=8) => ("dhulhijja", d - 1),
        (12, 9) => ("arafah", 0),
        (12, 10..=13) => ("eidadha", d - 10),
        (1, 9..=10) => ("ashura", d - 9),
        _ if date.weekday() == Weekday::Fri => ("jumuah", date.iso_week().week()),
        (_, 13 | 14 | 15) => ("white", d - 13),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }
    #[test]
    fn known_umm_al_qura_dates() {
        // 1 Ramadan 1446 was 1 March 2025, 1 Shawwal 1445 was 10 April 2024
        assert_eq!(hijri(d(2025, 3, 1), 0), (1, 9, 1446));
        assert_eq!(hijri(d(2024, 4, 10), 0), (1, 10, 1445));
        assert_eq!(hijri(d(2025, 3, 1), -1).1, 8);
    }
    #[test]
    fn names_the_days_of_the_year() {
        let k = |y, m, x| occasion(d(y, m, x), 0).map(|o| o.0);
        assert_eq!(occasion(d(2025, 3, 7), 0), Some(("ramadan", 6)), "a Friday in Ramadan is Ramadan");
        assert_eq!(k(2025, 3, 21), Some("lastten"));
        assert_eq!(k(2024, 4, 10), Some("eidfitr"));
        assert_eq!(k(2025, 6, 5), Some("arafah"));
        assert_eq!(k(2025, 6, 6), Some("eidadha"));
        assert_eq!(k(2026, 12, 25), Some("jumuah"));
        assert_eq!(k(2026, 12, 23), Some("white"));
        assert_eq!(k(2026, 12, 28), None);
    }
    #[test]
    fn counts_down_to_ramadan() {
        assert_eq!(days_to_ramadan(d(2025, 2, 27), 0), (2, 1446));
        assert_eq!(days_to_ramadan(d(2025, 3, 5), 0).0, 0);
    }
    #[test]
    fn matches_the_design() {
        assert_eq!(hijri_label(d(2026, 12, 23), 0), "14 Rajab 1448");
        assert_eq!(days_to_ramadan(d(2026, 12, 23), 0), (47, 1448));
    }
}
