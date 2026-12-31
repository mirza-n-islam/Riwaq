//! The dhikr counter: each one as often as its hadith says, 33 times where it gives no number, then the next one begins.
use crate::{paths, state};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// One dhikr of `content/dhikr.json`, which `tools/texts.py` cuts from the sources.
#[derive(Debug, Deserialize)]
pub struct Dhikr {
    pub key: String,
    /// The words in Arabic, in Latin letters, their meaning in English, in Bangla letters and their meaning in Bangla. The last can be empty.
    pub ar: String,
    pub en: String,
    pub me: String,
    pub bn: String,
    pub mb: String,
    /// How often it is said.
    pub of: u8,
}

pub fn all() -> &'static [Dhikr] {
    static ALL: OnceLock<Vec<Dhikr>> = OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str(include_str!("../../../content/dhikr.json")).expect("built-in dhikr"))
}

/// The four that take turns until the person chooses others.
pub fn keys() -> Vec<String> {
    all()[..4].iter().map(|d| d.key.clone()).collect()
}

/// What is being counted and how often it was said.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Count {
    pub word: String,
    pub n: u8,
}
impl Default for Count {
    fn default() -> Self {
        Count { word: all()[0].key.clone(), n: 0 }
    }
}

impl Count {
    pub fn load() -> Option<Count> {
        state::read_json(&paths::dhikr_file()).ok()
    }
    pub fn save(&self) -> Result<()> {
        state::write_json(&paths::dhikr_file(), self)
    }
    pub fn dhikr(&self) -> &'static Dhikr {
        all().iter().find(|d| d.key == self.word).unwrap_or(&all()[0])
    }
    /// How often this one is said.
    pub fn of(&self) -> u8 {
        self.dhikr().of
    }
    /// One more. The last one brings the next of `turns`, so the words to say now are always the ones on the screen.
    pub fn next(&self, turns: &[String]) -> Count {
        match turns.iter().position(|t| *t == self.word) {
            Some(i) if self.n + 1 >= self.of() => Count { word: turns[(i + 1) % turns.len()].clone(), n: 0 },
            None if !turns.is_empty() => Count { word: turns[0].clone(), n: 1 },
            _ => Count { word: self.word.clone(), n: (self.n + 1) % self.of() },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_in_turn() {
        let after = |times: usize, turns: &[String]| (0..times).fold(Count::default(), |c, _| c.next(turns));
        let all = keys();
        let at = |c: Count| format!("{} {}", c.dhikr().en, c.n);
        assert_eq!(at(after(32, &all)), "SubhanAllah 32");
        assert_eq!(at(after(33, &all)), "Alhamdulillah 0");
        assert_eq!(at(after(66, &all)), "Allahu Akbar 0");
        assert_eq!(at(after(99, &all)), "Allahu Akbar 33");
        assert_eq!(at(after(100, &all)), "Astaghfirullah 0");
        assert_eq!(at(after(134, &all)), "SubhanAllah 1");
        assert_eq!(at(after(33, &all[..1])), "SubhanAllah 0");
        assert_eq!(at(after(1, &all[2..])), "Allahu Akbar 1");
        assert_eq!(at(after(33, &[])), "SubhanAllah 0");
        let day = ["bihamdih".to_string(), "khalqih".to_string()];
        assert_eq!(at(after(99, &day)), "SubhanAllahi wa bihamdihi 99");
        assert_eq!(after(100, &day), Count { word: "khalqih".into(), n: 0 });
        assert_eq!(after(103, &day), Count { word: "bihamdih".into(), n: 0 });
    }
}
