//! One small adapter per system. Each only knows how to list displays and set a picture.
use crate::compose::Block;
use riwaq_core::Display;
use std::path::Path;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as os;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as os;
#[cfg(windows)]
mod counter;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use self::windows as os;

/// A display and the name the system uses for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub display: Display,
    pub id: String,
    /// Left, top, width and height on the desktop, in the system's own units.
    pub rect: [f64; 4],
}

/// The main display comes first and has the key "1".
pub fn screens() -> anyhow::Result<Vec<Screen>> {
    os::screens()
}

/// Sets every display in one go, because some desktops only accept one picture for all of them.
pub fn set(pictures: &[(&Screen, &Path)]) -> anyhow::Result<()> {
    os::set(pictures)
}

/// Whether a click on the desktop can reach a widget here. Elsewhere the counter is part of the picture.
pub const CLICKS: bool = cfg!(windows);

/// A widget that can be clicked, and the display it is on.
#[derive(Clone, Debug, PartialEq)]
pub struct Live {
    pub rect: [f64; 4],
    pub block: Block,
}

/// Shows exactly these on the desktop. An empty list takes them away.
pub fn live(list: Vec<Live>) {
    #[cfg(windows)]
    counter::show(list);
    #[cfg(not(windows))]
    drop(list);
}
