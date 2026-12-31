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
    /// When sehri ends and when it is time for iftar.
    Fasting,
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
    /// How see-through the whole widget is, words and panel, 0 to 80.
    #[serde(default)]
    pub fade: u8,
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
    Garamond,
    Figtree,
}
/// The letters of the Quran and of a hadith.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Arabic {
    #[default]
    Amiri,
    Scheherazade,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bangla {
    #[default]
    Tiro,
    Hind,
    Noto,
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

/// `soon` in the thirty days before Ramadan, `month` while it lasts.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guests {
    pub soon: Vec<Item>,
    pub month: Vec<Item>,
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
    pub arabic_font: Arabic,
    pub bangla_font: Bangla,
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
    /// The time zone by its name, such as "Asia/Dhaka". Empty for the computer's own.
    pub zone: String,
    /// The prayer widget lists all five instead of the next one.
    pub all_prayers: bool,
    /// Widgets that come by themselves for Ramadan, and leave after it.
    pub ramadan: Guests,
    /// What the tray goes through when a wallpaper stays until it is changed.
    pub pool: Vec<PathBuf>,
    /// A small icon in the tray or menu bar with a menu. Linux has none.
    pub tray: bool,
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
            arabic_font: Arabic::default(),
            bangla_font: Bangla::default(),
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
            zone: String::new(),
            all_prayers: false,
            ramadan: Guests::default(),
            pool: vec![],
            tray: true,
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
    /// The widgets of a day: the chosen ones, and those that Ramadan brings.
    pub fn widgets_on_day(&self, day: chrono::NaiveDate) -> impl Iterator<Item = &Item> {
        let more = match dates::days_to_ramadan(day, self.hijri_adjust).0 {
            0 => &self.ramadan.month[..],
            1..=30 => &self.ramadan.soon,
            _ => &[],
        };
        self.widgets.iter().chain(more)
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

/// The upright version of one of Riwaq's own wallpapers for a display that stands upright, if there is one.
/// They lie beside each other: `wallpapers/putra-f.jpg` and `tall/putra-p.jpg`.
pub fn upright(p: &Path, width: u32, height: u32) -> PathBuf {
    let tall = || {
        let id = p.file_name()?.to_str()?.strip_suffix("-f.jpg")?;
        let t = p.parent()?.parent()?.join("tall").join(format!("{id}-p.jpg"));
        t.exists().then_some(t)
    };
    if height > width { tall() } else { None }.unwrap_or_else(|| p.into())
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
    /// Where it stands beside the others, so the window can draw them in the same order.
    #[serde(default)]
    pub x: i32,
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
    fn an_upright_display_gets_the_upright_picture() {
        let d = std::env::temp_dir().join(format!("riwaq-tall-{}", std::process::id()));
        for f in ["wallpapers/a-f.jpg", "wallpapers/b-f.jpg", "tall/a-p.jpg"] {
            fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
            fs::write(d.join(f), "").unwrap();
        }
        let (a, b) = (d.join("wallpapers/a-f.jpg"), d.join("wallpapers/b-f.jpg"));
        assert_eq!(upright(&a, 1080, 1920), d.join("tall/a-p.jpg"));
        assert_eq!(upright(&a, 1920, 1080), a);
        assert_eq!(upright(&b, 1080, 1920), b);
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn ramadan_brings_its_widgets_and_takes_them_away() {
        let item = |k: &str| serde_json::from_value::<Item>(serde_json::json!({ "kind": k })).unwrap();
        let s = State { widgets: vec![item("clock")], ramadan: Guests { soon: vec![item("ramadan")], month: vec![item("fasting")] }, ..State::default() };
        let on = |m, d| s.widgets_on_day(chrono::NaiveDate::from_ymd_opt(2025, m, d).unwrap()).map(|i| i.kind).collect::<Vec<_>>();
        assert_eq!(on(1, 20), [Kind::Clock]);
        assert_eq!(on(2, 20), [Kind::Clock, Kind::Ramadan]);
        assert_eq!(on(3, 5), [Kind::Clock, Kind::Fasting]);
        assert_eq!(on(4, 2), [Kind::Clock]);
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
