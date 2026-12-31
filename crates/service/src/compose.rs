//! Fits a picture to a display and writes the chosen widgets on it.
//! Everything here is created for one picture and dropped again, so nothing stays in memory.
use anyhow::{Context, Result};
use cosmic_text::{fontdb, Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap};
use fast_image_resize::{images::Image as Fir, PixelType, ResizeAlg, ResizeOptions, Resizer};
use image::{codecs::jpeg::JpegEncoder, ImageReader, RgbImage};
use riwaq_core::state::{Align as Side, Arabic, Bangla, Fit, Font};
use std::{fs, io::BufWriter, path::Path, sync::Arc};

#[derive(Clone, Copy, Debug, Hash, PartialEq)]
pub enum Face {
    Quran,
    Arabic,
    Display,
    Text,
    Bangla,
    Strong,
}

#[derive(Clone, Debug, Hash, PartialEq)]
pub struct Line {
    pub text: String,
    pub face: Face,
    /// Thousandths of the screen width.
    pub size: u32,
    /// Hundredths of the size.
    pub leading: u32,
    pub quiet: bool,
}

#[derive(Clone, Debug, Hash, PartialEq)]
pub struct Block {
    /// Thousandths of the free space to the left and above.
    pub x: u16,
    pub y: u16,
    pub align: Side,
    /// How solid the panel is, 0 to 100.
    pub panel: u8,
    /// How see-through words and panel are together, 0 to 80.
    pub fade: u8,
    /// Hundredths.
    pub scale: u32,
    pub font: Font,
    pub arabic: Arabic,
    pub bangla: Bangla,
    pub lines: Vec<Line>,
    /// A click on it counts, where the system allows that.
    pub counts: bool,
}

const LIGHT: [u8; 3] = [248, 243, 233];
const QUIET: [u8; 3] = [227, 220, 203];

/// Where one display sits among all of them, as parts of the whole: left, top, width and height, and the shape of the whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub part: [f64; 4],
    pub ratio: f64,
}

pub fn compose(src: &Path, out: &Path, w: u32, h: u32, fit: Fit, share: Option<Share>, dim: bool, blocks: &[Block]) -> Result<()> {
    let img = ImageReader::open(src)
        .with_context(|| format!("{} is missing", src.display()))?
        .with_guessed_format()?
        .decode()
        .with_context(|| format!("{} is not a picture Riwaq can read", src.display()))?
        .into_rgb8();
    let mut px = place(img, w, h, fit, share)?;
    if dim {
        for v in px.iter_mut() {
            *v = (*v as u16 * 158 / 255) as u8; // the same 38% veil the design uses
        }
    }
    if !blocks.is_empty() {
        write_blocks(&mut px, blocks);
    }
    fs::create_dir_all(out.parent().context("no folder")?)?;
    let mut f = BufWriter::new(fs::File::create(out)?);
    JpegEncoder::new_with_quality(&mut f, 93).encode_image(&px)?;
    std::io::Write::flush(&mut f)?;
    Ok(())
}

fn place(img: RgbImage, w: u32, h: u32, fit: Fit, share: Option<Share>) -> Result<RgbImage> {
    let (iw, ih) = img.dimensions();
    if let Some(s) = share.filter(|_| fit == Fit::Span) {
        // the largest part of the picture with the shape of all displays together, then this display's piece of it
        let (vw, vh) = ((ih as f64 * s.ratio).min(iw as f64), (iw as f64 / s.ratio).min(ih as f64));
        let [x, y, pw, ph] = s.part;
        return resize(img, ((iw as f64 - vw) / 2.0 + x * vw, (ih as f64 - vh) / 2.0 + y * vh, pw * vw, ph * vh), w, h);
    }
    if (iw, ih) == (w, h) {
        return Ok(img);
    }
    if fit == Fit::Stretch {
        return resize(img, (0.0, 0.0, iw as f64, ih as f64), w, h);
    }
    let (kw, kh) = (w as f64 / iw as f64, h as f64 / ih as f64);
    let k = match fit {
        Fit::Fit => kw.min(kh),
        Fit::Center => 1.0,
        _ => kw.max(kh),
    };
    // the part of the picture that shows, and where it lands on the screen
    let (vw, vh) = ((w as f64 / k).min(iw as f64), (h as f64 / k).min(ih as f64));
    let (tw, th) = (((vw * k).round() as u32).clamp(1, w), ((vh * k).round() as u32).clamp(1, h));
    let d = resize(img, ((iw as f64 - vw) / 2.0, (ih as f64 - vh) / 2.0, vw, vh), tw, th)?;
    if (tw, th) == (w, h) {
        return Ok(d);
    }
    let mut back = RgbImage::from_pixel(w, h, image::Rgb([8, 20, 17]));
    image::imageops::replace(&mut back, &d, ((w - tw) / 2) as i64, ((h - th) / 2) as i64);
    Ok(back)
}

/// Scales one part of the picture, given as left, top, width and height, to `w` by `h`.
fn resize(img: RgbImage, part: (f64, f64, f64, f64), w: u32, h: u32) -> Result<RgbImage> {
    let (iw, ih) = img.dimensions();
    let s = Fir::from_vec_u8(iw, ih, img.into_raw(), PixelType::U8x3)?;
    let mut d = Fir::new(w, h, PixelType::U8x3);
    // rounding may put the far edge a hair outside the picture
    let (x, y) = (part.0.max(0.0), part.1.max(0.0));
    let (vw, vh) = (part.2.min(iw as f64 - x), part.3.min(ih as f64 - y));
    let o = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(fast_image_resize::FilterType::Lanczos3)).crop(x, y, vw, vh);
    Resizer::new().resize(&s, &mut d, &o)?;
    RgbImage::from_raw(w, h, d.into_vec()).context("resize")
}

fn fonts() -> FontSystem {
    let f = |b: &'static [u8]| fontdb::Source::Binary(Arc::new(b));
    let mut db = fontdb::Database::new();
    db.load_font_source(f(include_bytes!("../../../content/fonts/AmiriQuran-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/NotoSansArabic-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/PlayfairDisplay-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/TiroBangla-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/Inter-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/Inter-SemiBold.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/ScheherazadeNew-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/HindSiliguri-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/NotoSerifBengali-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/EBGaramond-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/Figtree-Regular.ttf")));
    db.load_font_source(f(include_bytes!("../../../content/fonts/Figtree-SemiBold.ttf")));
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

struct Laid {
    buf: Buffer,
    h: f32,
    w: f32,
    quiet: bool,
}

/// Something to write on: the wallpaper, or an empty sheet for a widget that has a window of its own.
trait Paper {
    /// The right and bottom edge.
    fn size(&self) -> (u32, u32);
    fn blend(&mut self, x: u32, y: u32, c: [u8; 3], a: f32);
}

impl Paper for RgbImage {
    fn size(&self) -> (u32, u32) {
        self.dimensions()
    }
    fn blend(&mut self, x: u32, y: u32, c: [u8; 3], a: f32) {
        let p = self.get_pixel_mut(x, y);
        for i in 0..3 {
            p[i] = (p[i] as f32 * (1.0 - a) + c[i] as f32 * a + 0.5) as u8;
        }
    }
}

/// One widget alone. Each pixel is blue, green, red and how solid it is, with the colors already multiplied by the last.
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub struct Sheet {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

impl Paper for Sheet {
    fn size(&self) -> (u32, u32) {
        // it is drawn on with the places of the whole display, so everything lands where it would on the wallpaper
        (self.x as u32 + self.w, self.y as u32 + self.h)
    }
    fn blend(&mut self, x: u32, y: u32, c: [u8; 3], a: f32) {
        let (Some(x), Some(y)) = (x.checked_sub(self.x as u32), y.checked_sub(self.y as u32)) else { return };
        let i = ((y * self.w + x) * 4) as usize;
        for (p, v) in self.px[i..i + 4].iter_mut().zip([c[2], c[1], c[0], 255]) {
            *p = (*p as f32 * (1.0 - a) + v as f32 * a + 0.5) as u8;
        }
    }
}

/// Draws one widget for a display of `w` by `h`, in the same place and size as it would have on the wallpaper.
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub fn sheet(b: &Block, w: u32, h: u32) -> Sheet {
    let mut fs = fonts();
    let p = place_block(&mut fs, b, w as f32, h as f32);
    let (x, y) = (p.x.floor(), p.y.floor());
    let (sw, sh) = ((p.x + p.w).ceil() - x, (p.y + p.h).ceil() - y);
    let mut s = Sheet { x: x as i32, y: y as i32, w: sw as u32, h: sh as u32, px: vec![] };
    // almost clear, not quite: Windows lets a click fall through a pixel that is fully clear
    s.px = [0, 0, 0, 1].repeat((s.w * s.h) as usize);
    write_block(&mut s, &mut fs, &mut SwashCache::new(), b, p, w as f32);
    s
}

fn write_blocks(px: &mut RgbImage, blocks: &[Block]) {
    let (w, h) = (px.width() as f32, px.height() as f32);
    let mut fs = fonts();
    let mut cache = SwashCache::new();
    for b in blocks {
        let p = place_block(&mut fs, b, w, h);
        write_block(px, &mut fs, &mut cache, b, p, w);
    }
}

/// The lines of a widget and the box around them.
struct Placed {
    laid: Vec<Laid>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn place_block(fs: &mut FontSystem, b: &Block, w: f32, h: f32) -> Placed {
    let edge = w * 0.03;
    let k = b.scale as f32 / 100.0;
    let laid: Vec<Laid> = b.lines.iter().map(|l| lay(fs, l, b, w)).collect();
    let (gap, pad_x, pad_y) = (0.005 * w * k, 0.014 * w * k, 0.010 * w * k);
    let bw = laid.iter().map(|l| l.w).fold(0.0, f32::max);
    let bh = laid.iter().map(|l| l.h).sum::<f32>() + gap * laid.len().saturating_sub(1) as f32;
    let (fw, fh) = (bw + 2.0 * pad_x, bh + 2.0 * pad_y);
    // the place is a share of the space that is left, so a widget can touch an edge but never cross it
    let x = edge + (w - 2.0 * edge - fw).max(0.0) * b.x as f32 / 1000.0;
    let y = edge + (h - 2.0 * edge - fh).max(0.0) * b.y as f32 / 1000.0;
    Placed { laid, x, y, w: fw, h: fh }
}

/// `w` is the width of the display, which every size follows.
fn write_block(px: &mut impl Paper, fs: &mut FontSystem, cache: &mut SwashCache, b: &Block, p: Placed, w: f32) {
    let k = b.scale as f32 / 100.0;
    let (gap, pad_x, pad_y) = (0.005 * w * k, 0.014 * w * k, 0.010 * w * k);
    let seen = 1.0 - b.fade.min(80) as f32 / 100.0;
    if b.panel > 0 {
        panel(px, p.x, p.y, p.w, p.h, 0.012 * w, b.panel as f32 / 100.0 * seen);
    }
    let bw = p.w - 2.0 * pad_x;
    let mut ly = p.y + pad_y;
    for l in p.laid {
        let lx = p.x + pad_x + match b.align { Side::Left => 0.0, Side::Center => (bw - l.w) / 2.0, Side::Right => bw - l.w };
        draw(px, fs, cache, &l, lx, ly, seen, (b.panel < 40).then_some((w * 0.0008).round().max(1.0) as i32));
        ly += l.h + gap;
    }
}

fn lay(fs: &mut FontSystem, l: &Line, b: &Block, w: f32) -> Laid {
    let size = w * l.size as f32 / 1000.0 * b.scale as f32 / 100.0;
    let line = size * l.leading as f32 / 100.0;
    let (fam, wt) = match l.face {
        Face::Display | Face::Text | Face::Strong if b.font == Font::Serif => ("Playfair Display", 400),
        Face::Display | Face::Text | Face::Strong if b.font == Font::Garamond => ("EB Garamond", 400),
        Face::Display | Face::Strong if b.font == Font::Figtree => ("Figtree", 600),
        Face::Text if b.font == Font::Figtree => ("Figtree", 400),
        Face::Display if b.font == Font::Sans => ("Inter", 600),
        Face::Quran | Face::Arabic if b.arabic == Arabic::Scheherazade => ("Scheherazade New", 400),
        Face::Quran => ("Amiri Quran", 400),
        Face::Arabic => ("Noto Sans Arabic", 400),
        Face::Bangla if b.bangla == Bangla::Hind => ("Hind Siliguri", 400),
        Face::Bangla if b.bangla == Bangla::Noto => ("Noto Serif Bengali", 400),
        Face::Display => ("Playfair Display", 400),
        Face::Bangla => ("Tiro Bangla", 400),
        Face::Text => ("Inter", 400),
        Face::Strong => ("Inter", 600),
    };
    let arabic = matches!(l.face, Face::Quran | Face::Arabic);
    let mut buf = Buffer::new(fs, Metrics::new(size, line));
    buf.set_wrap(fs, Wrap::Word);
    let at = Attrs::new().family(Family::Name(fam)).weight(Weight(wt));
    let mut measure = |buf: &mut Buffer, max: f32, al: Option<Align>| {
        buf.set_size(fs, Some(max), None);
        buf.set_text(fs, &l.text, &at, Shaping::Advanced);
        for x in buf.lines.iter_mut() {
            x.set_align(al);
        }
        buf.shape_until_scroll(fs, false);
        let n = buf.layout_runs().count();
        (buf.layout_runs().map(|r| r.line_w).fold(0.0, f32::max), n)
    };
    let max = w * if arabic { 0.63 } else { 0.44 };
    let (mut lw, n) = measure(&mut buf, max, None);
    if n > 1 {
        // even out the lines: the narrowest width that still needs the same number of them
        let (mut lo, mut hi) = (lw / n as f32, lw + 1.0);
        for _ in 0..7 {
            let mid = (lo + hi) / 2.0;
            if measure(&mut buf, mid, None).1 <= n { hi = mid } else { lo = mid }
        }
        let al = match b.align { Side::Left => Align::Left, Side::Center => Align::Center, Side::Right => Align::Right };
        measure(&mut buf, hi.ceil(), Some(al));
        lw = hi.ceil();
    } else {
        let al = if arabic { Align::Right } else { Align::Left };
        measure(&mut buf, lw.ceil() + 1.0, Some(al));
        lw = lw.ceil() + 1.0;
    }
    Laid { buf, h: line * n as f32, w: lw, quiet: l.quiet }
}

fn draw(px: &mut impl Paper, fs: &mut FontSystem, cache: &mut SwashCache, l: &Laid, x: f32, y: f32, seen: f32, shadow: Option<i32>) {
    let (w, h) = (px.size().0 as i32, px.size().1 as i32);
    let mut pass = |dy: i32, col: [u8; 3], strength: f32| {
        l.buf.draw(fs, cache, Color::rgb(col[0], col[1], col[2]), |gx, gy, gw, gh, c| {
            let a = c.a() as f32 / 255.0 * strength * seen;
            if a <= 0.0 {
                return;
            }
            for yy in gy..gy + gh as i32 {
                for xx in gx..gx + gw as i32 {
                    let (tx, ty) = (xx + x as i32, yy + y as i32 + dy);
                    if tx >= 0 && ty >= 0 && tx < w && ty < h {
                        px.blend(tx as u32, ty as u32, col, a);
                    }
                }
            }
        });
    };
    if let Some(down) = shadow {
        pass(down, [0, 0, 0], 0.4);
    }
    pass(0, if l.quiet { QUIET } else { LIGHT }, 1.0);
}

fn panel(px: &mut impl Paper, x: f32, y: f32, w: f32, h: f32, r: f32, solid: f32) {
    let (x1, y1) = (x + w, y + h);
    for yy in y.max(0.0) as u32..(y1.ceil() as u32).min(px.size().1) {
        for xx in x.max(0.0) as u32..(x1.ceil() as u32).min(px.size().0) {
            let (fx, fy) = (xx as f32 + 0.5, yy as f32 + 0.5);
            let dx = (x + r - fx).max(fx - (x1 - r)).max(0.0);
            let dy = (y + r - fy).max(fy - (y1 - r)).max(0.0);
            let a = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
            if a > 0.0 {
                px.blend(xx, yy, [6, 18, 15], a * solid);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_widget_alone_looks_as_it_does_on_the_wallpaper() {
        let b = Block { x: 500, y: 300, align: Side::Center, panel: 60, fade: 0, scale: 140, font: Font::Classic, arabic: Arabic::Amiri, bangla: Bangla::Tiro, lines: crate::plan::dhikr(&Default::default(), &["ar".into(), "en".into(), "me".into(), "bn".into(), "mb".into()]), counts: true };
        let ground = RgbImage::from_pixel(1920, 1080, image::Rgb([90, 120, 140]));
        let (mut whole, mut parts) = (ground.clone(), ground);
        write_blocks(&mut whole, std::slice::from_ref(&b));
        let s = sheet(&b, 1920, 1080);
        for (i, p) in s.px.chunks(4).enumerate() {
            let (x, y) = (s.x as u32 + i as u32 % s.w, s.y as u32 + i as u32 / s.w);
            let q = parts.get_pixel_mut(x, y);
            for c in 0..3 {
                q[c] = (p[2 - c] as u32 + q[c] as u32 * (255 - p[3] as u32) / 255).min(255) as u8;
            }
        }
        if let Some(d) = std::env::var_os("RIWAQ_SHOTS") {
            whole.save(Path::new(&d).join("whole.png")).unwrap();
            parts.save(Path::new(&d).join("parts.png")).unwrap();
        }
        let far = whole.pixels().zip(parts.pixels()).filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 8)).count();
        assert!(far == 0, "{far} pixels differ");
        assert!(s.px.chunks(4).all(|p| p[3] > 0), "a click would fall through");
    }
}
