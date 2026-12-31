//! Which file belongs to a wallpaper, the smaller copies the window shows, and saving one to Downloads.
use crate::{own, service_file, Words};
use anyhow::{bail, ensure, Context, Result};
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, ImageReader};
use riwaq_core::{
    paths,
    state::{self, Item, Verse},
    State,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU32, Ordering},
    time::SystemTime,
};
use tauri::{AppHandle, Manager};

/// Wide enough for a sharp preview. A 5K original would take 59 MB of memory to show, this takes 15.
const WIDE: u32 = 2560;
/// Copies that are kept. The ones made first go first.
const KEEP: usize = 120;

pub fn library(app: &AppHandle) -> PathBuf {
    std::env::var_os("RIWAQ_LIBRARY")
        .map(PathBuf::from)
        .or_else(|| app.path().resource_dir().ok().map(|d| d.join("wallpapers")))
        .unwrap_or_default()
}

/// The upright versions, for a display that stands upright.
pub fn tall(app: &AppHandle) -> PathBuf {
    library(app).parent().map(|d| d.join("tall")).unwrap_or_default()
}

/// The best file there is for a wallpaper: a full-size copy if one was saved, otherwise the one that came with the app.
pub fn original(app: &AppHandle, id: &str) -> Option<PathBuf> {
    if !own::valid_id(id) {
        return None;
    }
    let mine = if id.starts_with("own") { own::file(id) } else { None };
    mine.into_iter()
        .chain([paths::home().join("library").join(format!("{id}.jpg")), library(app).join(format!("{id}-f.jpg"))])
        .find(|p| p.exists())
}

/// A picture for the detail page. It is made once and kept, and a small original is used as it is.
pub fn preview(dir: &Path, from: &Path, id: &str) -> Result<Vec<u8>> {
    let kept = dir.join(format!("{id}.jpg"));
    let age = |p: &Path| fs::metadata(p).and_then(|m| m.modified());
    if age(&kept).ok().zip(age(from).ok()).is_some_and(|(copy, first)| copy >= first) {
        return Ok(fs::read(&kept)?);
    }
    let reader = ImageReader::open(from)?.with_guessed_format()?;
    if reader.into_dimensions()?.0 <= WIDE {
        return Ok(fs::read(from)?);
    }
    let im = ImageReader::open(from)?.with_guessed_format()?.decode()?;
    let small = im.resize(WIDE, u32::MAX, FilterType::Triangle).into_rgb8();
    drop(im);
    let mut out = vec![];
    JpegEncoder::new_with_quality(&mut out, 88).encode_image(&small)?;
    // a full disk must not hide the picture
    let _ = keep(dir, &kept, &out);
    Ok(out)
}

fn keep(dir: &Path, file: &Path, bytes: &[u8]) -> Result<()> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    fs::create_dir_all(dir)?;
    let part = dir.join(format!("{}-{}.part", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    fs::write(&part, bytes)?;
    fs::rename(&part, file)?;
    let mut all: Vec<_> = fs::read_dir(dir)?.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    all.sort_by_key(|x| std::cmp::Reverse(x.0));
    for (_, p) in all.into_iter().skip(KEEP) {
        let _ = fs::remove_file(p);
    }
    Ok(())
}

/// A name in the Downloads folder that is not taken yet, so nothing is ever replaced.
pub fn free_name(app: &AppHandle, name: &str, ext: &str) -> Result<PathBuf> {
    let dir = app.path().download_dir().or_else(|_| app.path().home_dir().map(|h| h.join("Downloads")))?;
    fs::create_dir_all(&dir)?;
    let name: String = name.chars().map(|c| if c.is_alphanumeric() || " -_’'".contains(c) { c } else { '-' }).take(60).collect();
    let name = name.trim();
    let name = if name.is_empty() { "Riwaq" } else { name };
    Ok((1..).map(|n| dir.join(if n == 1 { format!("{name}.{ext}") } else { format!("{name} {n}.{ext}") })).find(|p| !p.exists()).expect("a free name"))
}

/// Saves the original, or a copy with one ayah or hadith drawn by the same code that draws the desktop.
pub fn download(app: &AppHandle, id: &str, title: &str, upright: bool, verse: Option<Verse>, words: Words) -> Result<PathBuf> {
    let from = original(app, id).context("This picture could not be found.")?;
    let from = if upright { state::upright(&from, 9, 16) } else { from };
    let Some(verse) = verse else {
        let ext = from.extension().and_then(|e| e.to_str()).unwrap_or("jpg");
        let to = free_name(app, title, ext)?;
        fs::copy(&from, &to)?;
        return Ok(to);
    };
    let to = free_name(app, &format!("{title} with {}", verse.reference.replace(':', ".")), "jpg")?;
    let widget: Item = serde_json::from_value(serde_json::json!({ "kind": "verse", "opacity": 40, "font": words.font }))?;
    let wish = State { widgets_on: true, widgets: vec![widget], verse, translation: words.translation, bangla: words.bangla, arabic_font: words.arabic_font, bangla_font: words.bangla_font, ..State::default() };
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_micros();
    let file = std::env::temp_dir().join(format!("riwaq-{since}.json"));
    state::write_json(&file, &wish)?;
    let mut c = Command::new(service_file());
    c.arg("--render").args([&file, &from, &to]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no console window
    }
    let r = c.output();
    let _ = fs::remove_file(&file);
    let r = r?;
    if !r.status.success() {
        bail!("{}", String::from_utf8_lossy(&r.stderr).trim());
    }
    ensure!(to.exists(), "The picture was not made.");
    Ok(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_pictures_get_a_smaller_copy_and_small_ones_do_not() {
        let dir = std::env::temp_dir().join(format!("riwaq-preview-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (id, w, h) in [("big", 3840, 2160), ("small", 1920, 1080)] {
            let f = dir.join(format!("{id}-f.jpg"));
            image::RgbImage::from_pixel(w, h, image::Rgb([20, 90, 70])).save(&f).unwrap();
            let v = preview(&dir.join("previews"), &f, id).unwrap();
            assert_eq!(image::load_from_memory(&v).unwrap().width(), w.min(WIDE));
            assert_eq!(dir.join("previews").join(format!("{id}.jpg")).exists(), w > WIDE);
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
