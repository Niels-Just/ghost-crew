//! Questions about other programs' windows. Only position and size are read, never what is in them.

use super::{get, number, rect, Id};
use objc2::{msg_send, rc::Retained, runtime::AnyObject};
use objc2_app_kit::NSEvent;
use objc2_foundation::{NSArray, NSNumber, NSRect};
use std::{ffi::c_void, mem::transmute, ptr::null};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> *mut AnyObject;
    fn CGWindowListCreateDescriptionFromArray(ids: *mut AnyObject) -> *mut AnyObject;
    fn CFArrayCreate(
        a: *const c_void,
        values: *const *const c_void,
        n: isize,
        cb: *const c_void,
    ) -> *mut AnyObject;
    fn CGWindowLevelForKey(key: i32) -> i32;
}
const ON_SCREEN_ONLY: u32 = 1;
const NO_DESKTOP_ELEMENTS: u32 = 16;
const DESKTOP_ICON_LEVEL: i32 = 18;

/// A terminal window smaller than this is a dialog, or on its way to the Dock.
const SMALLEST: (f64, f64) = (200.0, 100.0);

/// Just above the desktop icons, and so behind every app.
pub fn desktop_level() -> isize {
    unsafe { CGWindowLevelForKey(DESKTOP_ICON_LEVEL) as isize + 1 }
}

pub fn mouse_held() -> bool {
    NSEvent::pressedMouseButtons() & 1 == 1
}

unsafe fn bounds(window: *mut AnyObject) -> NSRect {
    let b = get(window, "kCGWindowBounds");
    rect(number(b, "X"), number(b, "Y"), number(b, "Width"), number(b, "Height"))
}

fn too_small(r: NSRect) -> bool {
    r.size.width <= SMALLEST.0 || r.size.height <= SMALLEST.1
}

/// Number and bounds of the frontmost ordinary window of a program. Minimised windows are not counted.
pub fn front_window(pid: i32) -> Option<(u32, NSRect)> {
    unsafe {
        let list: Id =
            Retained::from_raw(CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | NO_DESKTOP_ELEMENTS, 0))?;
        let count: usize = msg_send![&list, count];
        (0..count).find_map(|i| {
            let w: *mut AnyObject = msg_send![&list, objectAtIndex: i];
            if number(w, "kCGWindowOwnerPID") as i32 != pid || number(w, "kCGWindowLayer") != 0.0 {
                return None;
            }
            let b = bounds(w);
            (!too_small(b)).then_some((number(w, "kCGWindowNumber") as u32, b))
        })
    }
}

/// Bounds of one known window, or None when it is closed or not on screen. Far cheaper than [`front_window`].
pub fn window_bounds(id: u32) -> Option<NSRect> {
    unsafe {
        let ids = [id as usize as *const c_void]; // this call wants the bare numbers, not objects
        let ids: Id = Retained::from_raw(CFArrayCreate(null(), ids.as_ptr(), 1, null()))?;
        let list: Id =
            Retained::from_raw(CGWindowListCreateDescriptionFromArray(Retained::as_ptr(&ids) as *mut _))?;
        let count: usize = msg_send![&list, count];
        if count == 0 {
            return None;
        }
        let w: *mut AnyObject = msg_send![&list, objectAtIndex: 0usize];
        (number(w, "kCGWindowIsOnscreen") == 1.0).then(|| bounds(w))
    }
}

/// On its way to the Dock a window shrinks by itself, faster than a person would resize it.
pub fn is_minimising(now: NSRect, before: NSRect) -> bool {
    let (n, b) = (now.size, before.size);
    let shrank = b.width > 0.0 && n.width < b.width * 0.9 && n.height < b.height * 0.9;
    too_small(now) || shrank && !mouse_held()
}

/// True when a window that is off screen was really closed.
///
/// macOS keeps minimised, hidden and closed-but-undoable windows in the same list, and only private flags in
/// SkyLight, the framework behind the window server, tell them apart. The flags were found by trying each case
/// on macOS 27.3. If these calls ever disappear, the answer is always no and the farewell is simply not played.
pub fn was_closed(id: u32) -> bool {
    const MINIMISED: u64 = 1 << 48;
    const HIDDEN: u64 = 1 << 39;
    const SHOWN: u64 = 1 << 1;
    type Connection = unsafe extern "C" fn() -> i32;
    type Query = unsafe extern "C" fn(i32, *const AnyObject, i32) -> *mut AnyObject;
    type Results = unsafe extern "C" fn(*mut AnyObject) -> *mut AnyObject;
    type Advance = unsafe extern "C" fn(*mut AnyObject) -> bool;
    type Flags = unsafe extern "C" fn(*mut AnyObject) -> u64;

    unsafe {
        let library = c"/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight";
        let library = libc::dlopen(library.as_ptr(), libc::RTLD_LAZY);
        if library.is_null() {
            return false;
        }
        let calls = [
            c"CGSMainConnectionID",
            c"SLSWindowQueryWindows",
            c"SLSWindowQueryResultCopyWindows",
            c"SLSWindowIteratorAdvance",
            c"SLSWindowIteratorGetTags",
            c"SLSWindowIteratorGetAttributes",
        ]
        .map(|name| libc::dlsym(library, name.as_ptr()));
        if calls.iter().any(|c| c.is_null()) {
            return false;
        }
        let connection: Connection = transmute(calls[0]);
        let query: Query = transmute(calls[1]);
        let results: Results = transmute(calls[2]);
        let advance: Advance = transmute(calls[3]);
        let tags: Flags = transmute(calls[4]);
        let attributes: Flags = transmute(calls[5]);

        let ids = NSArray::from_retained_slice(&[NSNumber::new_u32(id)]);
        let ids: *const AnyObject = (&*ids as *const NSArray<NSNumber>).cast();
        let Some(found) = Retained::from_raw(query(connection(), ids, 1)) else { return true };
        let Some(windows) = Retained::from_raw(results(Retained::as_ptr(&found) as *mut _)) else {
            return true;
        };
        let window = Retained::as_ptr(&windows) as *mut AnyObject;
        if !advance(window) {
            return true; // no such window any more
        }
        tags(window) & (MINIMISED | HIDDEN) == 0 && attributes(window) & SHOWN == 0
    }
}
