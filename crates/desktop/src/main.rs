//! The Riwaq window. It edits the settings and quits when it is closed; the service keeps the wallpaper.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod facts;
mod own;
mod pictures;
mod shortcuts;
mod system;

use own::Own;
use riwaq_core::{
    dhikr::Count,
    paths,
    state::{self, Arabic, Bangla, City, Fit, Guests, Font, Item, Shuffle, Texts, Verse},
    tray::Hand,
    weather::Weather,
    State, Status,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::PathBuf, process::Command, sync::Mutex};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tauri::{http, ipc, AppHandle};

type Answer<T> = Result<T, String>;
fn say(e: impl std::fmt::Display) -> String {
    format!("{e:#}")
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
    x: i32,
}

#[tauri::command]
fn boot(window: tauri::WebviewWindow) -> Boot {
    let _ = own::purge();
    after_update();
    if paths::state_file().exists() {
        start_service();
    }
    // the service numbers displays the same way, so its list wins when it is running
    let mut displays: Vec<_> = state::read_json::<Status>(&paths::status_file())
        .map(|s| s.displays.iter().map(|d| Shown { width: d.width, height: d.height, x: d.x }).collect())
        .unwrap_or_default();
    if displays.is_empty() {
        // the main display comes first, as in the service
        let main = window.primary_monitor().ok().flatten().map(|m| *m.position());
        let mut found = window.available_monitors().unwrap_or_default();
        found.sort_by_key(|m| (Some(*m.position()) != main, m.position().x, m.position().y));
        displays = found.iter().map(|m| Shown { width: m.size().width, height: m.size().height, x: m.position().x }).collect();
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

/// Sets the dhikr counter when `to` is given, and says where it is. It can also be counted on the desktop itself.
#[tauri::command]
fn count(to: Option<Count>) -> Answer<Option<Count>> {
    if let Some(c) = to {
        c.save().map_err(say)?;
    }
    Ok(Count::load())
}

#[tauri::command]
fn save_ui(ui: Value) -> Answer<()> {
    state::write_json(&ui_file(), &ui).map_err(say)
}

#[tauri::command]
fn today(adjust: i8, lat: f64, lon: f64, zone: String) -> facts::Facts {
    facts::today(adjust.clamp(-2, 2), lat.clamp(-89.0, 89.0), lon.clamp(-180.0, 180.0), &zone)
}

/// The weather for the preview of its widget. The window only asks while that widget is on.
#[derive(Serialize)]
struct Sky {
    temp: f64,
    high: f64,
    low: f64,
    words: &'static str,
}
#[tauri::command(async)]
fn weather(city: City) -> Answer<Sky> {
    let w = match Weather::load().filter(|w| w.fresh(&city, chrono::Utc::now().timestamp())) {
        Some(w) => w,
        None => riwaq_core::weather::fetch(&city).map_err(say)?,
    };
    Ok(Sky { temp: w.temp, high: w.high, low: w.low, words: w.words() })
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
    arabic_font: Arabic,
    bangla_font: Bangla,
    zone: String,
    all_prayers: bool,
    ramadan: Guests,
    pool: Vec<String>,
    tray: bool,
    widgets: Vec<Item>,
    verse: Verse,
    #[serde(default)]
    texts: Texts,
    note: String,
    dhikr_turns: Vec<String>,
    dhikr_words: Vec<String>,
    hijri_adjust: i8,
    city: City,
    #[serde(default)]
    fahrenheit: bool,
    #[serde(default)]
    hour12: bool,
    /// Minutes between two pictures, and the pictures that take turns.
    shuffle: Turns,
    /// Pictures for the parts of the day and for the days of the Islamic calendar.
    moments: BTreeMap<String, Vec<String>>,
    seasons: BTreeMap<String, Vec<String>>,
    season_text: bool,
}
#[derive(Deserialize)]
struct Turns {
    every: u32,
    pictures: Vec<String>,
}

#[tauri::command]
fn apply(app: AppHandle, wish: Wish) -> Answer<()> {
    let files = |ids: Vec<String>| ids.iter().filter_map(|id| pictures::original(&app, id)).collect::<Vec<_>>();
    let named = |m: BTreeMap<String, Vec<String>>| m.into_iter().map(|(k, v)| (k, files(v))).filter(|(_, v)| !v.is_empty()).collect();
    let s = State {
        running: wish.running,
        displays: wish.displays.into_iter().filter_map(|(k, id)| pictures::original(&app, &id).map(|p| (k, p))).collect(),
        mirror: wish.mirror,
        fit: wish.fit,
        widgets_on: wish.widgets_on,
        translation: wish.translation,
        bangla: wish.bangla,
        arabic_font: wish.arabic_font,
        bangla_font: wish.bangla_font,
        zone: wish.zone,
        all_prayers: wish.all_prayers,
        ramadan: wish.ramadan,
        pool: files(wish.pool),
        tray: wish.tray,
        widgets: wish.widgets,
        verse: wish.verse,
        texts: wish.texts,
        note: wish.note.chars().take(80).collect(),
        dhikr_turns: wish.dhikr_turns,
        dhikr_words: wish.dhikr_words,
        hijri_adjust: wish.hijri_adjust.clamp(-2, 2),
        city: wish.city,
        fahrenheit: wish.fahrenheit,
        hour12: wish.hour12,
        slots: vec![],
        shuffle: Shuffle { every: wish.shuffle.every.min(7 * 24 * 60), pictures: files(wish.shuffle.pictures) },
        moments: named(wish.moments),
        seasons: named(wish.seasons),
        season_text: wish.season_text,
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
    let name = theme["label"].as_str().unwrap_or("theme").to_lowercase().replace(' ', "-");
    let p = pictures::free_name(&app, &name, "riwaq-theme.json").map_err(say)?;
    fs::write(&p, serde_json::to_vec_pretty(&theme).map_err(say)?).map_err(say)?;
    Ok(p.display().to_string())
}

/// How the words on a saved picture look.
#[derive(Default, Deserialize)]
pub struct Words {
    pub translation: bool,
    pub bangla: bool,
    pub arabic_font: Arabic,
    pub bangla_font: Bangla,
    pub font: Font,
}

/// Saves a wallpaper to Downloads, with or without an ayah or hadith on it, and says where.
#[tauri::command(async)]
fn download(app: AppHandle, id: String, title: String, tall: bool, verse: Option<Verse>, words: Words) -> Answer<String> {
    pictures::download(&app, &id, &title, tall, verse, words).map(|p| p.display().to_string()).map_err(say)
}

#[tauri::command(async)]
fn lock_screen(app: AppHandle, id: String) -> Answer<()> {
    system::lock_screen(&pictures::original(&app, &id).ok_or("This picture could not be found.")?).map_err(say)
}

#[tauri::command]
fn dress(window: tauri::WebviewWindow, bar: String, text: String, dark: bool) -> Answer<()> {
    let (Some(bar), Some(text)) = (system::hex(&bar), system::hex(&text)) else { return Err("These are not colors.".into()) };
    system::dress(&window, bar, text, dark).map_err(say)
}

#[tauri::command]
fn icon(window: tauri::WebviewWindow, request: ipc::Request<'_>) -> Answer<()> {
    let ipc::InvokeBody::Raw(rgba) = request.body() else { return Err("No picture was received.".into()) };
    system::icon(&window, rgba.clone()).map_err(say)
}

#[tauri::command]
fn full_screen(window: tauri::WebviewWindow, on: bool) -> Answer<()> {
    window.set_fullscreen(on).map_err(say)
}

#[tauri::command]
fn open_link(url: String) -> Answer<()> {
    system::open(&url).map_err(say)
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
    let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)) else { return name.into() };
    // in Riwaq.app the service is an app of its own, see service.plist
    let helper = dir.join("../Helpers/Riwaq Service.app/Contents/MacOS").join(name);
    if cfg!(target_os = "macos") {
        if let Ok(p) = helper.canonicalize() {
            return p;
        }
    }
    dir.join(name)
}

/// What was chosen in the tray since the last look, with the picture by its id.
#[tauri::command]
fn hand() -> Value {
    let h = Hand::take();
    let id = h.picture.as_ref().and_then(|p| p.file_stem()?.to_str()).map(|n| n.trim_end_matches("-f"));
    serde_json::json!({ "skip": h.skip, "picture": id, "paused": h.paused, "widgets": h.widgets })
}

/// Another program that draws over Riwaq's wallpaper, if one is running.
#[tauri::command(async)]
fn covered() -> Option<&'static str> {
    if !cfg!(windows) {
        return None;
    }
    let mut sys = System::new();
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let on = |list: &[&str]| sys.processes().values().any(|p| list.iter().any(|n| p.name().eq_ignore_ascii_case(n)));
    [("Wallpaper Engine", &["wallpaper32.exe", "wallpaper64.exe"][..]), ("Lively Wallpaper", &["Lively.exe"])].into_iter().find(|(_, l)| on(l)).map(|(n, _)| n)
}

/// The service of an older version may still run after an update, and it does not know the new settings.
/// On Windows the installer has stopped it already.
fn after_update() {
    let status: Status = state::read_json(&paths::status_file()).unwrap_or_default();
    if status.pid != 0 && status.version != env!("CARGO_PKG_VERSION") {
        let (mut sys, pid) = (System::new(), Pid::from_u32(status.pid));
        sys.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing());
        if let Some(p) = sys.process(pid).filter(|p| p.name().to_string_lossy().contains("riwaq-service")) {
            p.kill();
            p.wait();
        }
    }
    // up to 1.1.1 the service was in another place, where the Mac would look for it at the next start
    #[cfg(target_os = "macos")]
    if let (Some(home), Ok(l)) = (std::env::var_os("HOME"), launcher()) {
        let agent = PathBuf::from(home).join("Library/LaunchAgents/Riwaq.plist");
        if fs::read_to_string(agent).is_ok_and(|t| !t.contains(&*service_file().to_string_lossy())) {
            let _ = l.enable();
        }
    }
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

/// Serves pictures to the window: `lib/<name>.jpg` and `own/<name>.jpg`. The large `-l` ones are made when they are first asked for.
fn serve(app: &AppHandle, path: &str) -> http::Response<Vec<u8>> {
    let mut parts = path.trim_start_matches('/').splitn(2, '/');
    let dir = match parts.next() {
        Some("lib") => Some(pictures::library(app)),
        Some("tall") => Some(pictures::tall(app)),
        Some("own") => Some(paths::own_dir()),
        _ => None,
    };
    let name = parts.next().and_then(|n| n.strip_suffix(".jpg")).filter(|n| n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'));
    let body = dir.zip(name).and_then(|(d, n)| match n.strip_suffix("-l") {
        Some(id) => pictures::preview(&paths::home().join("previews"), &pictures::original(app, id)?, id).ok(),
        None => fs::read(d.join(format!("{n}.jpg"))).ok(),
    });
    let r = http::Response::builder().header("Content-Type", "image/jpeg").header("Cache-Control", "max-age=86400").header("Access-Control-Allow-Origin", "*");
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
        .invoke_handler(tauri::generate_handler![boot, count, save_ui, today, weather, apply, add_own, remove_own, export_theme, download, lock_screen, dress, icon, full_screen, open_link, usage, autostart, hand, covered])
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
