//! Turns the settings and the current time into words on the screen, and says when to look again.
use crate::compose::{Block, Face, Line};
use chrono::{DateTime, FixedOffset, NaiveDate, Timelike};
use riwaq_core::{dates, dhikr::Count, prayer, state::{Align, Kind}, texts, weather::{degrees, Weather}, State};

/// Seconds between two tries when the weather could not be fetched.
pub const RETRY: i64 = 900;

fn minute(now: &DateTime<FixedOffset>) -> u16 {
    (now.hour() * 60 + now.minute()) as u16
}

pub fn blocks(s: &State, display: &str, now: &DateTime<FixedOffset>) -> Vec<Block> {
    if !s.widgets_on {
        return vec![];
    }
    let day = now.date_naive();
    let mut taken = [0u16; 9];
    s.widgets_on_day(day)
        .filter(|i| i.display.as_deref().is_none_or(|d| d == display))
        .filter_map(|i| {
            let lines = lines(s, i.kind, day, now);
            if lines.is_empty() {
                return None;
            }
            let (col, row) = (i.place as u16 % 3, i.place as u16 / 3);
            // settings from before widgets could be moved freely: the ones that share a corner are spread out
            let n = taken[i.place as usize] * 170;
            taken[i.place as usize] += 1;
            let y = if row == 2 { 1000u16.saturating_sub(n) } else { row * 500 + n };
            Some(Block {
                x: i.x.unwrap_or(col * 500).min(1000),
                y: i.y.unwrap_or(y).min(1000),
                align: i.align.unwrap_or([Align::Left, Align::Center, Align::Right][col as usize]),
                panel: i.opacity.unwrap_or(if i.panel { 74 } else { 0 }).min(100),
                fade: i.fade.min(80),
                scale: i.scale.map(|v| (v as u32).clamp(40, 200)).unwrap_or(match i.size { 1 => 80, 3 => 122, _ => 100 }),
                font: i.font,
                arabic: s.arabic_font,
                bangla: s.bangla_font,
                counts: i.kind == Kind::Dhikr,
                lines,
            })
        })
        .collect()
}

fn line(text: impl Into<String>, face: Face, size: u32, leading: u32, quiet: bool) -> Line {
    Line { text: text.into(), face, size, leading, quiet }
}
fn small(text: impl Into<String>) -> Line {
    line(text, Face::Text, 11, 150, true)
}

fn lines(s: &State, k: Kind, day: NaiveDate, now: &DateTime<FixedOffset>) -> Vec<Line> {
    match k {
        Kind::Verse => {
            let named = s.season_text.then(|| dates::occasion(day, s.hijri_adjust)).flatten().filter(|(k, _)| s.seasons.contains_key(*k)).and_then(|(k, n)| texts::for_day(k, n));
            let Some(t) = named.or_else(|| {
                let v = s.text(&now.naive_local());
                texts::find(&v.mood, &v.reference)
            }) else { return vec![] };
            let n = t.arabic.chars().count();
            let bangla = s.bangla && !t.bangla.is_empty();
            let label = t.label();
            let ar = if t.kind == "Hadith" {
                line(t.arabic, Face::Arabic, 20, 190, false)
            } else {
                line(t.arabic, Face::Quran, if n > 150 { 20 } else if n > 80 { 25 } else { 33 }, 200, false)
            };
            let mut v = vec![ar];
            if s.translation {
                v.push(if bangla { line(t.bangla, Face::Bangla, 15, 165, false) } else { line(t.english, Face::Text, 14, 150, false) });
            }
            v.push(small(label));
            v
        }
        Kind::Clock => vec![
            line(time(s, minute(now)), Face::Display, 46, 105, false),
            line(now.format("%A, %-d %B").to_string(), Face::Text, 14, 150, false),
        ],
        Kind::Hijri => vec![line(dates::hijri_label(day, s.hijri_adjust), Face::Strong, 18, 130, false)],
        Kind::Prayer if s.all_prayers => {
            let next = next_prayer(s, now).map(|n| n.0);
            let t = prayer::times(day, s.city.lat, s.city.lon, offset(now));
            prayer::NAMES.iter().zip(t).filter_map(|(n, t)| Some(line(format!("{n}  {}", time(s, t?)), if next == Some(n) { Face::Strong } else { Face::Text }, 14, 135, next != Some(n)))).collect()
        }
        Kind::Fasting => match prayer::fasting(day, minute(now), s.city.lat, s.city.lon, offset(now)) {
            Some((sehri, iftar, tomorrow)) => vec![
                line(format!("Sehri ends {}", time(s, sehri)), Face::Strong, 16, 135, false),
                line(format!("Iftar {}", time(s, iftar)), Face::Strong, 16, 135, false),
                small(if tomorrow { "Tomorrow" } else { "Today" }),
            ],
            None => vec![],
        },
        Kind::Prayer => match next_prayer(s, now) {
            Some((n, t)) => vec![
                line(format!("{n} {}", time(s, t)), Face::Strong, 18, 130, false),
                small("Next prayer"),
            ],
            None => vec![],
        },
        Kind::Ramadan => match dates::days_to_ramadan(day, s.hijri_adjust) {
            (0, y) => vec![line(format!("Day {}", dates::hijri(day, s.hijri_adjust).0), Face::Strong, 18, 130, false), small(format!("of Ramadan {y}"))],
            (n, y) => vec![
                line(format!("{n} day{}", if n == 1 { "" } else { "s" }), Face::Strong, 18, 130, false),
                small(format!("to Ramadan {y}")),
            ],
        },
        Kind::Dhikr => dhikr(&Count::load().unwrap_or_default(), &s.dhikr_words),
        Kind::Weather => Weather::load().filter(|w| w.shows(&s.city, now.timestamp())).map(|w| sky(s, &w)).unwrap_or_default(),
        Kind::Note if s.note.trim().is_empty() => vec![],
        Kind::Note => vec![line(s.note.trim(), Face::Text, 17, 150, false)],
    }
}

pub fn dhikr(c: &Count, words: &[String]) -> Vec<Line> {
    let d = c.dhikr();
    let word = |w: &String| match w.as_str() {
        "ar" => Some(line(&d.ar, Face::Arabic, 14, 170, false)),
        "en" => Some(line(&d.en, Face::Text, 14, 150, false)),
        "me" => Some(line(&d.me, Face::Text, 11, 150, true)),
        "bn" => Some(line(&d.bn, Face::Bangla, 15, 165, false)),
        "mb" if !d.mb.is_empty() => Some(line(&d.mb, Face::Bangla, 12, 165, true)),
        _ => None,
    };
    std::iter::once(line(format!("{} of {}", c.n, c.of()), Face::Strong, 18, 130, false)).chain(words.iter().filter_map(word)).collect()
}

fn sky(s: &State, w: &Weather) -> Vec<Line> {
    let d = |v| degrees(v, s.fahrenheit);
    vec![
        line(d(w.temp), Face::Display, 40, 105, false),
        line(format!("{}, {} / {}", w.words(), d(w.high), d(w.low)), Face::Text, 14, 150, false),
        small(s.city.name.clone()),
    ]
}

/// Minutes after midnight, as the person likes to read them.
fn time(s: &State, t: u16) -> String {
    let (h, m) = (t / 60, t % 60);
    if s.hour12 {
        format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" })
    } else {
        format!("{h:02}:{m:02}")
    }
}

fn offset(now: &DateTime<FixedOffset>) -> i32 {
    now.offset().local_minus_utc() / 60
}

fn next_prayer(s: &State, now: &DateTime<FixedOffset>) -> Option<(&'static str, u16)> {
    prayer::next(now.date_naive(), minute(now), s.city.lat, s.city.lon, offset(now))
}

/// Seconds until something on the screen changes by itself. A still picture has nothing to wait for but the settings.
pub fn wait(s: &State, now: &DateTime<FixedOffset>) -> Option<u64> {
    let m = minute(now) as u32;
    let sec = now.second().min(59) as u64;
    let until = |target: u32| (((target + 1440 - m - 1) % 1440 + 1) as u64) * 60 - sec;
    let mut next: Option<u64> = None;
    let mut add = |t: u64| next = Some(next.map_or(t, |n| n.min(t)));
    for x in &s.slots {
        add(until(x.from as u32));
    }
    if s.shuffle.every > 0 && s.shuffle.pictures.len() > 1 {
        let every = s.shuffle.every as u64 * 60;
        add(every - now.naive_local().and_utc().timestamp().rem_euclid(every as i64) as u64);
    }
    if !s.moments.is_empty() {
        add(until(0));
        for (_, t) in prayer::moments(now.date_naive(), s.city.lat, s.city.lon, offset(now)) {
            add(until(t as u32));
        }
    }
    if s.season_text || !s.seasons.is_empty() {
        add(until(0));
    }
    if s.widgets_on {
        if !s.ramadan.soon.is_empty() || !s.ramadan.month.is_empty() {
            add(until(0));
        }
        for w in s.widgets_on_day(now.date_naive()) {
            match w.kind {
                Kind::Clock => add(60 - sec),
                Kind::Verse if s.texts.every > 0 && s.texts.list.len() > 1 => {
                    let every = s.texts.every as u64 * 60;
                    add(every - now.naive_local().and_utc().timestamp().rem_euclid(every as i64) as u64);
                }
                // after a try that failed, again in a quarter of an hour
                Kind::Weather => add(Weather::load().and_then(|w| w.next(&s.city, now.timestamp())).unwrap_or(RETRY) as u64),
                Kind::Hijri | Kind::Ramadan => add(until(0)),
                Kind::Prayer => {
                    add(until(0));
                    if let Some((_, t)) = next_prayer(s, now) {
                        add(until(t as u32));
                    }
                }
                Kind::Fasting => {
                    add(until(0));
                    if let Some((_, iftar, false)) = prayer::fasting(now.date_naive(), m as u16, s.city.lat, s.city.lon, offset(now)) {
                        add(until(iftar as u32 + 1));
                    }
                }
                _ => {}
            }
        }
    }
    // one second late rather than one early
    next.map(|n| n + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use riwaq_core::state::{Item, Slot};
    fn at(h: u32, m: u32, s: u32) -> DateTime<FixedOffset> {
        dhaka().with_ymd_and_hms(2026, 12, 23, h, m, s).unwrap()
    }
    fn dhaka() -> FixedOffset {
        FixedOffset::east_opt(21600).unwrap()
    }
    fn item(k: Kind) -> Item {
        serde_json::from_value(serde_json::json!({ "kind": k })).unwrap()
    }
    fn with(k: Kind) -> State {
        State { widgets_on: true, widgets: vec![item(k)], ..State::default() }
    }
    #[test]
    fn a_still_picture_never_wakes_the_service() {
        assert_eq!(wait(&State::default(), &at(12, 0, 0)), None);
        assert_eq!(wait(&with(Kind::Verse), &at(12, 0, 0)), None);
    }
    #[test]
    fn wakes_only_when_the_words_change() {
        assert_eq!(wait(&with(Kind::Clock), &at(12, 0, 15)), Some(46));
        assert_eq!(wait(&with(Kind::Hijri), &at(23, 59, 0)), Some(61));
        let s = State { slots: vec![Slot { from: 780, path: "a".into() }], ..State::default() };
        assert_eq!(wait(&s, &at(12, 0, 0)), Some(3601));
        assert_eq!(wait(&s, &at(13, 0, 0)), Some(86401));
    }
    #[test]
    fn the_clock_has_12_or_24_hours() {
        let clock = |hour12, h, m| blocks(&State { hour12, ..with(Kind::Clock) }, "1", &at(h, m, 0))[0].lines[0].text.clone();
        assert_eq!([clock(false, 0, 5), clock(false, 15, 6)], ["00:05", "15:06"]);
        assert_eq!([clock(true, 0, 5), clock(true, 9, 30), clock(true, 12, 0), clock(true, 15, 6)], ["12:05 AM", "9:30 AM", "12:00 PM", "3:06 PM"]);
    }
    #[test]
    fn the_prayer_widget_shows_one_or_all_five() {
        let text = |all_prayers, h| blocks(&State { all_prayers, ..with(Kind::Prayer) }, "1", &at(h, 0, 0))[0].lines.iter().map(|l| (l.text.clone(), l.quiet)).collect::<Vec<_>>();
        assert_eq!(text(false, 12)[0].0, "Asr 15:41");
        let five = text(true, 12);
        assert_eq!(five.iter().map(|l| l.0.as_str()).collect::<Vec<_>>(), ["Fajr  05:16", "Dhuhr  11:58", "Asr  15:41", "Maghrib  17:17", "Isha  18:38"]);
        assert_eq!(five.iter().filter(|l| !l.1).count(), 1);
    }
    #[test]
    fn sehri_and_iftar_turn_to_tomorrow_after_iftar() {
        let s = with(Kind::Fasting);
        let text = |h| blocks(&s, "1", &at(h, 0, 0))[0].lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>();
        assert_eq!(text(12), ["Sehri ends 05:13", "Iftar 17:20", "Today"]);
        assert_eq!(text(18)[2], "Tomorrow");
        assert_eq!(wait(&s, &at(17, 0, 0)), Some(21 * 60 + 1));
    }
    #[test]
    fn a_mood_brings_a_new_text_by_itself() {
        let mut s = with(Kind::Verse);
        let named = |r: &str| riwaq_core::state::Verse { mood: "Anxious".into(), reference: r.into() };
        s.texts = riwaq_core::state::Texts { every: 1440, list: texts::all()["Anxious"].iter().map(|t| named(&t.reference)).collect() };
        assert_eq!(wait(&s, &at(23, 59, 0)), Some(61));
        let day = |d| s.text(&(at(9, 0, 0).naive_local() + chrono::Duration::days(d))).reference.clone();
        assert!(day(0) != day(1) && day(1) != day(2) && day(0) == day(texts::all()["Anxious"].len() as i64));
        assert_eq!(s.text(&at(0, 0, 0).naive_local()), s.text(&at(23, 59, 59).naive_local()));
        assert!(blocks(&s, "1", &at(9, 0, 0))[0].lines.last().unwrap().text.starts_with(&day(0)));
    }
    #[test]
    fn widgets_that_are_off_write_nothing() {
        let mut s = with(Kind::Verse);
        assert_eq!(blocks(&s, "1", &at(9, 0, 0)).len(), 1);
        s.widgets_on = false;
        assert!(blocks(&s, "1", &at(9, 0, 0)).is_empty());
        assert!(blocks(&with(Kind::Note), "1", &at(9, 0, 0)).is_empty());
    }
    #[test]
    fn shuffle_and_the_calendar_wake_it_too() {
        let mut s = State::default();
        s.shuffle = riwaq_core::state::Shuffle { every: 60, pictures: vec!["a".into(), "b".into()] };
        assert_eq!(wait(&s, &at(12, 59, 30)), Some(31));
        s.shuffle.every = 0;
        s.season_text = true;
        assert_eq!(wait(&s, &at(23, 59, 0)), Some(61));
    }
    #[test]
    fn a_widget_can_belong_to_one_display() {
        let mut s = with(Kind::Clock);
        s.widgets[0].display = Some("2".into());
        assert!(blocks(&s, "1", &at(9, 0, 0)).is_empty());
        assert_eq!(blocks(&s, "2", &at(9, 0, 0)).len(), 1);
    }
    #[test]
    fn the_weather_names_its_source() {
        let w = Weather { at: 0, lat: 23.8, lon: 90.4, temp: 14.6, high: 25.4, low: 13.5, code: 45 };
        let t: Vec<_> = sky(&State::default(), &w).into_iter().map(|l| l.text).collect();
        assert_eq!(t, ["15°", "Fog, 25° / 14°", "Dhaka"]);
    }
    #[test]
    fn on_a_friday_the_text_is_about_friday() {
        let mut s = with(Kind::Verse);
        s.season_text = true;
        s.seasons.insert("jumuah".into(), vec!["a".into()]);
        let friday = dhaka().with_ymd_and_hms(2026, 12, 25, 9, 0, 0).unwrap();
        let r = &blocks(&s, "1", &friday)[0].lines.last().unwrap().text.clone();
        assert!(r.contains("62:") || r.contains("857"), "{r}");
    }
}
