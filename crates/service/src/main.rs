//! The Riwaq wallpaper service. It sleeps until the settings change or the words on the screen do.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod compose;
mod hand;
mod plan;
mod platform;

use anyhow::Result;
use chrono::Utc;
use notify::{RecursiveMode, Watcher};
use compose::Share;
use riwaq_core::{paths, state, Display, state::{City, Fit, Kind}, tray::Hand, weather::{self, Weather}, zone, State, Status};
use std::{
    collections::{hash_map::DefaultHasher, HashMap},
    fs,
    hash::{Hash, Hasher},
    path::PathBuf,
    sync::mpsc::{channel, RecvTimeoutError},
    time::{Duration, Instant},
};

fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--version") {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if let Some(i) = std::env::args().position(|a| a == "--render") {
        return render(&std::env::args().skip(i + 1).collect::<Vec<_>>());
    }
    let once = std::env::args().any(|a| a == "--once");
    fs::create_dir_all(paths::home())?;
    // held for as long as the service lives, so there is only ever one
    let lock = fs::File::create(paths::home().join("service.lock"))?;
    if lock.try_lock().is_err() {
        return Ok(());
    }
    let (tx, rx) = channel();
    let mut watch = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
        if e.is_ok_and(|e| !e.kind.is_access() && e.paths.iter().any(|p| p.ends_with("state.json") || p.ends_with("weather.json") || p.ends_with("dhikr.json") || p.ends_with("tray.json"))) {
            let _ = tx.send(());
            platform::wake();
        }
    })?;
    watch.watch(&paths::home(), RecursiveMode::NonRecursive)?;

    let mut service = Service::default();
    loop {
        let wait = service.refresh();
        rest();
        if once {
            return Ok(());
        }
        // Sleeping laptops lose track of long waits, so look at the clock again at least once an hour when one is due.
        match platform::rest(&rx, wait.map(|s| Duration::from_secs(s.min(3600)))) {
            Ok(()) => {
                // a slider sends many changes, take the last one
                while platform::rest(&rx, Some(Duration::from_millis(120))).is_ok() {}
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

/// Makes one picture for the window: `--render <state file> <picture> <new file>`. Nothing on the desktop changes.
fn render(a: &[String]) -> Result<()> {
    let [state, src, out] = a else { anyhow::bail!("--render needs a state file, a picture and a new file") };
    let s: State = state::read_json(state.as_ref())?;
    let (w, h) = image::image_dimensions(src)?;
    let blocks = plan::blocks(&s, "1", &zone::now(&s.zone));
    compose::compose(src.as_ref(), out.as_ref(), w, h, Fit::Fill, None, !blocks.is_empty(), &blocks)
}

/// Each display's part of the whole desktop, for one picture across all of them.
fn shares(screens: &[platform::Screen]) -> Vec<Share> {
    let edge = |f: fn(&[f64; 4]) -> f64, pick: fn(f64, f64) -> f64, from: f64| screens.iter().map(|s| f(&s.rect)).fold(from, pick);
    let (l, t) = (edge(|r| r[0], f64::min, f64::MAX), edge(|r| r[1], f64::min, f64::MAX));
    let (w, h) = (edge(|r| r[0] + r[2], f64::max, f64::MIN) - l, edge(|r| r[1] + r[3], f64::max, f64::MIN) - t);
    screens.iter().map(|s| Share { part: [(s.rect[0] - l) / w, (s.rect[1] - t) / h, s.rect[2] / w, s.rect[3] / h], ratio: w / h }).collect()
}

#[derive(Default)]
struct Service {
    /// What each display shows now: a fingerprint of everything that went into it, and the file.
    shown: HashMap<String, (u64, PathBuf)>,
    status: Status,
    /// The last time the weather was asked for, and for which city.
    asked: Option<(Instant, City)>,
}

impl Service {
    fn refresh(&mut self) -> Option<u64> {
        let s = match State::load() {
            Ok(s) => Hand::load().over(s),
            Err(_) if !paths::state_file().exists() => State::default(),
            Err(e) => {
                self.report(vec![], Some(format!("{e:#}")));
                return None;
            }
        };
        let screens = platform::screens();
        let list = screens.as_ref().map(|v| v.iter().map(|s| Display { x: s.rect[0] as i32, ..s.display.clone() }).collect()).unwrap_or_default();
        let r = screens.and_then(|v| if s.running { self.show(&s, &v) } else { platform::live(vec![]); Ok(()) });
        platform::tray(s.tray);
        self.ask_weather(&s);
        self.report(list, r.err().map(|e| format!("{e:#}")));
        if s.running { plan::wait(&s, &zone::now(&s.zone)) } else { None }
    }

    /// Fetches the weather beside the main thread, so a slow connection never holds up the wallpaper.
    /// The new file wakes the service, which then draws it.
    fn ask_weather(&mut self, s: &State) {
        if !(s.running && s.widgets_on && s.widgets.iter().any(|w| w.kind == Kind::Weather)) || Weather::load().is_some_and(|w| w.fresh(&s.city, Utc::now().timestamp())) {
            return;
        }
        // a little under the wait, so the wake for the next try is never a second too early
        if self.asked.as_ref().is_some_and(|(t, c)| *c == s.city && t.elapsed() < Duration::from_secs(plan::RETRY as u64 - 60)) {
            return;
        }
        let city = s.city.clone();
        self.asked = Some((Instant::now(), city.clone()));
        std::thread::spawn(move || weather::fetch(&city));
    }

    fn show(&mut self, s: &State, screens: &[platform::Screen]) -> Result<()> {
        let now = zone::now(&s.zone);
        let span = s.fit == Fit::Span && screens.len() > 1;
        let shares = shares(screens);
        let mut next = HashMap::new();
        let mut live = vec![];
        for (x, share) in screens.iter().zip(shares) {
            let d = &x.display;
            let Some(src) = s.picture(if span { "1" } else { &d.key }, &now.naive_local(), now.offset().local_minus_utc() / 60) else { continue };
            let src = &if span { src.clone() } else { state::upright(src, d.width, d.height) };
            let blocks = plan::blocks(s, &d.key, &now);
            let dim = !blocks.is_empty();
            // a counter that can be clicked has a window of its own, so counting never makes a new wallpaper
            let (own, blocks): (Vec<_>, Vec<_>) = blocks.into_iter().partition(|b| b.counts && platform::CLICKS);
            live.extend(own.into_iter().map(|block| platform::Live { rect: x.rect, size: [d.width, d.height], block }));
            let mut h = DefaultHasher::new();
            (src, fs::metadata(src).and_then(|m| m.modified()).ok(), d.width, d.height, s.fit, span.then(|| format!("{share:?}")), dim, &blocks).hash(&mut h);
            let key = h.finish();
            let file = match self.shown.get(&x.id) {
                Some((k, f)) if *k == key && f.exists() => f.clone(),
                _ => {
                    // a new name each time, because some systems ignore a file that changed in place
                    let f = paths::screen_dir().join(format!("{}-{key:016x}.jpg", d.key));
                    if !f.exists() {
                        compose::compose(src, &f, d.width, d.height, s.fit, span.then_some(share), dim, &blocks)?;
                    }
                    f
                }
            };
            next.insert(x.id.clone(), (key, file));
        }
        platform::live(live);
        if next.is_empty() || next == self.shown {
            return Ok(());
        }
        let set: Vec<_> = screens.iter().filter_map(|x| next.get(&x.id).map(|n| (x, n.1.as_path()))).collect();
        platform::set(&set)?;
        // keep what is showing and what was showing before it, the desktop may still be fading between them
        let keep: Vec<_> = next.values().chain(self.shown.values()).map(|v| v.1.clone()).collect();
        for e in fs::read_dir(paths::screen_dir())?.flatten() {
            if !keep.contains(&e.path()) {
                let _ = fs::remove_file(e.path());
            }
        }
        self.shown = next;
        Ok(())
    }

    fn report(&mut self, displays: Vec<Display>, error: Option<String>) {
        let s = Status { pid: std::process::id(), version: env!("CARGO_PKG_VERSION").into(), displays, error };
        if s != self.status && state::write_json(&paths::status_file(), &s).is_ok() {
            self.status = s;
        }
    }
}

/// Gives memory back to the system after a picture has been made.
fn rest() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    unsafe {
        extern "C" {
            fn malloc_trim(pad: usize) -> i32;
        }
        malloc_trim(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn displays_side_by_side_share_one_picture() {
        let at = |rect| platform::Screen { display: Default::default(), id: String::new(), rect };
        let v = shares(&[at([0.0, 0.0, 1920.0, 1080.0]), at([-1920.0, 0.0, 1920.0, 1080.0])]);
        assert_eq!(v[0].part, [0.5, 0.0, 0.5, 1.0]);
        assert_eq!(v[1].part, [0.0, 0.0, 0.5, 1.0]);
        assert!((v[0].ratio - 32.0 / 9.0).abs() < 1e-9);
    }
}
