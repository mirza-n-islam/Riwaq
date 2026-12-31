//! One small adapter per system. Each only knows how to list displays and set a picture.
use crate::compose::Block;
use riwaq_core::Display;
use std::{
    path::Path,
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::Duration,
};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as os;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as os;
#[cfg(target_os = "macos")]
#[path = "counter_macos.rs"]
mod counter;
#[cfg(windows)]
#[path = "counter_windows.rs"]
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
pub const CLICKS: bool = cfg!(any(windows, target_os = "macos"));

/// A widget that can be clicked, and the display it is on.
#[derive(Clone, Debug, PartialEq)]
pub struct Live {
    pub rect: [f64; 4],
    /// Width and height in pixels, which a Mac counts apart from the desktop's own units.
    pub size: [u32; 2],
    pub block: Block,
}

/// Shows exactly these on the desktop. An empty list takes them away.
pub fn live(list: Vec<Live>) {
    #[cfg(any(windows, target_os = "macos"))]
    counter::show(list);
    #[cfg(target_os = "linux")]
    drop(list);
}

/// Shows or takes away the small icon with the menu. Linux desktops have no common place for one.
pub fn tray(on: bool) {
    #[cfg(any(windows, target_os = "macos"))]
    counter::tray(on);
    #[cfg(target_os = "linux")]
    let _ = on;
}

/// Brings Riwaq's window to the front if it is open. A Mac does that by itself when the app is opened again.
pub fn raise() -> bool {
    #[cfg(windows)]
    return counter::raise();
    #[cfg(not(windows))]
    false
}

/// Sleeps until there is word from `rx` or the time is up.
pub fn rest(rx: &Receiver<()>, wait: Option<Duration>) -> Result<(), RecvTimeoutError> {
    #[cfg(target_os = "macos")]
    return counter::rest(rx, wait);
    #[cfg(not(target_os = "macos"))]
    match wait {
        Some(d) => rx.recv_timeout(d),
        None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
    }
}

/// Call this from another thread after sending to that channel.
pub fn wake() {
    #[cfg(target_os = "macos")]
    counter::wake();
}
