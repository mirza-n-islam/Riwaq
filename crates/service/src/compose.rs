//! Fits a picture to a display and writes the chosen widgets on it.
//! Everything here is created for one picture and dropped again, so nothing stays in memory.
use anyhow::{Context, Result};
use cosmic_text::{fontdb, Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap};
use fast_image_resize::{images::Image as Fir, PixelType, ResizeAlg, ResizeOptions, Resizer};
use image::{codecs::jpeg::JpegEncoder, ImageReader, RgbImage};
use riwaq_core::state::{Fit, Place};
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
    pub place: Place,
    pub panel: bool,
    /// Hundredths.
    pub scale: u32,
    pub lines: Vec<Line>,
}

const LIGHT: [u8; 3] = [248, 243, 233];
const QUIET: [u8; 3] = [227, 220, 203];

pub fn compose(src: &Path, out: &Path, w: u32, h: u32, fit: Fit, blocks: &[Block]) -> Result<()> {
    let img = ImageReader::open(src)
        .with_context(|| format!("{} is missing", src.display()))?
        .with_guessed_format()?
        .decode()
        .with_context(|| format!("{} is not a picture Riwaq can read", src.display()))?
        .into_rgb8();
    let mut px = place(img, w, h, fit)?;
    if !blocks.is_empty() {
        for v in px.iter_mut() {
            *v = (*v as u16 * 158 / 255) as u8; // the same 38% veil the design uses
        }
        write_blocks(&mut px, blocks);
    }
    fs::create_dir_all(out.parent().context("no folder")?)?;
    let mut f = BufWriter::new(fs::File::create(out)?);
    JpegEncoder::new_with_quality(&mut f, 93).encode_image(&px)?;
    std::io::Write::flush(&mut f)?;
    Ok(())
}

fn place(img: RgbImage, w: u32, h: u32, fit: Fit) -> Result<RgbImage> {
    let (iw, ih) = img.dimensions();
    if (iw, ih) == (w, h) {
        return Ok(img);
    }
    let (kw, kh) = (w as f64 / iw as f64, h as f64 / ih as f64);
    let k = match fit {
        Fit::Fill => kw.max(kh),
        Fit::Fit => kw.min(kh),
        Fit::Center => 1.0,
    };
    // the part of the picture that shows, and where it lands on the screen
    let (vw, vh) = ((w as f64 / k).min(iw as f64), (h as f64 / k).min(ih as f64));
    let (tw, th) = (((vw * k).round() as u32).clamp(1, w), ((vh * k).round() as u32).clamp(1, h));
    let s = Fir::from_vec_u8(iw, ih, img.into_raw(), PixelType::U8x3)?;
    let mut d = Fir::new(tw, th, PixelType::U8x3);
    let o = ResizeOptions::new()
        .resize_alg(ResizeAlg::Convolution(fast_image_resize::FilterType::Lanczos3))
        .crop((iw as f64 - vw) / 2.0, (ih as f64 - vh) / 2.0, vw, vh);
    Resizer::new().resize(&s, &mut d, &o)?;
    drop(s);
    let d = RgbImage::from_raw(tw, th, d.into_vec()).context("resize")?;
    if (tw, th) == (w, h) {
        return Ok(d);
    }
    let mut back = RgbImage::from_pixel(w, h, image::Rgb([8, 20, 17]));
    image::imageops::replace(&mut back, &d, ((w - tw) / 2) as i64, ((h - th) / 2) as i64);
    Ok(back)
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
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

struct Laid {
    buf: Buffer,
    h: f32,
    w: f32,
    quiet: bool,
}

fn write_blocks(px: &mut RgbImage, blocks: &[Block]) {
    let (w, h) = (px.width() as f32, px.height() as f32);
    let mut fs = fonts();
    let mut cache = SwashCache::new();
    let edge = w * 0.03;
    for place in ALL {
        // widgets that share a corner are stacked
        let mut here: Vec<(&Block, Vec<Laid>, f32, f32)> = vec![];
        for b in blocks.iter().filter(|b| b.place == place) {
            let laid: Vec<Laid> = b.lines.iter().map(|l| lay(&mut fs, l, b, w)).collect();
            let gap = 0.005 * w * b.scale as f32 / 100.0;
            let bw = laid.iter().map(|l| l.w).fold(0.0, f32::max);
            let bh = laid.iter().map(|l| l.h).sum::<f32>() + gap * (laid.len().saturating_sub(1)) as f32;
            here.push((b, laid, bw, bh));
        }
        if here.is_empty() {
            continue;
        }
        let pad = |b: &Block| (0.014 * w * b.scale as f32 / 100.0, 0.010 * w * b.scale as f32 / 100.0);
        let gap = 0.012 * w;
        let total: f32 = here.iter().map(|x| x.3 + 2.0 * pad(x.0).1).sum::<f32>() + gap * (here.len() - 1) as f32;
        let (col, row) = cell(place);
        let mut y = match row {
            0 => edge,
            1 => (h - total) / 2.0,
            _ => h - edge - total,
        };
        for (b, laid, bw, bh) in here {
            let (px_, py) = pad(b);
            let x = match col {
                0 => edge,
                1 => (w - bw) / 2.0 - px_,
                _ => w - edge - bw - 2.0 * px_,
            };
            if b.panel {
                panel(px, x, y, bw + 2.0 * px_, bh + 2.0 * py, 0.012 * w);
            }
            let mut ly = y + py;
            for l in laid {
                let lx = x + px_ + match col { 0 => 0.0, 1 => (bw - l.w) / 2.0, _ => bw - l.w };
                draw(px, &mut fs, &mut cache, &l, lx, ly, !b.panel);
                ly += l.h + 0.005 * w * b.scale as f32 / 100.0;
            }
            y += bh + 2.0 * py + gap;
        }
    }
}

const ALL: [Place; 9] = [Place::Tl, Place::Tc, Place::Tr, Place::Ml, Place::Mc, Place::Mr, Place::Bl, Place::Bc, Place::Br];
fn cell(p: Place) -> (u8, u8) {
    let i = ALL.iter().position(|x| *x == p).unwrap_or(4) as u8;
    (i % 3, i / 3)
}

fn lay(fs: &mut FontSystem, l: &Line, b: &Block, w: f32) -> Laid {
    let size = w * l.size as f32 / 1000.0 * b.scale as f32 / 100.0;
    let line = size * l.leading as f32 / 100.0;
    let (fam, wt) = match l.face {
        Face::Quran => ("Amiri Quran", 400),
        Face::Arabic => ("Noto Sans Arabic", 400),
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
        let al = match cell(b.place).0 { 0 => Align::Left, 1 => Align::Center, _ => Align::Right };
        measure(&mut buf, hi.ceil(), Some(al));
        lw = hi.ceil();
    } else {
        let al = if arabic { Align::Right } else { Align::Left };
        measure(&mut buf, lw.ceil() + 1.0, Some(al));
        lw = lw.ceil() + 1.0;
    }
    Laid { buf, h: line * n as f32, w: lw, quiet: l.quiet }
}

fn draw(px: &mut RgbImage, fs: &mut FontSystem, cache: &mut SwashCache, l: &Laid, x: f32, y: f32, shadow: bool) {
    let (w, h) = (px.width() as i32, px.height() as i32);
    let mut pass = |dy: i32, col: [u8; 3], strength: f32| {
        l.buf.draw(fs, cache, Color::rgb(col[0], col[1], col[2]), |gx, gy, gw, gh, c| {
            let a = c.a() as f32 / 255.0 * strength;
            if a <= 0.0 {
                return;
            }
            for yy in gy..gy + gh as i32 {
                for xx in gx..gx + gw as i32 {
                    let (tx, ty) = (xx + x as i32, yy + y as i32 + dy);
                    if tx >= 0 && ty >= 0 && tx < w && ty < h {
                        blend(px, tx as u32, ty as u32, col, a);
                    }
                }
            }
        });
    };
    if shadow {
        pass((w as f32 * 0.0008).round().max(1.0) as i32, [0, 0, 0], 0.4);
    }
    pass(0, if l.quiet { QUIET } else { LIGHT }, 1.0);
}

fn blend(px: &mut RgbImage, x: u32, y: u32, c: [u8; 3], a: f32) {
    let p = px.get_pixel_mut(x, y);
    for i in 0..3 {
        p[i] = (p[i] as f32 * (1.0 - a) + c[i] as f32 * a + 0.5) as u8;
    }
}

fn panel(px: &mut RgbImage, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let (x1, y1) = (x + w, y + h);
    for yy in y.max(0.0) as u32..(y1.ceil() as u32).min(px.height()) {
        for xx in x.max(0.0) as u32..(x1.ceil() as u32).min(px.width()) {
            let (fx, fy) = (xx as f32 + 0.5, yy as f32 + 0.5);
            let dx = (x + r - fx).max(fx - (x1 - r)).max(0.0);
            let dy = (y + r - fy).max(fy - (y1 - r)).max(0.0);
            let a = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
            if a > 0.0 {
                blend(px, xx, yy, [6, 18, 15], a * 0.74);
            }
        }
    }
}
