//! The Riwaq window. It edits the settings and quits when it is closed; the service keeps the wallpaper.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod facts;
mod own;

use own::Own;
use riwaq_core::{
    paths,
    state::{self, City, Fit, Item, Slot, Verse},
    State, Status,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::PathBuf, process::Command, sync::Mutex};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tauri::{http, ipc, AppHandle, Manager};

type Answer<T> = Result<T, String>;
fn say(e: impl std::fmt::Display) -> String {
    format!("{e:#}")
}

fn library(app: &AppHandle) -> PathBuf {
    std::env::var_os("RIWAQ_LIBRARY")
        .map(PathBuf::from)
        .or_else(|| app.path().resource_dir().ok().map(|d| d.join("wallpapers")))
        .unwrap_or_default()
}

/// The best file there is for a wallpaper: a full-size copy if one was saved, otherwise the one that came with the app.
fn picture(app: &AppHandle, id: &str) -> Option<PathBuf> {
    if !own::valid_id(id) {
        return None;
    }
    own::file(id)
        .into_iter()
        .chain([paths::home().join("library").join(format!("{id}.jpg")), library(app).join(format!("{id}-f.jpg"))])
        .find(|p| p.exists())
}

#[derive(Serialize)]
struct Boot {
    ui: Option<Value>,
    own: Vec<Own>,
    displays: Vec<Shown>,
    autostart: bool,
    version: &'static str,
}
#[derive(Serialize)]
struct Shown {
    width: u32,
    height: u32,
}

#[tauri::command]
fn boot(window: tauri::WebviewWindow) -> Boot {
    let _ = own::purge();
    if paths::state_file().exists() {
        start_service();
    }
    // the service numbers displays the same way, so its list wins when it is running
    let mut displays: Vec<_> = state::read_json::<Status>(&paths::status_file())
        .map(|s| s.displays.iter().map(|d| Shown { width: d.width, height: d.height }).collect())
        .unwrap_or_default();
    if displays.is_empty() {
        displays = window
            .available_monitors()
            .unwrap_or_default()
            .iter()
            .map(|m| Shown { width: m.size().width, height: m.size().height })
            .collect();
    }
    Boot {
        ui: state::read_json(&ui_file()).ok(),
        own: own::list().into_iter().filter(|o| !o.removed).collect(),
        displays,
        autostart: launcher().and_then(|l| l.is_enabled().map_err(say)).unwrap_or(false),
        version: env!("CARGO_PKG_VERSION"),
    }
}

fn ui_file() -> PathBuf {
    paths::home().join("window.json")
}

#[tauri::command]
fn save_ui(ui: Value) -> Answer<()> {
    state::write_json(&ui_file(), &ui).map_err(say)
}

#[tauri::command]
fn today(adjust: i8, lat: f64, lon: f64) -> facts::Facts {
    facts::today(adjust.clamp(-2, 2), lat.clamp(-89.0, 89.0), lon.clamp(-180.0, 180.0))
}

/// What the window asks for. Wallpapers are named by id, so the page can never point at other files.
#[derive(Deserialize)]
struct Wish {
    running: bool,
    displays: BTreeMap<String, String>,
    mirror: bool,
    fit: Fit,
    widgets_on: bool,
    translation: bool,
    bangla: bool,
    widgets: Vec<Item>,
    verse: Verse,
    note: String,
    dhikr: u8,
    hijri_adjust: i8,
    city: City,
    slots: Vec<(u16, String)>,
}

#[tauri::command]
fn apply(app: AppHandle, wish: Wish) -> Answer<()> {
    let s = State {
        running: wish.running,
        displays: wish.displays.into_iter().filter_map(|(k, id)| picture(&app, &id).map(|p| (k, p))).collect(),
        mirror: wish.mirror,
        fit: wish.fit,
        widgets_on: wish.widgets_on,
        translation: wish.translation,
        bangla: wish.bangla,
        widgets: wish.widgets,
        verse: wish.verse,
        note: wish.note.chars().take(80).collect(),
        dhikr: wish.dhikr,
        hijri_adjust: wish.hijri_adjust.clamp(-2, 2),
        city: wish.city,
        slots: wish.slots.into_iter().filter_map(|(from, id)| picture(&app, &id).map(|path| Slot { from, path })).collect(),
    };
    if State::load().is_ok_and(|old| old == s) {
        return Ok(());
    }
    s.save().map_err(say)?;
    start_service();
    Ok(())
}

#[tauri::command]
fn add_own(request: ipc::Request<'_>) -> Answer<Own> {
    let ipc::InvokeBody::Raw(bytes) = request.body() else { return Err("No picture was received.".into()) };
    let title = request.headers().get("x-title").and_then(|v| v.to_str().ok()).unwrap_or_default();
    own::add(bytes, &unescape(title)).map_err(|e| e.to_string())
}

/// Undoes encodeURIComponent, because headers carry only plain letters.
fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten().and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(hex.unwrap_or(b[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[tauri::command]
fn remove_own(id: String, removed: bool) -> Answer<()> {
    own::set_removed(&id, removed).map_err(say)
}

#[tauri::command]
fn export_theme(app: AppHandle, theme: Value) -> Answer<String> {
    let name: String = theme["label"].as_str().unwrap_or("theme").to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).take(40).collect();
    let dir = app.path().download_dir().or_else(|_| app.path().home_dir().map(|h| h.join("Downloads"))).map_err(say)?;
    fs::create_dir_all(&dir).map_err(say)?;
    let p = (0..)
        .map(|n| dir.join(if n == 0 { format!("{name}.riwaq-theme.json") } else { format!("{name}-{n}.riwaq-theme.json") }))
        .find(|p| !p.exists())
        .expect("a free name");
    fs::write(&p, serde_json::to_vec_pretty(&theme).map_err(say)?).map_err(say)?;
    Ok(p.display().to_string())
}

#[derive(Serialize)]
struct Usage {
    alive: bool,
    memory: u64,
    cpu: f32,
    error: Option<String>,
}

#[tauri::command]
fn usage(sys: tauri::State<'_, Mutex<System>>) -> Usage {
    let status: Status = state::read_json(&paths::status_file()).unwrap_or_default();
    let pid = Pid::from_u32(status.pid);
    let mut sys = sys.lock().unwrap_or_else(|e| e.into_inner());
    sys.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing().with_cpu().with_memory());
    match sys.process(pid).filter(|p| p.name().to_string_lossy().contains("riwaq")) {
        Some(p) => Usage { alive: true, memory: p.memory(), cpu: p.cpu_usage(), error: status.error },
        None => Usage { alive: false, memory: 0, cpu: 0.0, error: None },
    }
}

fn service_file() -> PathBuf {
    let name = if cfg!(windows) { "riwaq-service.exe" } else { "riwaq-service" };
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(name))).unwrap_or_else(|| name.into())
}

/// Starting it twice is harmless: a second copy sees the first and leaves.
fn start_service() {
    let mut c = Command::new(service_file());
    c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    match c.spawn() {
        // collect it if it leaves early, so no dead process is left behind
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(e) => eprintln!("could not start {}: {e}", service_file().display()),
    }
}

fn launcher() -> Answer<auto_launch::AutoLaunch> {
    let path = service_file();
    let mut b = auto_launch::AutoLaunchBuilder::new();
    let path = path.to_string_lossy();
    // Windows reads this as a command line, and a user name can hold a space
    let path = if cfg!(windows) { format!("\"{path}\"") } else { path.into_owned() };
    b.set_app_name("Riwaq").set_app_path(&path);
    #[cfg(target_os = "macos")]
    b.set_use_launch_agent(true);
    b.build().map_err(say)
}

#[tauri::command]
fn autostart(on: bool) -> Answer<()> {
    let l = launcher()?;
    if on { l.enable() } else { l.disable() }.map_err(say)
}

/// Serves the small and medium pictures to the window: `lib/<name>.jpg` and `own/<name>.jpg`.
fn serve(app: &AppHandle, path: &str) -> http::Response<Vec<u8>> {
    let mut parts = path.trim_start_matches('/').splitn(2, '/');
    let dir = match parts.next() {
        Some("lib") => Some(library(app)),
        Some("own") => Some(paths::own_dir()),
        _ => None,
    };
    let name = parts.next().and_then(|n| n.strip_suffix(".jpg")).filter(|n| n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'));
    let body = dir.zip(name).and_then(|(d, n)| fs::read(d.join(format!("{n}.jpg"))).ok());
    let r = http::Response::builder().header("Content-Type", "image/jpeg").header("Cache-Control", "max-age=86400");
    match body {
        Some(b) => r.body(b),
        None => r.status(404).body(vec![]),
    }
    .expect("a valid answer")
}

fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(System::new()))
        .register_asynchronous_uri_scheme_protocol("riwaq", |ctx, req, done| {
            let app = ctx.app_handle().clone();
            std::thread::spawn(move || done.respond(serve(&app, req.uri().path())));
        })
        .invoke_handler(tauri::generate_handler![boot, save_ui, today, apply, add_own, remove_own, export_theme, usage, autostart])
        .run(tauri::generate_context!())
        .expect("the window could not open");
}

#[cfg(test)]
mod tests {
    #[test]
    fn titles_survive_the_header() {
        assert_eq!(super::unescape("Fajr%20%E2%80%93%20100%25"), "Fajr – 100%");
        assert_eq!(super::unescape("50%"), "50%");
    }
}
