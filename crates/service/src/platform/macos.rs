use super::Screen;
use anyhow::{bail, Context, Result};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSScreen, NSWorkspace};
use objc2_foundation::{NSDictionary, NSString, NSURL};
use riwaq_core::Display;
use std::path::Path;

/// AppKit answers on the main thread only, which is where the service loop runs.
fn main_thread() -> Result<MainThreadMarker> {
    MainThreadMarker::new().context("this must run on the main thread")
}

pub fn screens() -> Result<Vec<Screen>> {
    let list = NSScreen::screens(main_thread()?);
    let v: Vec<Screen> = list
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (f, k) = (s.frame(), s.backingScaleFactor());
            let name = s.localizedName().to_string();
            Screen {
                display: Display {
                    key: (i + 1).to_string(),
                    name: name.clone(),
                    width: (f.size.width * k) as u32,
                    height: (f.size.height * k) as u32,
                    x: 0,
                },
                id: format!("{i}:{name}"),
                // macOS counts upwards from the bottom
                rect: [f.origin.x, -(f.origin.y + f.size.height), f.size.width, f.size.height],
            }
        })
        .collect();
    if v.is_empty() {
        bail!("no display found");
    }
    Ok(v)
}

pub fn set(p: &[(&Screen, &Path)]) -> Result<()> {
    let list = NSScreen::screens(main_thread()?);
    let w = NSWorkspace::sharedWorkspace();
    for (s, f) in p {
        let i: usize = s.id.split(':').next().and_then(|x| x.parse().ok()).unwrap_or(0);
        if i >= list.count() {
            continue;
        }
        let url = NSURL::fileURLWithPath(&NSString::from_str(f.to_str().context("the path is not valid text")?));
        let r = unsafe { w.setDesktopImageURL_forScreen_options_error(&url, &list.objectAtIndex(i), &NSDictionary::new()) };
        if let Err(e) = r {
            bail!("{}", e.localizedDescription());
        }
    }
    Ok(())
}
