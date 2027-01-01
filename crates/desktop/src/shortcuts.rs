//! The chosen logo on Riwaq's own Windows shortcuts: desktop, Start menu and a pinned place on the taskbar.
//! Only shortcuts that open this very program are changed, and choosing the original logo gives them their own icon back.

/// An .ico file with the sizes Windows asks for, made from one square picture.
#[cfg(any(windows, test))]
fn ico(rgba: &[u8], side: u32) -> Option<Vec<u8>> {
    use image::{imageops, RgbaImage};
    const SIZES: [u32; 6] = [16, 24, 32, 48, 64, 128];
    let big = RgbaImage::from_raw(side, side, rgba.to_vec())?;
    let mut out = vec![0, 0, 1, 0, SIZES.len() as u8, 0];
    let mut body = vec![];
    for n in SIZES {
        let im = imageops::resize(&big, n, n, imageops::FilterType::Lanczos3);
        let mask = (n.div_ceil(32) * 4 * n) as usize;
        let size = 40 + n * n * 4 + mask as u32;
        let at = 6 + 16 * SIZES.len() as u32 + body.len() as u32;
        out.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        out.extend(size.to_le_bytes());
        out.extend(at.to_le_bytes());
        // the old bitmap form: twice the height because a mask follows, and the bottom row first
        for v in [40, n, n * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            body.extend(v.to_le_bytes());
        }
        for y in (0..n).rev() {
            for x in 0..n {
                let [r, g, b, a] = im.get_pixel(x, y).0;
                body.extend([b, g, r, a]);
            }
        }
        body.resize(body.len() + mask, 0);
    }
    out.extend(body);
    Some(out)
}

#[cfg(windows)]
pub use on_windows::follow;

#[cfg(windows)]
mod on_windows {
    use super::ico;
    use anyhow::{Context, Result};
    use riwaq_core::paths;
    use std::{
        fs,
        hash::{DefaultHasher, Hash, Hasher},
        path::{Path, PathBuf},
    };
    use windows::{
        core::{Interface, GUID, HSTRING},
        Win32::{
            System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READWRITE},
            UI::Shell::{
                FOLDERID_Desktop, FOLDERID_Programs, FOLDERID_RoamingAppData, IShellLinkW, SHChangeNotify, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT,
                SHCNE_UPDATEITEM, SHCNF_PATHW,
            },
        },
    };

    /// No pixels means the original logo. Works beside the window, because a slow disk must not hold it up.
    pub fn follow(rgba: Vec<u8>, side: u32) {
        std::thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() {
                let _ = all(&rgba, side);
                CoUninitialize();
            }
        });
    }

    fn all(rgba: &[u8], side: u32) -> Result<()> {
        let exe = std::env::current_exe()?;
        let home = paths::home();
        // Windows remembers a picture by its path, so another logo needs another name
        let icon = if rgba.is_empty() {
            None
        } else {
            let mut h = DefaultHasher::new();
            rgba.hash(&mut h);
            let p = home.join(format!("logo-{:016x}.ico", h.finish()));
            if !p.exists() {
                fs::create_dir_all(&home)?;
                fs::write(&p, ico(rgba, side).context("The icon has the wrong size.")?)?;
            }
            Some(p)
        };
        for link in links() {
            let _ = change(&link, &exe, icon.as_deref(), &home);
        }
        for f in fs::read_dir(&home)?.flatten().map(|f| f.path()) {
            if ours(&f, &home) && Some(&f) != icon.as_ref() {
                let _ = fs::remove_file(f);
            }
        }
        Ok(())
    }

    fn ours(p: &Path, home: &Path) -> bool {
        p.parent() == Some(home) && p.extension().is_some_and(|e| e == "ico") && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("logo-"))
    }

    fn folder(id: &GUID) -> Option<PathBuf> {
        unsafe {
            let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s.map(PathBuf::from)
        }
    }

    fn links() -> Vec<PathBuf> {
        let programs = folder(&FOLDERID_Programs);
        [
            folder(&FOLDERID_Desktop),
            programs.as_ref().map(|p| p.join("Riwaq")),
            programs,
            folder(&FOLDERID_RoamingAppData).map(|p| p.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar")),
        ]
        .into_iter()
        .flatten()
        .filter_map(|d| fs::read_dir(d).ok())
        .flat_map(|d| d.flatten().map(|f| f.path()))
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) && p.file_stem().is_some_and(|n| n.to_string_lossy().starts_with("Riwaq")))
        .collect()
    }

    fn text(b: &[u16]) -> String {
        String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())])
    }

    /// Says whether the shortcut was changed.
    fn change(link: &Path, exe: &Path, icon: Option<&Path>, home: &Path) -> Result<bool> {
        unsafe {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let f: IPersistFile = l.cast()?;
            let name = HSTRING::from(link.as_os_str());
            f.Load(&name, STGM_READWRITE)?;
            let (mut to, mut now, mut n) = ([0u16; 1024], [0u16; 1024], 0);
            l.GetPath(&mut to, std::ptr::null_mut(), 0)?;
            if !text(&to).eq_ignore_ascii_case(&exe.to_string_lossy()) {
                return Ok(false);
            }
            l.GetIconLocation(&mut now, &mut n)?;
            let now = PathBuf::from(text(&now));
            // an icon the person gave the shortcut by hand is only replaced when they choose a logo in Riwaq
            let want = match icon {
                Some(p) => p,
                None if ours(&now, home) => exe,
                None => return Ok(false),
            };
            if now == want {
                return Ok(false);
            }
            l.SetIconLocation(&HSTRING::from(want.as_os_str()), 0)?;
            f.Save(&name, true)?;
            SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(name.as_ptr().cast()), None);
            Ok(true)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, LoadImageW, HICON, IMAGE_ICON, LR_LOADFROMFILE};

        fn make(at: &Path, to: &Path) {
            unsafe {
                let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
                l.SetPath(&HSTRING::from(to.as_os_str())).unwrap();
                l.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(at.as_os_str()), true).unwrap();
            }
        }
        fn icon_of(at: &Path) -> PathBuf {
            unsafe {
                let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
                l.cast::<IPersistFile>().unwrap().Load(&HSTRING::from(at.as_os_str()), STGM_READWRITE).unwrap();
                let (mut b, mut n) = ([0u16; 1024], 0);
                l.GetIconLocation(&mut b, &mut n).unwrap();
                PathBuf::from(text(&b))
            }
        }

        #[test]
        fn a_shortcut_takes_the_logo_and_gives_it_back() {
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() };
            let d = std::env::temp_dir().join(format!("riwaq-links-{}", std::process::id()));
            fs::create_dir_all(&d).unwrap();
            let exe = std::env::current_exe().unwrap();
            let other = PathBuf::from(std::env::var("WINDIR").unwrap()).join("notepad.exe");
            let (mine, theirs, logo) = (d.join("Riwaq.lnk"), d.join("Riwaq notes.lnk"), d.join("logo-1.ico"));
            make(&mine, &exe);
            make(&theirs, &other);
            fs::write(&logo, ico(&[200; 128 * 128 * 4], 128).unwrap()).unwrap();
            for side in [16, 48, 128] {
                let h = unsafe { LoadImageW(None, &HSTRING::from(logo.as_os_str()), IMAGE_ICON, side, side, LR_LOADFROMFILE) }.unwrap();
                let _ = unsafe { DestroyIcon(HICON(h.0)) };
            }
            assert!(!change(&mine, &exe, None, &d).unwrap(), "a shortcut with its own icon stays as it is");
            assert!(change(&mine, &exe, Some(&logo), &d).unwrap());
            assert_eq!(icon_of(&mine), logo);
            assert!(!change(&mine, &exe, Some(&logo), &d).unwrap(), "nothing to do the second time");
            assert!(!change(&theirs, &exe, Some(&logo), &d).unwrap(), "another program's shortcut is never touched");
            assert!(change(&mine, &exe, None, &d).unwrap());
            assert_eq!(icon_of(&mine), exe);
            fs::remove_dir_all(&d).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_icon_file_is_well_formed() {
        let b = super::ico(&[255; 128 * 128 * 4], 128).unwrap();
        let n = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!(&b[..6], [0, 0, 1, 0, 6, 0]);
        let mut end = 6 + 16 * 6;
        for i in 0..6 {
            let e = 6 + 16 * i;
            assert_eq!(n(e + 12), end, "the pictures follow each other");
            assert_eq!(n(end + 4), b[e] as usize, "the size in the list is the size of the picture");
            end += n(e + 8);
        }
        assert_eq!(end, b.len());
        assert!(super::ico(&[0; 8], 128).is_none());
    }
}
