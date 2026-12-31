//! What was chosen in the tray or the menu bar while the window was closed. The window reads it when it opens and makes it its own.
use crate::{paths, state, State};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hand {
    /// How many turns ahead of the settings the pictures are.
    pub skip: u32,
    /// A picture in place of the one that stays.
    pub picture: Option<PathBuf>,
    pub paused: Option<bool>,
    pub widgets: Option<bool>,
}

fn file() -> PathBuf {
    paths::home().join("tray.json")
}

impl Hand {
    pub fn load() -> Hand {
        state::read_json(&file()).unwrap_or_default()
    }
    pub fn save(&self) -> Result<()> {
        state::write_json(&file(), self)
    }
    /// Reads it once and forgets it. The choices go into the settings first, so the desktop never jumps back in between.
    pub fn take() -> Hand {
        let h = Hand::load();
        if h != Hand::default() {
            if let Ok(s) = State::load() {
                let _ = h.over(s).save();
            }
        }
        let _ = std::fs::remove_file(file());
        h
    }
    /// The settings with these choices on top.
    pub fn over(&self, mut s: State) -> State {
        let turn = |v: &mut Vec<PathBuf>| {
            if !v.is_empty() {
                let n = self.skip as usize % v.len();
                v.rotate_left(n);
            }
        };
        turn(&mut s.shuffle.pictures);
        s.moments.values_mut().for_each(turn);
        if let Some(p) = self.picture.as_ref().filter(|p| p.exists()) {
            s.displays.values_mut().for_each(|d| *d = p.clone());
        }
        s.running = self.paused.map_or(s.running, |p| !p);
        s.widgets_on = self.widgets.unwrap_or(s.widgets_on);
        s
    }
    /// The next picture: a turn ahead where pictures take turns, otherwise the one after `now` in the pool.
    pub fn next(&mut self, s: &State, now: Option<&PathBuf>) {
        if s.shuffle.every > 0 || !s.moments.is_empty() {
            self.skip += 1;
        } else if !s.pool.is_empty() {
            let i = now.and_then(|n| s.pool.iter().position(|p| p == n)).map_or(0, |i| (i + 1) % s.pool.len());
            self.picture = Some(s.pool[i].clone());
        }
        self.paused = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn next_goes_on_from_the_picture_that_shows() {
        let mut s = State { pool: ["a", "b", "c"].map(PathBuf::from).to_vec(), ..State::default() };
        let mut h = Hand::default();
        h.next(&s, Some(&"b".into()));
        assert_eq!(h.picture, Some("c".into()));
        h.next(&s, Some(&"c".into()));
        assert_eq!((h.picture.clone(), h.skip), (Some("a".into()), 0));
        s.shuffle = state::Shuffle { every: 60, pictures: ["x", "y", "z"].map(PathBuf::from).to_vec() };
        let mut h = Hand::default();
        h.next(&s, None);
        assert_eq!((h.skip, h.over(s).shuffle.pictures[0].clone()), (1, "y".into()));
    }
    #[test]
    fn pause_and_widgets_are_on_top_of_the_settings() {
        let s = Hand { paused: Some(true), widgets: Some(true), ..Hand::default() }.over(State::default());
        assert!(!s.running && s.widgets_on);
        assert_eq!(Hand::default().over(State::default()), State::default());
    }
}
