//! Questions about other programs' windows. Only position and size are read, never what is in them.

use super::{get, number, rect, Id};
use objc2::{msg_send, rc::Retained, runtime::AnyObject};
use objc2_app_kit::NSEvent;
use objc2_foundation::{NSArray, NSNumber, NSRect};
use std::{
    ffi::{c_void, CStr},
    mem::transmute,
    ptr::null,
    sync::OnceLock,
};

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

/// A window that shrinks by itself, faster than a person would resize it, is on its way to the Dock. The fallback for
/// when [`is_minimised`] cannot tell.
pub fn is_shrinking(now: NSRect, before: NSRect) -> bool {
    let (n, b) = (now.size, before.size);
    let shrank = b.width > 0.0 && n.width < b.width * 0.9 && n.height < b.height * 0.9;
    too_small(now) || shrank && !mouse_held()
}

/// True when a window that is off screen was really closed, and not minimised, hidden or on another desktop.
pub fn was_closed(id: u32) -> bool {
    match flags(id) {
        Flags::Known { tags, attributes } => tags & (MINIMISED | HIDDEN) == 0 && attributes & SHOWN == 0,
        Flags::NoWindow => true,
        Flags::Unavailable => false,
    }
}

/// True from the moment a window sets off for the Dock until it leaves it again.
pub fn is_minimised(id: u32) -> bool {
    matches!(flags(id), Flags::Known { tags, .. } if tags & MINIMISED != 0)
}

/// True while macOS plays its own animation with the window, to or from the Dock.
pub fn is_animated(id: u32) -> bool {
    matches!(flags(id), Flags::Known { tags, .. } if tags & ANIMATED != 0)
}

// Found by watching test windows on macOS 27.3; there is no documentation.
const MINIMISED: u64 = 1 << 60;
const HIDDEN: u64 = 1 << 39;
const ANIMATED: u64 = 1 << 34;
const SHOWN: u64 = 1 << 1;

enum Flags {
    Known { tags: u64, attributes: u64 },
    NoWindow,
    Unavailable,
}

/// What the window server knows about a window.
///
/// macOS keeps minimised, hidden and closed-but-undoable windows in the same public list, and only private flags
/// in SkyLight, the framework behind the window server, tell them apart. If these calls ever disappear, the
/// answer is `Unavailable` and the farewells are simply not played.
fn flags(id: u32) -> Flags {
    let Some(sky) = SkyLight::get() else { return Flags::Unavailable };
    unsafe {
        let ids = NSArray::from_retained_slice(&[NSNumber::new_u32(id)]);
        let ids: *const AnyObject = (&*ids as *const NSArray<NSNumber>).cast();
        let found = Retained::from_raw((sky.query)((sky.connection)(), ids, 1));
        let Some(found) = found else { return Flags::NoWindow };
        let windows = Retained::from_raw((sky.results)(Retained::as_ptr(&found) as *mut _));
        let Some(windows) = windows else { return Flags::NoWindow };
        let window = Retained::as_ptr(&windows) as *mut AnyObject;
        if !(sky.advance)(window) {
            return Flags::NoWindow;
        }
        Flags::Known { tags: (sky.tags)(window), attributes: (sky.attributes)(window) }
    }
}

struct SkyLight {
    connection: unsafe extern "C" fn() -> i32,
    query: unsafe extern "C" fn(i32, *const AnyObject, i32) -> *mut AnyObject,
    results: unsafe extern "C" fn(*mut AnyObject) -> *mut AnyObject,
    advance: unsafe extern "C" fn(*mut AnyObject) -> bool,
    tags: unsafe extern "C" fn(*mut AnyObject) -> u64,
    attributes: unsafe extern "C" fn(*mut AnyObject) -> u64,
}

impl SkyLight {
    /// Looked up once; None if any of the calls is missing.
    fn get() -> Option<&'static SkyLight> {
        static CALLS: OnceLock<Option<SkyLight>> = OnceLock::new();
        CALLS.get_or_init(SkyLight::load).as_ref()
    }

    #[allow(clippy::missing_transmute_annotations)] // the types stand in the struct above
    fn load() -> Option<SkyLight> {
        unsafe {
            let library = c"/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight";
            let library = libc::dlopen(library.as_ptr(), libc::RTLD_LAZY);
            if library.is_null() {
                return None;
            }
            let find = |name: &CStr| {
                let call = libc::dlsym(library, name.as_ptr());
                (!call.is_null()).then_some(call)
            };
            Some(SkyLight {
                connection: transmute::<*mut c_void, _>(find(c"CGSMainConnectionID")?),
                query: transmute::<*mut c_void, _>(find(c"SLSWindowQueryWindows")?),
                results: transmute::<*mut c_void, _>(find(c"SLSWindowQueryResultCopyWindows")?),
                advance: transmute::<*mut c_void, _>(find(c"SLSWindowIteratorAdvance")?),
                tags: transmute::<*mut c_void, _>(find(c"SLSWindowIteratorGetTags")?),
                attributes: transmute::<*mut c_void, _>(find(c"SLSWindowIteratorGetAttributes")?),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_window_counts_as_closed() {
        assert!(was_closed(u32::MAX) && !is_minimised(u32::MAX) && !is_animated(u32::MAX));
    }

    /// As recorded from a real window on its way to the Dock, and one that is just being shown.
    #[test]
    fn recorded_flags_are_read_correctly() {
        let (leaving, shown) = (0x1300000500482001u64, 0x300000100482001u64);
        assert!(leaving & MINIMISED != 0 && leaving & ANIMATED != 0 && leaving & HIDDEN == 0);
        assert!(shown & (MINIMISED | ANIMATED | HIDDEN) == 0 && 0x8100480001u64 & HIDDEN != 0);
    }
}
