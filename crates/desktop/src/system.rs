//! The few things each system does in its own way: title bar, icon, lock screen, opening a page.
use anyhow::{ensure, Result};
use std::process::Command;
use tauri::{window::Color, Theme, WebviewWindow};

pub fn hex(s: &str) -> Option<[u8; 3]> {
    let n = s.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok())?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// The title bar takes the color of the theme, so the window looks like one piece.
pub fn dress(w: &WebviewWindow, bar: [u8; 3], text: [u8; 3], dark: bool) -> Result<()> {
    w.set_theme(Some(if dark { Theme::Dark } else { Theme::Light }))?;
    w.set_background_color(Some(Color(bar[0], bar[1], bar[2], 255)))?;
    #[cfg(windows)]
    {
        use windows::Win32::{
            Foundation::HWND,
            Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR},
        };
        let h = HWND(w.hwnd()?.0);
        for (what, c) in [(DWMWA_CAPTION_COLOR, bar), (DWMWA_BORDER_COLOR, bar), (DWMWA_TEXT_COLOR, text)] {
            let v = u32::from_le_bytes([c[0], c[1], c[2], 0]);
            // Windows 10 does not know these colors and keeps its dark or light bar
            let _ = unsafe { DwmSetWindowAttribute(h, what, (&v as *const u32).cast(), 4) };
        }
    }
    #[cfg(not(windows))]
    let _ = text;
    Ok(())
}

/// Shows another icon while the window is open. No pixels brings back the original.
pub fn icon(w: &WebviewWindow, rgba: Vec<u8>) -> Result<()> {
    const SIDE: u32 = 128;
    ensure!(rgba.is_empty() || rgba.len() == (SIDE * SIDE * 4) as usize, "The icon has the wrong size.");
    #[cfg(target_os = "macos")]
    {
        use objc2::{AllocAnyThread, MainThreadMarker};
        use objc2_app_kit::{NSApplication, NSImage};
        use objc2_foundation::NSData;
        let mut png = vec![];
        if !rgba.is_empty() {
            use image::ImageEncoder;
            image::codecs::png::PngEncoder::new(&mut png).write_image(&rgba, SIDE, SIDE, image::ExtendedColorType::Rgba8)?;
        }
        w.run_on_main_thread(move || {
            let Some(m) = MainThreadMarker::new() else { return };
            let im = if png.is_empty() { None } else { NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&png)) };
            unsafe { NSApplication::sharedApplication(m).setApplicationIconImage(im.as_deref()) };
        })?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        use tauri::{image::Image, Manager};
        let im = if rgba.is_empty() { w.app_handle().default_window_icon().cloned() } else { Some(Image::new_owned(rgba, SIDE, SIDE)) };
        if let Some(im) = im {
            w.set_icon(im)?;
        }
    }
    Ok(())
}

#[cfg(windows)]
pub fn lock_screen(p: &std::path::Path) -> Result<()> {
    use windows::{core::HSTRING, Storage::StorageFile, System::UserProfile::LockScreen};
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(p.as_os_str()))?.join()?;
    LockScreen::SetImageFileAsync(&file)?.join()?;
    Ok(())
}
#[cfg(not(windows))]
pub fn lock_screen(_: &std::path::Path) -> Result<()> {
    anyhow::bail!("This system does not let apps change the lock screen.")
}

const HOME: &str = "https://github.com/mirza-n-islam/riwaq";

/// Only Riwaq's own pages, whatever the interface asks for.
fn allowed(url: &str) -> bool {
    url.strip_prefix(HOME).is_some_and(|r| r.is_empty() || r.starts_with('/')) && url.bytes().all(|b| b.is_ascii_alphanumeric() || b":/.-_?=#%+&".contains(&b))
}

pub fn open(url: &str) -> Result<()> {
    ensure!(allowed(url), "This address is not part of Riwaq.");
    let mut c = if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" })
    };
    let mut child = c.arg(url).spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_riwaq_pages_open() {
        assert!(allowed("https://github.com/mirza-n-islam/riwaq"));
        assert!(allowed("https://github.com/mirza-n-islam/riwaq/tree/main/themes"));
        for bad in ["https://github.com/mirza-n-islam/riwaq.evil.com", "file:///etc/passwd", "https://github.com/mirza-n-islam/riwaq/\" & calc"] {
            assert!(!allowed(bad), "{bad}");
        }
    }
    #[test]
    fn colors_are_read_from_the_theme() {
        assert_eq!(hex("#0B2520"), Some([11, 37, 32]));
        assert_eq!(hex("red"), None);
    }
}
