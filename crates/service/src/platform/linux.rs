use super::Screen;
use anyhow::{bail, Context, Result};
use riwaq_core::Display;
use std::{path::Path, process::Command};
use x11rb::{connection::Connection, protocol::randr::ConnectionExt as _};

/// XWayland answers these questions too, so one path covers X11 and most Wayland desktops.
pub fn screens() -> Result<Vec<Screen>> {
    let found = x11().or_else(|_| drm())?;
    if found.is_empty() {
        bail!("no display found");
    }
    Ok(found)
}

fn x11() -> Result<Vec<Screen>> {
    let (c, n) = x11rb::connect(None)?;
    let root = c.setup().roots[n].root;
    let mut m = c.randr_get_monitors(root, true)?.reply()?.monitors;
    m.sort_by_key(|m| (!m.primary, m.x, m.y));
    m.iter()
        .enumerate()
        .map(|(i, m)| {
            let id = String::from_utf8(c.get_atom_name_reply(m.name)?)?;
            Ok(Screen { rect: [m.x as f64, m.y as f64, m.width as f64, m.height as f64], ..screen(i, id, m.width as u32, m.height as u32) })
        })
        .collect()
}

trait AtomName {
    fn get_atom_name_reply(&self, a: u32) -> Result<Vec<u8>>;
}
impl<C: Connection> AtomName for C {
    fn get_atom_name_reply(&self, a: u32) -> Result<Vec<u8>> {
        Ok(x11rb::protocol::xproto::ConnectionExt::get_atom_name(self, a)?.reply()?.name)
    }
}

fn drm() -> Result<Vec<Screen>> {
    let mut v = vec![];
    for e in std::fs::read_dir("/sys/class/drm")?.flatten() {
        let p = e.path();
        let read = |f| std::fs::read_to_string(p.join(f)).unwrap_or_default();
        if read("status").trim() != "connected" {
            continue;
        }
        if let Some((w, h)) = read("modes").lines().next().and_then(|l| l.split_once('x')) {
            let name = e.file_name().to_string_lossy().split_once('-').map(|x| x.1.to_string());
            v.push(screen(v.len(), name.unwrap_or_default(), w.parse()?, h.trim_end_matches('i').parse()?));
        }
    }
    Ok(v)
}

fn screen(i: usize, id: String, width: u32, height: u32) -> Screen {
    Screen { display: Display { key: (i + 1).to_string(), name: id.clone(), width, height, x: 0 }, id, rect: [0.0, 0.0, width as f64, height as f64] }
}

fn run(cmd: &str, args: &[&str]) -> Result<()> {
    let o = Command::new(cmd).args(args).output().with_context(|| format!("{cmd} is not installed"))?;
    if !o.status.success() {
        bail!("{cmd}: {}", String::from_utf8_lossy(&o.stderr).trim());
    }
    Ok(())
}

pub fn set(p: &[(&Screen, &Path)]) -> Result<()> {
    let desk = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    let main = p.first().context("nothing to set")?.1.to_str().context("the path is not valid text")?;
    let uri = format!("file://{main}");
    let has = |s: &str| desk.split(':').any(|d| d == s);
    if has("gnome") || has("unity") || has("budgie") || has("pantheon") || has("ubuntu") {
        let k = "org.gnome.desktop.background";
        run("gsettings", &["set", k, "picture-options", "zoom"])?;
        let _ = run("gsettings", &["set", k, "picture-uri-dark", &uri]);
        return run("gsettings", &["set", k, "picture-uri", &uri]);
    }
    if has("x-cinnamon") || has("cinnamon") {
        return run("gsettings", &["set", "org.cinnamon.desktop.background", "picture-uri", &uri]);
    }
    if has("mate") {
        return run("gsettings", &["set", "org.mate.background", "picture-filename", main]);
    }
    if has("kde") {
        return kde(p);
    }
    if has("xfce") {
        return xfce(p);
    }
    if std::env::var_os("SWAYSOCK").is_some() {
        for (s, f) in p {
            run("swaymsg", &["output", &s.id, "bg", f.to_str().unwrap_or(main), "fill"])?;
        }
        return Ok(());
    }
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        for (s, f) in p {
            let f = f.to_str().unwrap_or(main);
            let _ = run("hyprctl", &["hyprpaper", "preload", f]);
            run("hyprctl", &["hyprpaper", "wallpaper", &format!("{},{f}", s.id)])?;
        }
        return Ok(());
    }
    // plain X11 window managers
    run("feh", &p.iter().fold(vec!["--no-fehbg", "--bg-fill"], |mut a, x| {
        a.push(x.1.to_str().unwrap_or(main));
        a
    }))
    .with_context(|| format!("Riwaq does not know how to set the wallpaper on “{desk}”"))
}

fn kde(p: &[(&Screen, &Path)]) -> Result<()> {
    let list = serde_json::to_string(&p.iter().map(|x| format!("file://{}", x.1.display())).collect::<Vec<_>>())?;
    let js = format!(
        "const f={list};desktops().filter(d=>d.screen>=0).forEach(d=>{{d.wallpaperPlugin='org.kde.image';\
         d.currentConfigGroup=['Wallpaper','org.kde.image','General'];d.writeConfig('Image',f[d.screen]||f[0]);}});"
    );
    let a = ["org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell.evaluateScript", js.as_str()];
    run("qdbus6", &a).or_else(|_| run("qdbus", &a))
}

fn xfce(p: &[(&Screen, &Path)]) -> Result<()> {
    let o = Command::new("xfconf-query").args(["-c", "xfce4-desktop", "-l"]).output()?;
    let keys = String::from_utf8_lossy(&o.stdout).into_owned();
    let mut done = false;
    for k in keys.lines().filter(|k| k.ends_with("last-image")) {
        let f = p.iter().find(|x| k.contains(&format!("monitor{}/", x.0.id))).unwrap_or(&p[0]).1;
        run("xfconf-query", &["-c", "xfce4-desktop", "-p", k, "-s", f.to_str().context("bad path")?])?;
        done = true;
    }
    if !done {
        bail!("Xfce has no wallpaper setting to change yet. Set any wallpaper once in Xfce, then try again.");
    }
    Ok(())
}
