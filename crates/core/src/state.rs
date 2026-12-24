use crate::paths;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io::Write, path::Path, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    #[default]
    Fill,
    Fit,
    Center,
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

/// A wallpaper that starts at `from`, in minutes after midnight.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub from: u16,
    pub path: PathBuf,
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
    pub widgets: Vec<Item>,
    pub verse: Verse,
    pub note: String,
    pub dhikr: u8,
    pub hijri_adjust: i8,
    pub city: City,
    /// Follows the day on display 1 when not empty.
    pub slots: Vec<Slot>,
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
            widgets: vec![],
            verse: Verse::default(),
            note: String::new(),
            dhikr: 0,
            hijri_adjust: 0,
            city: City::default(),
            slots: vec![],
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
    /// The picture for a display, given the minute of the day.
    pub fn picture(&self, display: &str, minute: u16) -> Option<&PathBuf> {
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
    fn unlisted_display_falls_back_to_the_first() {
        let mut s = State::default();
        assert!(s.picture("1", 0).is_none());
        s.displays.insert("1".into(), "a".into());
        assert_eq!(s.picture("2", 0).unwrap().to_str(), Some("a"));
    }
    #[test]
    fn old_or_partial_files_still_load() {
        let s: State = serde_json::from_str(r#"{"mirror":true,"unknown":1}"#).unwrap();
        assert!(s.mirror && s.running);
    }
}
