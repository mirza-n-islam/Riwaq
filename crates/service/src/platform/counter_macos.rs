//! The dhikr counter on the Mac desktop: a small panel without a frame, above the desktop icons and below every program.
//! A panel only hears a click while the main thread waits for events, so the service rests in `rest` below.
use super::Live;
use crate::{compose, hand, plan};
use objc2::{
    define_class, msg_send,
    rc::{autoreleasepool, Retained},
    runtime::{NSObject, NSObjectProtocol, ProtocolObject},
    sel, AnyThread, MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSBitmapImageRep, NSColor, NSDeviceRGBColorSpace, NSEvent, NSEventMask, NSEventModifierFlags, NSEventType, NSImage,
    NSImageView, NSMenu, NSMenuDelegate, NSMenuItem, NSPanel, NSSquareStatusItemLength, NSStatusBar, NSStatusItem, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_graphics::{CGWindowLevelForKey, CGWindowLevelKey};
use objc2_foundation::{ns_string, NSData, NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString};
use riwaq_core::{dhikr::Count, State};
use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, TryRecvError},
    },
    time::{Duration, Instant},
};

/// Set once the first counter or the menu bar icon is shown. Until then the service never becomes an application, which saves memory.
static AWAKE: AtomicBool = AtomicBool::new(false);

thread_local! {
    static ICON: RefCell<Option<(Retained<NSStatusItem>, Retained<Menu>)>> = const { RefCell::new(None) };
    static SHOWN: RefCell<Vec<(Retained<NSPanel>, Live)>> = const { RefCell::new(vec![]) };
}

pub fn show(list: Vec<Live>) {
    let Some(main) = MainThreadMarker::new() else { return };
    if SHOWN.with_borrow(|s| s.len() == list.len() && s.iter().zip(&list).all(|(x, y)| x.1 == *y)) {
        return;
    }
    awake(main);
    autoreleasepool(|_| {
        let made = list.into_iter().map(|l| (panel(&l, main), l)).collect();
        for (p, _) in SHOWN.replace(made) {
            p.orderOut(None);
        }
    });
}

fn awake(main: MainThreadMarker) {
    if !AWAKE.load(Ordering::Relaxed) {
        let app = NSApplication::sharedApplication(main);
        // no icon in the Dock and no menus of its own
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        app.finishLaunching();
        AWAKE.store(true, Ordering::Relaxed);
    }
}

define_class!(
    /// Fills the menu each time it opens, and hears what is chosen.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct Menu;

    impl Menu {
        #[unsafe(method(pick:))]
        fn pick(&self, item: &NSMenuItem) {
            hand::pick(item.tag() as usize);
        }
    }

    unsafe impl NSObjectProtocol for Menu {}

    unsafe impl NSMenuDelegate for Menu {
        #[unsafe(method(menuNeedsUpdate:))]
        fn fill(&self, menu: &NSMenu) {
            let main = self.mtm();
            menu.removeAllItems();
            for (p, name, tick) in hand::menu() {
                if p == hand::Pick::Open {
                    menu.addItem(&NSMenuItem::separatorItem(main));
                }
                let i = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(main), &NSString::from_str(name), Some(sel!(pick:)), ns_string!("")) };
                unsafe { i.setTarget(Some(self)) };
                i.setTag(p as isize);
                i.setState(tick as isize);
                menu.addItem(&i);
            }
        }
    }
);

pub fn tray(on: bool) {
    let Some(main) = MainThreadMarker::new() else { return };
    if ICON.with_borrow(|i| i.is_some()) == on {
        return;
    }
    if !on {
        if let Some((i, _)) = ICON.take() {
            NSStatusBar::systemStatusBar().removeStatusItem(&i);
        }
        return;
    }
    awake(main);
    autoreleasepool(|_| {
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        if let (Some(b), Some(image)) = (item.button(main), NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(include_bytes!("menubar.png")))) {
            image.setSize(NSSize::new(18.0, 18.0));
            // black on a light menu bar and white on a dark one
            image.setTemplate(true);
            b.setImage(Some(&image));
            b.setToolTip(Some(ns_string!("Riwaq")));
        }
        let ears: Retained<Menu> = unsafe { msg_send![Menu::alloc(main), init] };
        let menu = NSMenu::new(main);
        menu.setDelegate(Some(ProtocolObject::from_ref(&*ears)));
        item.setMenu(Some(&menu));
        ICON.set(Some((item, ears)));
    });
}

fn panel(l: &Live, main: MainThreadMarker) -> Retained<NSPanel> {
    let look = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let p = NSPanel::initWithContentRect_styleMask_backing_defer(NSPanel::alloc(main), NSRect::ZERO, look, NSBackingStoreType::Buffered, false);
    // the Finder's icons fill a window as large as the desktop, which would take every click
    p.setLevel(CGWindowLevelForKey(CGWindowLevelKey::DesktopIconWindowLevelKey) as isize + 1);
    p.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
    p.setOpaque(false);
    p.setBackgroundColor(Some(&NSColor::clearColor()));
    p.setHasShadow(false);
    p.setHidesOnDeactivate(false);
    // said outright, so that the clear parts between the letters take a click too
    p.setIgnoresMouseEvents(false);
    paint(&p, l, main);
    p.orderFrontRegardless();
    p
}

fn paint(p: &NSPanel, l: &Live, main: MainThreadMarker) {
    let s = compose::sheet(&l.block, l.size[0], l.size[1]);
    let (w, h) = (s.w as isize, s.h as isize);
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            w,
            h,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            w * 4,
            32,
        )
    };
    let Some(rep) = rep else { return };
    let to = rep.bitmapData();
    if to.is_null() {
        return;
    }
    let to = unsafe { std::slice::from_raw_parts_mut(to, s.px.len()) };
    for (t, f) in to.chunks_exact_mut(4).zip(s.px.chunks_exact(4)) {
        t.copy_from_slice(&[f[2], f[1], f[0], f[3]]);
    }
    // points on the desktop for each pixel of the display, a half on Retina
    let k = l.rect[2] / l.size[0] as f64;
    let size = NSSize::new(s.w as f64 * k, s.h as f64 * k);
    let image = NSImage::initWithSize(NSImage::alloc(), size);
    image.addRepresentation(&rep);
    // macOS counts upwards from the bottom
    let at = NSPoint::new(l.rect[0] + s.x as f64 * k, -l.rect[1] - (s.y as f64 + s.h as f64) * k);
    p.setContentView(Some(&NSImageView::imageViewWithImage(&image, main)));
    p.setFrame_display(NSRect::new(at, size), true);
}

fn count(main: MainThreadMarker) {
    let s = State::load().unwrap_or_default();
    let c = Count::load().unwrap_or_default().next(&s.dhikr_turns);
    if c.save().is_err() {
        return;
    }
    SHOWN.with_borrow_mut(|shown| {
        for (p, l) in shown {
            l.block.lines = plan::dhikr(&c, &s.dhikr_words);
            paint(p, l, main);
        }
    });
}

/// Waits for word from the file watcher, and answers clicks on the counter meanwhile.
pub fn rest(rx: &Receiver<()>, wait: Option<Duration>) -> Result<(), RecvTimeoutError> {
    let main = MainThreadMarker::new().filter(|_| AWAKE.load(Ordering::Relaxed));
    let Some(main) = main else {
        return match wait {
            Some(d) => rx.recv_timeout(d),
            None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
    };
    let app = NSApplication::sharedApplication(main);
    let end = wait.map(|d| Instant::now() + d);
    loop {
        match rx.try_recv() {
            Ok(()) => return Ok(()),
            Err(TryRecvError::Disconnected) => return Err(RecvTimeoutError::Disconnected),
            Err(TryRecvError::Empty) => {}
        }
        let left = end.map(|e| e.saturating_duration_since(Instant::now()));
        if left.is_some_and(|d| d.is_zero()) {
            return Err(RecvTimeoutError::Timeout);
        }
        autoreleasepool(|_| {
            let until = left.map_or_else(NSDate::distantFuture, |d| NSDate::dateWithTimeIntervalSinceNow(d.as_secs_f64()));
            let Some(e) = app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), unsafe { NSDefaultRunLoopMode }, true) else { return };
            // taken here and not passed on, so a click never brings the service to the front
            if e.r#type() == NSEventType::LeftMouseDown && SHOWN.with_borrow(|s| s.iter().any(|x| x.0.windowNumber() == e.windowNumber())) {
                count(main);
            } else {
                app.sendEvent(&e);
            }
        });
    }
}

/// Ends the wait above from another thread, after something was sent to its channel.
pub fn wake() {
    if !AWAKE.load(Ordering::Relaxed) {
        return;
    }
    autoreleasepool(|_| {
        let e = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::ApplicationDefined,
            NSPoint::ZERO,
            NSEventModifierFlags::empty(),
            0.0,
            0,
            None,
            0,
            0,
            0,
        );
        if let Some(e) = e {
            // Apple allows postEvent from any thread. The application exists already, see AWAKE.
            let app = NSApplication::sharedApplication(unsafe { MainThreadMarker::new_unchecked() });
            app.postEvent_atStart(&e, false);
        }
    });
}
