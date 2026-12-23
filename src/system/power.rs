//! Battery and disk. These hardly change, so the widget asks only once a minute.

use crate::mac::{get, number, string, Id};
use objc2::{class, msg_send, rc::Retained, runtime::AnyObject};
use objc2_foundation::{NSArray, NSHomeDirectory};
use std::ptr::null_mut;

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOPSCopyPowerSourcesInfo() -> *mut AnyObject;
    fn IOPSCopyPowerSourcesList(info: *mut AnyObject) -> *mut AnyObject;
    fn IOPSGetPowerSourceDescription(info: *mut AnyObject, source: *mut AnyObject) -> *mut AnyObject;
}

/// Charge from 0 to 1, and whether the charger is connected. None on a Mac without a battery.
pub fn battery() -> Option<(f64, bool)> {
    unsafe {
        let info: Id = Retained::from_raw(IOPSCopyPowerSourcesInfo())?;
        let info_ptr = Retained::as_ptr(&info) as *mut AnyObject;
        let list: Id = Retained::from_raw(IOPSCopyPowerSourcesList(info_ptr))?;
        let count: usize = msg_send![&list, count];
        if count == 0 {
            return None;
        }
        let source = IOPSGetPowerSourceDescription(info_ptr, msg_send![&list, objectAtIndex: 0usize]);
        let (max, state) = (number(source, "Max Capacity"), get(source, "Power Source State"));
        if max <= 0.0 || state.is_null() {
            return None;
        }
        let plugged_in = msg_send![state, isEqualToString: &*string("AC Power")];
        Some((number(source, "Current Capacity") / max, plugged_in))
    }
}

/// Used share of the disk, counting space that macOS can free by itself as free.
pub fn disk() -> f64 {
    const TOTAL: &str = "NSURLVolumeTotalCapacityKey";
    const FREE: &str = "NSURLVolumeAvailableCapacityForImportantUsageKey";
    unsafe {
        let home: Id = msg_send![class!(NSURL), fileURLWithPath: &*NSHomeDirectory()];
        let keys = NSArray::from_retained_slice(&[string(TOTAL), string(FREE)]);
        let values: *mut AnyObject =
            msg_send![&home, resourceValuesForKeys: &*keys, error: null_mut::<*mut AnyObject>()];
        let total = number(values, TOTAL);
        if total > 0.0 {
            1.0 - number(values, FREE) / total
        } else {
            0.0
        }
    }
}
