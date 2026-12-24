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
    #[serde(rename = "bn")]
    pub bangla: String,
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(rename = "src")]
    pub source: String,
}

pub fn all() -> BTreeMap<String, Vec<Text>> {
    serde_json::from_str(include_str!("../../../content/texts.json")).expect("built-in texts")
}

pub fn find(mood: &str, reference: &str) -> Option<Text> {
    let mut m = all();
    let v = m.remove(mood)?;
    v.iter().find(|t| t.reference == reference).or(v.first()).cloned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_text_has_words_and_a_reference() {
        let m = super::all();
        assert_eq!(m.len(), 10);
        for t in m.values().flatten() {
            assert!(!t.arabic.trim().is_empty());
            assert!(!t.english.trim().is_empty() && t.bangla.chars().any(|c| ('ঀ'..='৿').contains(&c)), "{}", t.reference);
            assert!(t.reference.chars().any(|c| c.is_ascii_digit()), "{}", t.reference);
            assert!(!t.source.trim().is_empty());
        }
    }
}
