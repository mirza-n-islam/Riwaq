//! The Riwaq wallpaper service. It sleeps until the settings change or the words on the screen do.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod compose;
mod plan;
mod platform;

use anyhow::Result;
use chrono::Local;
use notify::{RecursiveMode, Watcher};
use riwaq_core::{paths, state, State, Status};
use std::{
    collections::{hash_map::DefaultHasher, HashMap},
    fs,
    hash::{Hash, Hasher},
    path::PathBuf,
    sync::mpsc::{channel, RecvTimeoutError},
    time::Duration,
};

fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--version") {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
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
        if e.is_ok_and(|e| !e.kind.is_access() && e.paths.iter().any(|p| p.ends_with("state.json"))) {
            let _ = tx.send(());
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
        let r = match wait {
            Some(s) => rx.recv_timeout(Duration::from_secs(s.min(3600))),
            None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match r {
            Ok(()) => {
                // a slider sends many changes, take the last one
                while rx.recv_timeout(Duration::from_millis(120)).is_ok() {}
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

#[derive(Default)]
struct Service {
    /// What each display shows now: a fingerprint of everything that went into it, and the file.
    shown: HashMap<String, (u64, PathBuf)>,
    status: Status,
}

impl Service {
    fn refresh(&mut self) -> Option<u64> {
        let s = match State::load() {
            Ok(s) => s,
            Err(_) if !paths::state_file().exists() => State::default(),
            Err(e) => {
                self.report(vec![], Some(format!("{e:#}")));
                return None;
            }
        };
        let screens = platform::screens();
        let list = screens.as_ref().map(|v| v.iter().map(|x| x.display.clone()).collect()).unwrap_or_default();
        let r = screens.and_then(|v| if s.running { self.show(&s, &v) } else { Ok(()) });
        self.report(list, r.err().map(|e| format!("{e:#}")));
        if s.running { plan::wait(&s, &Local::now()) } else { None }
    }

    fn show(&mut self, s: &State, screens: &[platform::Screen]) -> Result<()> {
        let now = Local::now();
        let blocks = plan::blocks(s, &now);
        let mut next = HashMap::new();
        for x in screens {
            let d = &x.display;
            let Some(src) = s.picture(&d.key, plan::minute(&now)) else { continue };
            let mut h = DefaultHasher::new();
            (src, fs::metadata(src).and_then(|m| m.modified()).ok(), d.width, d.height, s.fit, &blocks).hash(&mut h);
            let key = h.finish();
            let file = match self.shown.get(&x.id) {
                Some((k, f)) if *k == key && f.exists() => f.clone(),
                _ => {
                    // a new name each time, because some systems ignore a file that changed in place
                    let f = paths::screen_dir().join(format!("{}-{key:016x}.jpg", d.key));
                    if !f.exists() {
                        compose::compose(src, &f, d.width, d.height, s.fit, &blocks)?;
                    }
                    f
                }
            };
            next.insert(x.id.clone(), (key, file));
        }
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

    fn report(&mut self, displays: Vec<riwaq_core::Display>, error: Option<String>) {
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
