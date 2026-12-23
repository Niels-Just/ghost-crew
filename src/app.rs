//! The program's state, and the two helpers through which timers and event handlers reach it.
//! Everything runs on the main thread, so one thread-local is all the sharing that is needed.

use crate::{bosun::Bosun, log::ShipsLog, system::Stats};
use block2::RcBlock;
use objc2::rc::{autoreleasepool, Retained};
use objc2_foundation::NSTimer;
use std::{cell::RefCell, ptr::NonNull};

pub struct App {
    /// The frame and the pirate on the terminal window.
    pub bosun: Option<Bosun>,
    /// The activity monitor on the desktop.
    pub log: Option<ShipsLog>,
    pub stats: Stats,
    /// Process id of iTerm2 while it is the app in front.
    pub iterm: Option<i32>,
    /// Latest processor load, 0 to 1.
    pub load: f64,
}

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) } }

pub fn start(app: App) {
    APP.with(|a| *a.borrow_mut() = Some(app));
}

/// Run `f` on the app. Does nothing if we are already inside another call.
pub fn with(f: impl FnOnce(&mut App)) {
    APP.with(|a| {
        if let Ok(mut a) = a.try_borrow_mut() {
            if let Some(a) = a.as_mut() {
                f(a)
            }
        }
    })
}

/// Like [`with`], for the bosun only; also passes the process id of iTerm2.
pub fn with_bosun(f: impl FnOnce(&mut Bosun, Option<i32>)) {
    with(|a| {
        if let Some(b) = a.bosun.as_mut() {
            f(b, a.iterm)
        }
    })
}

/// Call `f` every `secs` seconds. `slack` lets macOS bundle wake-ups, which saves power.
pub fn every(secs: f64, slack: f64, f: impl Fn() + 'static) -> Retained<NSTimer> {
    let block = RcBlock::new(move |_: NonNull<NSTimer>| autoreleasepool(|_| f()));
    let timer = unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(secs, true, &block) };
    timer.setTolerance(slack);
    timer
}

/// Stop a timer, if it is running.
pub fn stop(timer: &mut Option<Retained<NSTimer>>) {
    if let Some(t) = timer.take() {
        t.invalidate()
    }
}
