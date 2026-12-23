use chrono::{Datelike, Duration, NaiveDate};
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
