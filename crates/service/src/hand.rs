//! The four things in the tray or menu bar menu. Each one writes a small file, and the service that watches it does the rest.
use riwaq_core::{tray::Hand, zone, State};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
pub enum Pick {
    Next = 1,
    Pause,
    Widgets,
    Open,
}

/// The settings with everything chosen here before, or nothing while they cannot be read.
fn now() -> Option<(Hand, State, State)> {
    let (h, s) = (Hand::load(), State::load().ok()?);
    let over = h.over(s.clone());
    Some((h, s, over))
}

/// The lines of the menu, and whether each has a tick.
pub fn menu() -> [(Pick, &'static str, bool); 4] {
    let s = now().map(|x| x.2).unwrap_or_default();
    [
        (Pick::Next, "Next wallpaper", false),
        (Pick::Pause, if s.running { "Pause" } else { "Go on" }, false),
        (Pick::Widgets, "Widgets", s.widgets_on),
        (Pick::Open, "Open Riwaq", false),
    ]
}

pub fn pick(n: usize) {
    let Some((p, ..)) = menu().into_iter().find(|m| m.0 as usize == n) else { return };
    if p == Pick::Open {
        return open();
    }
    let Some((mut h, s, over)) = now() else { return };
    match p {
        Pick::Next => {
            let t = zone::now(&s.zone);
            let shows = over.picture("1", &t.naive_local(), t.offset().local_minus_utc() / 60).cloned();
            h.next(&s, shows.as_ref());
        }
        Pick::Pause => h.paused = Some(over.running),
        _ => h.widgets = Some(!over.widgets_on),
    }
    let _ = h.save();
}

/// Riwaq itself: beside the service, and on a Mac the app around it.
pub fn app() -> Option<PathBuf> {
    let me = std::env::current_exe().ok()?;
    if cfg!(target_os = "macos") {
        return me.ancestors().skip(1).filter(|p| p.extension().is_some_and(|e| e == "app")).last().map(PathBuf::from).filter(|p| p != &me);
    }
    Some(me.with_file_name(if cfg!(windows) { "riwaq.exe" } else { "riwaq" }))
}

fn open() {
    if crate::platform::raise() {
        return;
    }
    let Some(app) = app().filter(|p| p.exists()) else { return };
    let mut c = if cfg!(target_os = "macos") { std::process::Command::new("/usr/bin/open") } else { std::process::Command::new(&app) };
    if cfg!(target_os = "macos") {
        c.arg(&app);
    }
    if let Ok(mut child) = c.spawn() {
        std::thread::spawn(move || child.wait());
    }
}
