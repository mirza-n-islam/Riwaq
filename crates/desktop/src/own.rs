//! Pictures people add themselves. They are checked, copied into Riwaq's own folder and never sent anywhere.
use anyhow::{bail, ensure, Context, Result};
use image::{codecs::jpeg::JpegEncoder, metadata::Orientation, DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use riwaq_core::{paths, state, State};
use serde::{Deserialize, Serialize};
use std::{fs, io::Cursor, path::PathBuf, time::SystemTime};

const MAX_BYTES: usize = 60_000_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Own {
    pub id: String,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub file: String,
    /// Kept until the next start, so Undo works.
    #[serde(default)]
    pub removed: bool,
}

fn index() -> PathBuf {
    paths::own_dir().join("own.json")
}
pub fn list() -> Vec<Own> {
    state::read_json(&index()).unwrap_or_default()
}
fn save(v: &[Own]) -> Result<()> {
    state::write_json(&index(), &v)
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() < 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub fn file(id: &str) -> Option<PathBuf> {
    list().into_iter().find(|o| o.id == id).map(|o| paths::own_dir().join(o.file))
}

pub fn add(bytes: &[u8], title: &str) -> Result<Own> {
    ensure!(bytes.len() <= MAX_BYTES, "It is larger than 60 MB.");
    let format = image::guess_format(bytes).ok().filter(|f| matches!(f, ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP));
    let Some(format) = format else { bail!("Use a JPG, PNG or WebP picture.") };
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(1 << 30);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().context("The picture is damaged.")?;
    let turn = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut im = DynamicImage::from_decoder(decoder).context("The picture is damaged.")?;
    im.apply_orientation(turn);
    ensure!(im.width() >= 320 && im.height() >= 200, "It is too small for a wallpaper.");

    let dir = paths::own_dir();
    fs::create_dir_all(&dir)?;
    let id = format!("own{}", SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_micros());
    // photos taken sideways are stored upright, everything else is kept exactly as it was
    let (name, stored) = if turn == Orientation::NoTransforms {
        let ext = match format {
            ImageFormat::Png => "png",
            ImageFormat::WebP => "webp",
            _ => "jpg",
        };
        (format!("{id}.{ext}"), bytes.to_vec())
    } else {
        (format!("{id}.jpg"), jpeg(&im, 95)?)
    };
    fs::write(dir.join(&name), &stored)?;
    fs::write(dir.join(format!("{id}-f.jpg")), jpeg(&im.thumbnail(1600, 1600), 86)?)?;
    fs::write(dir.join(format!("{id}-t.jpg")), jpeg(&im.thumbnail(720, 720), 82)?)?;
    let title: String = title.trim().chars().filter(|c| !c.is_control()).take(60).collect();
    let own = Own {
        id,
        title: if title.is_empty() { "My wallpaper".into() } else { title },
        width: im.width(),
        height: im.height(),
        bytes: stored.len() as u64,
        file: name,
        removed: false,
    };
    let mut all = list();
    all.insert(0, own.clone());
    save(&all)?;
    Ok(own)
}

fn jpeg(im: &DynamicImage, quality: u8) -> Result<Vec<u8>> {
    let mut v = vec![];
    JpegEncoder::new_with_quality(&mut v, quality).encode_image(&im.to_rgb8())?;
    Ok(v)
}

pub fn set_removed(id: &str, removed: bool) -> Result<()> {
    let mut all = list();
    let o = all.iter_mut().find(|o| o.id == id).context("This picture is not in your library.")?;
    o.removed = removed;
    save(&all)
}

/// Deletes the copies that were removed last time. Only Riwaq's copies, never the original files.
pub fn purge() -> Result<()> {
    // a picture that is still on the desktop stays until another one takes its place
    let used = |o: &Own| {
        let p = paths::own_dir().join(&o.file);
        State::load().is_ok_and(|s| s.uses(&p))
    };
    let (gone, keep): (Vec<_>, Vec<_>) = list().into_iter().partition(|o| o.removed && !used(o));
    if gone.is_empty() {
        return Ok(());
    }
    for o in gone.iter().filter(|o| valid_id(&o.id)) {
        for f in [o.file.clone(), format!("{}-f.jpg", o.id), format!("{}-t.jpg", o.id)] {
            let _ = fs::remove_file(paths::own_dir().join(f));
        }
        let _ = fs::remove_file(paths::home().join("previews").join(format!("{}.jpg", o.id)));
    }
    save(&keep)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn picture(w: u32, h: u32, f: ImageFormat) -> Vec<u8> {
        let mut v = Cursor::new(vec![]);
        DynamicImage::new_rgb8(w, h).write_to(&mut v, f).unwrap();
        v.into_inner()
    }
    #[test]
    fn adds_removes_and_restores() {
        let home = std::env::temp_dir().join(format!("riwaq-own-{}", std::process::id()));
        std::env::set_var("RIWAQ_HOME", &home);
        let a = add(&picture(800, 500, ImageFormat::Png), "  My\nmosque ").unwrap();
        assert_eq!((a.title.as_str(), a.width, a.height), ("Mymosque", 800, 500));
        assert!(file(&a.id).unwrap().exists() && paths::own_dir().join(format!("{}-t.jpg", a.id)).exists());
        assert!(add(b"not a picture", "x").is_err());
        assert!(add(&picture(10, 10, ImageFormat::Jpeg), "x").is_err());
        set_removed(&a.id, true).unwrap();
        set_removed(&a.id, false).unwrap();
        purge().unwrap();
        assert!(file(&a.id).unwrap().exists());
        set_removed(&a.id, true).unwrap();
        purge().unwrap();
        assert!(list().is_empty() && !paths::own_dir().join(a.file).exists());
        fs::remove_dir_all(home).unwrap();
    }
    #[test]
    fn ids_cannot_leave_the_folder() {
        assert!(valid_id("own123") && valid_id("k_velvet"));
        assert!(!valid_id("../state") && !valid_id("") && !valid_id("a/b") && !valid_id("a.b"));
    }
}
