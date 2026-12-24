//! Sourced ayat and hadith. They are built into the program so no other file can change the words.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
pub struct Text {
    #[serde(rename = "k")]
    pub kind: String,
    #[serde(rename = "ar")]
    pub arabic: String,
    #[serde(rename = "en")]
    pub english: String,
    /// Pickthall's older English of an ayah; empty for a hadith.
    #[serde(rename = "pk", default)]
    pub pickthall: String,
    /// Empty when no published Bangla translation is shown yet.
    #[serde(rename = "bn", default)]
    pub bangla: String,
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(rename = "src")]
    pub source: String,
    /// "part of the ayah" or "excerpt"; empty for a whole text.
    #[serde(rename = "p", default)]
    pub part: String,
    /// The footnotes that belong to the Bangla translation.
    #[serde(rename = "nb", default)]
    pub bangla_notes: String,
    /// The footnotes that belong to Rowwad's English translation.
    #[serde(rename = "ne", default)]
    pub english_notes: String,
}

/// The translation that stands under the Arabic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tongue {
    English,
    Pickthall,
    Bangla,
}

impl Text {
    /// The words that stand under the text: its reference, whether it is only a part, and a pointer to the footnotes of the translation shown.
    pub fn label(&self, shown: Option<Tongue>) -> String {
        let mut l = self.reference.clone();
        if !self.part.is_empty() {
            l += &format!(", {}", self.part);
        }
        if shown == Some(Tongue::Bangla) && !self.bangla_notes.is_empty() {
            l += ". [১] See the note in Riwaq";
        }
        if shown == Some(Tongue::English) && !self.english_notes.is_empty() {
            l += ". [1] See the note in Riwaq";
        }
        l
    }
}

pub fn all() -> BTreeMap<String, Vec<Text>> {
    serde_json::from_str(include_str!("../../../content/texts.json")).expect("built-in texts")
}

/// Texts that name a day of the Islamic calendar, by the names in `dates::occasion`.
pub fn calendar() -> BTreeMap<String, Vec<Text>> {
    serde_json::from_str(include_str!("../../../content/calendar.json")).expect("built-in texts")
}

pub fn for_day(occasion: &str, n: u32) -> Option<Text> {
    let v = calendar().remove(occasion)?;
    let i = n as usize % v.len().max(1);
    v.into_iter().nth(i)
}

/// The Reflection Library, by topic.
pub fn library() -> BTreeMap<String, Vec<Text>> {
    serde_json::from_str(include_str!("../../../content/library.json")).expect("built-in texts")
}

/// `group` is a mood, a topic of the Reflection Library or an occasion. An unknown reference gives the first text of the group.
pub fn find(group: &str, reference: &str) -> Option<Text> {
    let v = [all, library, calendar].iter().find_map(|m| m().remove(group))?;
    v.iter().find(|t| t.reference == reference).or(v.first()).cloned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_occasion_has_a_text() {
        for k in ["ramadan", "lastten", "dhulhijja", "arafah", "eidadha", "ashura", "white", "jumuah"] {
            assert!(super::for_day(k, 51).is_some(), "{k}");
        }
    }
    #[test]
    fn topics_and_moods_are_both_found() {
        assert_eq!(super::find("Gratitude", "Ibrahim 14:7").unwrap().reference, "Ibrahim 14:7");
        assert!(super::find("Anxious", "?").is_some() && super::find("nothing", "?").is_none());
    }
    #[test]
    fn every_text_has_words_and_a_reference() {
        let m = super::all();
        assert_eq!(m.len(), 10);
        for t in m.values().chain(super::calendar().values()).chain(super::library().values()).flatten() {
            assert!(!t.arabic.trim().is_empty());
            assert!(!t.english.trim().is_empty() && (t.bangla.is_empty() || t.bangla.chars().any(|c| ('ঀ'..='৿').contains(&c))), "{}", t.reference);
            assert!(t.reference.chars().any(|c| c.is_ascii_digit()), "{}", t.reference);
            assert!(!t.source.trim().is_empty());
            assert_eq!(t.source.contains("part of the ayah") || t.source.contains("excerpt"), !t.part.is_empty(), "{}", t.reference);
            assert_eq!(t.kind == "Hadith", t.pickthall.is_empty(), "{}", t.reference);
            assert_eq!(t.kind != "Hadith" && t.english.contains("[1]"), !t.english_notes.is_empty(), "{}", t.reference);
            assert!(t.kind == "Hadith" || t.bangla.contains('[') != t.bangla_notes.is_empty(), "{}", t.reference);
        }
    }
}
