use crate::{dates, paths, prayer};
use anyhow::{Context, Result};
use chrono::{Datelike, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io::Write, path::Path, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    #[default]
    Fill,
    Fit,
    Stretch,
    Center,
    /// One picture across every display.
    Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Verse,
    Clock,
    Hijri,
    Prayer,
    Ramadan,
    Dhikr,
    Note,
    Weather,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Tl,
    Tc,
    Tr,
    Ml,
    #[default]
    Mc,
    Mr,
    Bl,
    Bc,
    Br,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    #[serde(default)]
    pub place: Place,
    /// 1 small, 2 medium, 3 large
    #[serde(default = "two")]
    pub size: u8,
    #[serde(default)]
    pub panel: bool,
    /// Thousandths of the free space to the left and above. Without them the widget sits at `place`.
    #[serde(default)]
    pub x: Option<u16>,
    #[serde(default)]
    pub y: Option<u16>,
    #[serde(default)]
    pub align: Option<Align>,
    /// Hundredths. Wins over `size`.
    #[serde(default)]
    pub scale: Option<u16>,
    /// How solid the panel behind the words is, 0 to 100. Wins over `panel`.
    #[serde(default)]
    pub opacity: Option<u8>,
    #[serde(default)]
    pub font: Font,
    /// The only display that shows it, or every display.
    #[serde(default)]
    pub display: Option<String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    #[default]
    Center,
    Right,
}
/// Which letters the Latin and Bangla words use. Arabic always keeps its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Font {
    #[default]
    Classic,
    Serif,
    Sans,
}
fn two() -> u8 {
    2
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct City {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}
impl Default for City {
    fn default() -> Self {
        City { name: "Dhaka".into(), lat: 23.8103, lon: 90.4125 }
    }
}

/// Which text is on the screen: a mood and a position in that mood's list.
/// The words themselves always come from `texts`, never from this file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verse {
    pub mood: String,
    pub reference: String,
}
impl Default for Verse {
    fn default() -> Self {
        Verse { mood: "Anxious".into(), reference: "Ar-Ra’d 13:28".into() }
    }
}

/// The texts of a mood when they take turns, a new one every `every` minutes. Empty when one text stays.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Texts {
    pub every: u32,
    pub list: Vec<Verse>,
}

/// A wallpaper that starts at `from`, in minutes after midnight.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub from: u16,
    pub path: PathBuf,
}

/// Wallpapers that take turns, a new one every `every` minutes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shuffle {
    pub every: u32,
    pub pictures: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub running: bool,
    /// Display key ("1", "2"...) to picture. Displays that are not listed use the first one.
    pub displays: BTreeMap<String, PathBuf>,
    pub mirror: bool,
    pub fit: Fit,
    pub widgets_on: bool,
    pub translation: bool,
    /// Shows the Bangla translation instead of the English one.
    pub bangla: bool,
    /// Shows Pickthall's older English for ayat instead of Rowwad's.
    pub pickthall: bool,
    pub widgets: Vec<Item>,
    pub verse: Verse,
    pub texts: Texts,
    pub note: String,
    /// What the dhikr counter goes through, by the keys in `dhikr`.
    pub dhikr_turns: Vec<String>,
    /// The words under the dhikr counter: "ar", "en", "me" for the meaning, "bn", and "mb" for the meaning in Bangla.
    pub dhikr_words: Vec<String>,
    pub hijri_adjust: i8,
    pub city: City,
    /// The weather widget in Fahrenheit instead of Celsius.
    pub fahrenheit: bool,
    /// The clock and prayer times as 3:06 PM instead of 15:06.
    pub hour12: bool,
    /// Follows the day on display 1 when not empty.
    pub slots: Vec<Slot>,
    pub shuffle: Shuffle,
    /// Pictures for the parts of the day, by the names in `prayer::moments`. Each list takes turns from day to day.
    pub moments: BTreeMap<String, Vec<PathBuf>>,
    /// Pictures for the days of the Islamic calendar, by the names in `dates::occasion`. Empty when that is off.
    pub seasons: BTreeMap<String, Vec<PathBuf>>,
    /// On those days the ayah or hadith is one that names the day.
    pub season_text: bool,
}
impl Default for State {
    fn default() -> Self {
        State {
            running: true,
            displays: BTreeMap::new(),
            mirror: false,
            fit: Fit::Fill,
            widgets_on: false,
            translation: true,
            bangla: false,
            pickthall: false,
            widgets: vec![],
            verse: Verse::default(),
            texts: Texts::default(),
            note: String::new(),
            dhikr_turns: crate::dhikr::keys(),
            dhikr_words: vec!["ar".into()],
            hijri_adjust: 0,
            city: City::default(),
            fahrenheit: false,
            hour12: false,
            slots: vec![],
            shuffle: Shuffle::default(),
            moments: BTreeMap::new(),
            seasons: BTreeMap::new(),
            season_text: false,
        }
    }
}

impl State {
    pub fn load() -> Result<State> {
        read_json(&paths::state_file())
    }
    pub fn save(&self) -> Result<()> {
        write_json(&paths::state_file(), self)
    }
    /// The text for a moment. It follows the clock alone, so the window works out the same one.
    pub fn text(&self, now: &NaiveDateTime) -> &Verse {
        let Texts { every, list } = &self.texts;
        if *every == 0 || list.is_empty() {
            return &self.verse;
        }
        &list[(now.and_utc().timestamp() / 60 / *every as i64).rem_euclid(list.len() as i64) as usize]
    }
    /// Whether a picture is on the desktop now or will be in its turn.
    pub fn uses(&self, p: &Path) -> bool {
        self.displays.values().chain(self.slots.iter().map(|s| &s.path)).chain(&self.shuffle.pictures).chain(self.moments.values().chain(self.seasons.values()).flatten()).any(|x| x == p)
    }
    /// The picture for a display at a moment, `off` minutes ahead of UTC. The calendar comes first, then shuffle, then the parts of the day.
    pub fn picture(&self, display: &str, now: &NaiveDateTime, off: i32) -> Option<&PathBuf> {
        let nth = if self.mirror { 0 } else { display.parse::<i64>().unwrap_or(1) - 1 };
        let turn = |v: &[PathBuf], n: i64| (n + nth).rem_euclid(v.len().max(1) as i64) as usize;
        if let Some((v, day)) = dates::occasion(now.date(), self.hijri_adjust).and_then(|(k, n)| Some((self.seasons.get(k)?, n))) {
            if let Some(p) = v.get(turn(v, day as i64)) {
                return Some(p);
            }
        }
        if self.shuffle.every > 0 {
            let v = &self.shuffle.pictures;
            if let Some(p) = v.get(turn(v, now.and_utc().timestamp() / 60 / self.shuffle.every as i64)) {
                return Some(p);
            }
        }
        let minute = (now.hour() * 60 + now.minute()) as u16;
        if !self.moments.is_empty() {
            let v = prayer::moments(now.date(), self.city.lat, self.city.lon, off);
            let (part, _) = v.iter().rev().find(|m| m.1 <= minute).unwrap_or(&v[3]);
            if let Some(v) = self.moments.get(*part) {
                if let Some(p) = v.get(turn(v, now.date().num_days_from_ce() as i64)) {
                    return Some(p);
                }
            }
        }
        if display == "1" || self.mirror {
            if let Some(s) = current_slot(&self.slots, minute) {
                return Some(&s.path);
            }
        }
        let first = self.displays.get("1").or_else(|| self.displays.values().next());
        if self.mirror {
            return first;
        }
        self.displays.get(display).or(first)
    }
}

fn current_slot(slots: &[Slot], minute: u16) -> Option<&Slot> {
    // before the first slot of the day, the last one from yesterday is still showing
    slots
        .iter()
        .filter(|s| s.from <= minute)
        .max_by_key(|s| s.from)
        .or_else(|| slots.iter().max_by_key(|s| s.from))
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Display {
    pub key: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
}

/// Written by the service so the window can show what is really happening.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    pub pid: u32,
    pub version: String,
    pub displays: Vec<Display>,
    pub error: Option<String>,
}

pub fn read_json<T: for<'a> Deserialize<'a>>(p: &Path) -> Result<T> {
    let b = fs::read(p).with_context(|| format!("reading {}", p.display()))?;
    serde_json::from_slice(&b).with_context(|| format!("parsing {}", p.display()))
}

/// Writes next to the file and renames, so a reader never sees half a file.
pub fn write_json<T: Serialize>(p: &Path, v: &T) -> Result<()> {
    let dir = p.parent().context("no parent folder")?;
    fs::create_dir_all(dir)?;
    let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    f.write_all(&serde_json::to_vec_pretty(v)?)?;
    f.sync_all()?;
    drop(f);
    fs::rename(&tmp, p).with_context(|| format!("saving {}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slots_wrap_past_midnight() {
        let s = |f, p: &str| Slot { from: f, path: p.into() };
        let v = vec![s(300, "dawn"), s(1200, "night")];
        let at = |m| current_slot(&v, m).unwrap().path.to_str().unwrap().to_string();
        assert_eq!(at(10), "night");
        assert_eq!(at(300), "dawn");
        assert_eq!(at(1199), "dawn");
        assert_eq!(at(1439), "night");
    }
    #[test]
    fn the_calendar_beats_shuffle_and_shuffle_beats_the_day() {
        let at = |d, h| chrono::NaiveDate::from_ymd_opt(2025, 3, d).unwrap().and_hms_opt(h, 0, 0).unwrap();
        let mut s = State { slots: vec![Slot { from: 0, path: "slot".into() }], ..State::default() };
        s.shuffle = Shuffle { every: 60, pictures: vec!["a".into(), "b".into()] };
        let got = |s: &State, k: &str, t| s.picture(k, &t, 360).unwrap().to_str().unwrap().to_string();
        assert_ne!(got(&s, "1", at(3, 9)), got(&s, "1", at(3, 10)));
        assert_ne!(got(&s, "1", at(3, 9)), got(&s, "2", at(3, 9)));
        s.seasons.insert("ramadan".into(), vec!["moon".into()]);
        assert_eq!(got(&s, "2", at(3, 9)), "moon");
        s.seasons.clear();
        s.shuffle.every = 0;
        assert_eq!(got(&s, "1", at(3, 9)), "slot");
        s.moments.insert("morning".into(), vec!["sun".into()]);
        s.moments.insert("night".into(), vec!["stars".into()]);
        assert_eq!(got(&s, "1", at(3, 9)), "sun");
        assert_eq!(got(&s, "1", at(3, 23)), "stars");
        assert_eq!(got(&s, "1", at(3, 1)), "stars");
    }
    #[test]
    fn unlisted_display_falls_back_to_the_first() {
        let t = NaiveDateTime::default();
        let mut s = State::default();
        assert!(s.picture("1", &t, 0).is_none());
        s.displays.insert("1".into(), "a".into());
        assert_eq!(s.picture("2", &t, 0).unwrap().to_str(), Some("a"));
    }
    #[test]
    fn old_or_partial_files_still_load() {
        let s: State = serde_json::from_str(r#"{"mirror":true,"unknown":1}"#).unwrap();
        assert!(s.mirror && s.running);
    }
}
