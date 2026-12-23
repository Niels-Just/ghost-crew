//! Thin wrappers around the parts of macOS this program needs.

pub mod layers;
pub mod windows;

use objc2::{msg_send, rc::Retained, runtime::AnyObject};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

pub type Id = Retained<AnyObject>;

pub fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

pub fn string(t: &str) -> Retained<NSString> {
    NSString::from_str(t)
}

/// Look up `key` in a dictionary; null when the dictionary or the key is missing.
///
/// # Safety
/// `dict` must be null or point to a live NSDictionary.
pub unsafe fn get(dict: *mut AnyObject, key: &str) -> *mut AnyObject {
    if dict.is_null() {
        dict
    } else {
        msg_send![dict, objectForKey: &*string(key)]
    }
}

/// Like [`get`], for numbers; 0 when missing.
///
/// # Safety
/// As for [`get`], and the value must be a number.
pub unsafe fn number(dict: *mut AnyObject, key: &str) -> f64 {
    let value = get(dict, key);
    if value.is_null() {
        0.0
    } else {
        msg_send![value, doubleValue]
    }
}
