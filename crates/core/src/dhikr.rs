//! The dhikr counter: 33 of each and 34 of Allahu Akbar, as in Sahih Muslim 596, then the next one begins. The window and the phone hold the same list.
use crate::{paths, state};
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// The key, then the words in Arabic, in Latin letters, their meaning in English, in Bangla letters and their meaning in Bangla.
pub const ALL: [(&str, [&str; 5]); 4] = [
    ("subhan", ["سبحان الله", "SubhanAllah", "Glory be to Allah", "সুবহানাল্লাহ", "আল্লাহ পবিত্র"]),
    ("hamd", ["الحمد لله", "Alhamdulillah", "All praise is for Allah", "আলহামদুলিল্লাহ", "সকল প্রশংসা আল্লাহর"]),
    ("akbar", ["الله أكبر", "Allahu Akbar", "Allah is the Greatest", "আল্লাহু আকবার", "আল্লাহ সবচেয়ে মহান"]),
    ("astaghfir", ["أستغفر الله", "Astaghfirullah", "I seek forgiveness from Allah", "আস্তাগফিরুল্লাহ", "আমি আল্লাহর কাছে ক্ষমা চাই"]),
];

pub fn keys() -> Vec<String> {
    ALL.iter().map(|d| d.0.into()).collect()
}

/// What is being counted and how often it was said.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Count {
    pub word: String,
    pub n: u8,
}
impl Default for Count {
    fn default() -> Self {
        Count { word: ALL[0].0.into(), n: 0 }
    }
}

impl Count {
    pub fn load() -> Option<Count> {
        state::read_json(&paths::dhikr_file()).ok()
    }
    pub fn save(&self) -> Result<()> {
        state::write_json(&paths::dhikr_file(), self)
    }
    pub fn words(&self) -> [&'static str; 5] {
        ALL.iter().find(|d| d.0 == self.word).unwrap_or(&ALL[0]).1
    }
    /// How often this one is said.
    pub fn of(&self) -> u8 {
        if self.word == "akbar" { 34 } else { 33 }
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
        let at = |c: Count| format!("{} {}", c.words()[1], c.n);
        assert_eq!(at(after(32, &all)), "SubhanAllah 32");
        assert_eq!(at(after(33, &all)), "Alhamdulillah 0");
        assert_eq!(at(after(66, &all)), "Allahu Akbar 0");
        assert_eq!(at(after(99, &all)), "Allahu Akbar 33");
        assert_eq!(at(after(100, &all)), "Astaghfirullah 0");
        assert_eq!(at(after(134, &all)), "SubhanAllah 1");
        assert_eq!(at(after(33, &all[..1])), "SubhanAllah 0");
        assert_eq!(at(after(1, &all[2..])), "Allahu Akbar 1");
        assert_eq!(at(after(33, &[])), "SubhanAllah 0");
    }
}
