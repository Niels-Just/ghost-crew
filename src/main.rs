//! Ghost Crew: a frame with a hanging pirate around the iTerm2 window, and the Ship's Log, a small activity
//! monitor on the desktop.
//!
//! Usage: `crew <assets folder> [--no-pirate] [--no-log]`
//!
//! This file only starts things and connects macOS events to them. Where to look for the rest:
//! - `bosun/`  the frame and the pirate on the terminal window: following, swinging, saying goodbye
//! - `log/`    the widget: its layout, the captain and the ship
//! - `system/` readings: processor, memory, network, programs, battery, disk
//! - `mac/`    thin wrappers around macOS windows and layers

mod app;
mod bosun;
mod log;
mod mac;
#[cfg(feature = "snapshot")]
mod snapshot;
mod system;
mod theme;

use app::{every, with, with_bosun, App};
use block2::RcBlock;
use mac::{get, string};
use objc2::{msg_send, runtime::AnyObject, MainThreadMarker};
use objc2_app_kit::*;
use objc2_foundation::NSNotification;
use std::{process::exit, ptr::NonNull};

const ITERM: &str = "com.googlecode.iterm2";
/// Seconds between two readings of the system.
const READ_EVERY: f64 = 3.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    #[cfg(feature = "snapshot")]
    if has("--readings") {
        return snapshot::print_readings();
    }
    let Some(assets) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("usage: crew <assets folder> [--no-pirate] [--no-log]");
        exit(1)
    };

    let mtm = MainThreadMarker::new().expect("main thread");
    let ns_app = NSApplication::sharedApplication(mtm);
    ns_app.setActivationPolicy(NSApplicationActivationPolicy::Accessory); // no Dock icon
    let workspace = NSWorkspace::sharedWorkspace();

    let mut state = App {
        bosun: (!has("--no-pirate")).then(|| bosun::Bosun::new(mtm, assets)),
        log: (!has("--no-log")).then(|| log::ShipsLog::new(mtm, assets)),
        stats: system::Stats::new(),
        iterm: workspace.frontmostApplication().and_then(|a| iterm_pid(&a)),
        load: 0.0,
    };
    if let Some(l) = &state.log {
        l.show()
    }
    state.stats.cpu(); // the first reading only sets the starting point
    app::start(state);
    with_bosun(|b, pid| b.track(pid));

    // The handlers live as long as these variables, that is until the program ends.
    let _front = watch_front_app(&workspace);
    let _mouse = watch_mouse();
    let _clicks = watch_widget_clicks();
    let _readings = every(READ_EVERY, 0.8, read_system);
    #[cfg(feature = "snapshot")]
    snapshot::start();
    ns_app.run();
}

/// Refresh the widget, unless it is completely covered: then nobody is looking.
fn read_system() {
    with(|a| {
        let App { log: Some(log), stats, load, .. } = a else { return };
        if !log.visible() {
            return;
        }
        if let Some(l) = stats.cpu() {
            *load = l
        }
        log.update(stats, *load)
    })
}

fn iterm_pid(app: &NSRunningApplication) -> Option<i32> {
    #[cfg(feature = "snapshot")]
    if let Ok(stand_in) = std::env::var("BUNDLE") {
        return (app.bundleIdentifier()?.to_string() == stand_in).then(|| app.processIdentifier());
    }
    (app.bundleIdentifier()?.to_string() == ITERM).then(|| app.processIdentifier())
}

/// macOS tells us when another app comes to the front, so there is no need to keep checking.
#[must_use]
fn watch_front_app(workspace: &NSWorkspace) -> impl Sized {
    let me = std::process::id() as i32;
    let handler = RcBlock::new(move |n: NonNull<NSNotification>| unsafe {
        let info: *mut AnyObject = msg_send![n.as_ref(), userInfo];
        let app = get(info, "NSWorkspaceApplicationKey") as *const NSRunningApplication;
        if app.is_null() || (*app).processIdentifier() == me {
            return;
        }
        let pid = iterm_pid(&*app);
        with(|a| a.iterm = pid);
        with_bosun(|b, pid| b.track(pid));
    });
    let name = string("NSWorkspaceDidActivateApplicationNotification");
    unsafe {
        workspace.notificationCenter().addObserverForName_object_queue_usingBlock(
            Some(&name),
            None,
            None,
            &handler,
        )
    }
}

/// A press may start a drag, and a release may minimise or restore: follow the window closely around both.
#[must_use]
fn watch_mouse() -> impl Sized {
    let handler = RcBlock::new(|e: NonNull<NSEvent>| {
        let released = unsafe { e.as_ref() }.r#type() == NSEventType::LeftMouseUp;
        with_bosun(|b, pid| {
            if pid.is_some() {
                if released {
                    b.track(pid)
                }
                b.follow()
            }
        })
    });
    let events = NSEventMask::LeftMouseDown | NSEventMask::LeftMouseUp;
    NSEvent::addGlobalMonitorForEventsMatchingMask_handler(events, &handler)
}

/// On the widget itself: a double click opens Activity Monitor, a right click quits.
#[must_use]
fn watch_widget_clicks() -> impl Sized {
    let handler = RcBlock::new(|e: NonNull<NSEvent>| -> *mut NSEvent {
        let event = unsafe { e.as_ref() };
        if event.r#type() == NSEventType::RightMouseDown {
            exit(0)
        }
        if event.clickCount() == 2 {
            let open = std::process::Command::new("/usr/bin/open")
                .args(["-b", "com.apple.ActivityMonitor"])
                .status();
            if let Err(e) = open {
                eprintln!("crew: cannot open Activity Monitor: {e}")
            }
        }
        e.as_ptr()
    });
    let events = NSEventMask::LeftMouseUp | NSEventMask::RightMouseDown;
    unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(events, &handler) }
}
