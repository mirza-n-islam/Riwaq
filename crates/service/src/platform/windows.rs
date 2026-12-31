use super::Screen;
use anyhow::{bail, Result};
use riwaq_core::Display;
use std::path::Path;
use windows::{
    core::{HSTRING, PCWSTR},
    Win32::{
        System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED},
        UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2},
        UI::Shell::{DesktopWallpaper, IDesktopWallpaper, DWPOS_FILL},
    },
};

fn desktop() -> Result<IDesktopWallpaper> {
    unsafe {
        // real pixels, also on displays that are scaled up. Set or initialised already is fine.
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        Ok(CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?)
    }
}

pub fn screens() -> Result<Vec<Screen>> {
    let d = desktop()?;
    let mut found = vec![];
    unsafe {
        for i in 0..d.GetMonitorDevicePathCount()? {
            let raw = d.GetMonitorDevicePathAt(i)?;
            let id = raw.to_string();
            CoTaskMemFree(Some(raw.0 as *const _));
            let id = id?;
            // displays that were unplugged stay in this list but have no rectangle
            if let Ok(r) = d.GetMonitorRECT(&HSTRING::from(&id)) {
                let (w, h) = ((r.right - r.left) as u32, (r.bottom - r.top) as u32);
                if w > 0 && h > 0 {
                    // the main display always starts at 0, 0
                    found.push(((r.left != 0 || r.top != 0, r.left, r.top), id, w, h));
                }
            }
        }
    }
    if found.is_empty() {
        bail!("no display found");
    }
    found.sort();
    Ok(found
        .into_iter()
        .enumerate()
        .map(|(i, ((_, x, y), id, width, height))| Screen {
            rect: [x as f64, y as f64, width as f64, height as f64],
            display: Display { key: (i + 1).to_string(), name: format!("Display {}", i + 1), width, height, x: 0 },
            id,
        })
        .collect())
}

pub fn set(p: &[(&Screen, &Path)]) -> Result<()> {
    let d = desktop()?;
    unsafe {
        let _ = d.SetPosition(DWPOS_FILL);
        for (s, f) in p {
            let (id, file) = (HSTRING::from(&s.id), HSTRING::from(f.as_os_str()));
            d.SetWallpaper(PCWSTR(id.as_ptr()), PCWSTR(file.as_ptr()))?;
        }
    }
    Ok(())
}
