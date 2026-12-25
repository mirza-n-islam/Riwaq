//! The dhikr counter on the desktop: a small window without a frame that lies on the wallpaper, below every other window.
//! It sleeps in its message loop, so it costs nothing between two clicks.
use super::Live;
use crate::{compose, plan};
use riwaq_core::{dhikr::Count, State};
use std::{
    cell::RefCell,
    ffi::c_void,
    sync::{mpsc, Mutex, OnceLock},
};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM},
        Graphics::Gdi::{
            CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, DIB_RGB_COLORS,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2},
            WindowsAndMessaging::*,
        },
    },
};

const NEW_LIST: u32 = WM_APP + 1;
static NEXT: Mutex<Vec<Live>> = Mutex::new(vec![]);
/// The hidden window that takes messages, or 0 if it could not be made.
static HOST: OnceLock<isize> = OnceLock::new();

thread_local! {
    static SHOWN: RefCell<Vec<(HWND, Live)>> = const { RefCell::new(vec![]) };
    static EXPLORER: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
}

pub fn show(list: Vec<Live>) {
    if list.is_empty() && HOST.get().is_none() {
        return;
    }
    *NEXT.lock().unwrap_or_else(|e| e.into_inner()) = list;
    let host = *HOST.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || run(tx));
        rx.recv().unwrap_or(0)
    });
    if host != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(host as *mut c_void)), NEW_LIST, WPARAM(0), LPARAM(0));
        }
    }
}

fn run(ready: mpsc::Sender<isize>) {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let me: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class = |name: PCWSTR, f: WNDPROC| {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: f, hInstance: me, lpszClassName: name, hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(), ..Default::default() })
        };
        class(w!("RiwaqHost"), Some(host));
        class(w!("RiwaqCounter"), Some(counter));
        let made = CreateWindowExW(WS_EX_TOOLWINDOW, w!("RiwaqHost"), w!("Riwaq"), WS_POPUP, 0, 0, 0, 0, None, None, Some(me), None);
        let _ = ready.send(made.map(|h| h.0 as isize).unwrap_or(0));
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            DispatchMessageW(&m);
        }
    }
}

extern "system" fn host(h: HWND, msg: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    if msg == NEW_LIST {
        let next = NEXT.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let same = SHOWN.with_borrow(|s| s.len() == next.len() && s.iter().zip(&next).all(|(x, y)| x.1 == *y));
        if !same {
            build(next);
        }
    } else if msg == EXPLORER.with(|e| *e) {
        // the desktop was started again and took the counter with it
        build(SHOWN.with_borrow(|s| s.iter().map(|x| x.1.clone()).collect()));
    } else {
        return unsafe { DefWindowProcW(h, msg, a, b) };
    }
    LRESULT(0)
}

extern "system" fn counter(h: HWND, msg: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => count(),
        // a click never takes the keyboard away from the program in use
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return unsafe { DefWindowProcW(h, msg, a, b) },
    }
    LRESULT(0)
}

fn count() {
    let s = State::load().unwrap_or_default();
    let c = Count::load().unwrap_or_default().next(&s.dhikr_turns);
    if c.save().is_err() {
        return;
    }
    SHOWN.with_borrow_mut(|shown| {
        for (h, l) in shown {
            l.block.lines = plan::dhikr(&c, &s.dhikr_words);
            paint(*h, l);
        }
    });
}

fn build(list: Vec<Live>) {
    let old = SHOWN.take();
    let made = list.into_iter().filter_map(|l| {
        let h = unsafe {
            // owned by the desktop, so it stays when Windows shows the desktop
            let desktop = FindWindowW(w!("Progman"), None).ok();
            let me: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let look = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            CreateWindowExW(look, w!("RiwaqCounter"), w!("Dhikr counter"), WS_POPUP, 0, 0, 1, 1, desktop, None, Some(me), None).ok()?
        };
        paint(h, &l);
        unsafe {
            let _ = SetWindowPos(h, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
        Some((h, l))
    });
    let made = made.collect();
    SHOWN.set(made);
    for (h, _) in old {
        unsafe {
            let _ = DestroyWindow(h);
        }
    }
}

/// Gives the window its picture, size and place in one step, so nothing flickers.
fn paint(h: HWND, l: &Live) {
    let s = compose::sheet(&l.block, l.rect[2] as u32, l.rect[3] as u32);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: s.w as i32,
            biHeight: -(s.h as i32), // from the top down
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        let dc = CreateCompatibleDC(None);
        let mut bits: *mut c_void = std::ptr::null_mut();
        if let Ok(b) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
            std::ptr::copy_nonoverlapping(s.px.as_ptr(), bits as *mut u8, s.px.len());
            let before = SelectObject(dc, b.into());
            let at = POINT { x: l.rect[0] as i32 + s.x, y: l.rect[1] as i32 + s.y };
            let size = SIZE { cx: s.w as i32, cy: s.h as i32 };
            let mix = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let _ = UpdateLayeredWindow(h, None, Some(&at), Some(&size), Some(dc), Some(&POINT::default()), COLORREF(0), Some(&mix), ULW_ALPHA);
            SelectObject(dc, before);
            let _ = DeleteObject(b.into());
        }
        let _ = DeleteDC(dc);
    }
}
