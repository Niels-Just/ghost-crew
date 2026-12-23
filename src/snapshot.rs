//! Development only (`--features snapshot`): look at the windows without a screen recording, which would need
//! permission and would show the rest of the desktop too. Controlled by environment variables:
//! - `SNAP=folder`           draw both windows to PNG files after ten seconds, then stop
//! - `SNAP=folder ACTS=1`    film the captain's acts, with made-up readings
//! - `FOLLOW=pid`            follow the windows of this program instead of iTerm2
//! - `FOLLOW=pid SNAP=folder [LEAVE=1]`  also film the frame while it moves, or only its farewell
//!
//! `crew --readings` prints what the widget would show, to compare with `top`.

use crate::app::{every, with, with_bosun};
use crate::mac::string;
use crate::system::Stats;
use objc2::{class, msg_send, runtime::AnyObject};
use objc2_app_kit::NSWindow;
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSDictionary, NSString};
use std::{cell::Cell, env, mem::forget, process::exit, ptr::null_mut, time::Duration};

pub fn start() {
    let set = |name: &str| env::var(name).is_ok();
    if let Some(pid) = env::var("FOLLOW").ok().and_then(|p| p.parse().ok()) {
        follow(pid);
        if set("SNAP") {
            film_frame(set("LEAVE"))
        }
    } else if set("ACTS") {
        // `forget` keeps a timer running until the program ends
        forget(every(4.0, 0.0, || {
            with(|a| {
                let mut n = 0;
                a.log.as_mut().expect("the widget").rehearse(12.0, |win| {
                    draw(win, &format!("act_{n:03}"));
                    n += 1
                })
            });
            exit(0)
        }))
    } else if set("SNAP") {
        forget(every(10.0, 0.0, || {
            with(|a| {
                if let Some(l) = &a.log {
                    draw(l.window(), "log")
                }
                if let Some(b) = &a.bosun {
                    draw(&b.win, "bosun")
                }
            });
            exit(0)
        }))
    }
}

fn follow(pid: i32) {
    forget(every(0.5, 0.0, move || {
        with(|a| {
            if a.iterm != Some(pid) {
                a.iterm = Some(pid);
                if let Some(b) = a.bosun.as_mut() {
                    b.track(Some(pid))
                }
            }
        })
    }))
}

fn film_frame(only_farewell: bool) {
    let n = Cell::new(0);
    forget(every(1.0 / 15.0, 0.0, move || {
        with_bosun(|b, _| {
            if let Some(win) = b.leaper() {
                let (o, f) = (win.frame().origin, b.win.frame());
                println!(
                    "leap {:02}: {} {} | {} {} {} {}",
                    n.get() + 1,
                    o.x,
                    o.y,
                    f.origin.x,
                    f.origin.y,
                    f.size.width,
                    f.size.height
                );
                draw(win, &format!("leap_{:02}", n.get() + 1))
            }
            if b.leaving() || b.following() && !only_farewell {
                n.set(n.get() + 1);
                draw(&b.win, &format!("film_{:02}", n.get()))
            } else if only_farewell && n.get() > 0 {
                exit(0)
            }
        })
    }))
}

pub fn print_readings() {
    let mut stats = Stats::new();
    stats.cpu();
    stats.busiest(5);
    std::thread::sleep(Duration::from_secs(6));
    let load = stats.cpu().unwrap_or(0.0) * 100.0;
    println!("processor {load:.1}%, memory {:.2} GB", stats.memory() / 1_073_741_824.0);
    for p in stats.busiest(5) {
        println!("{:<22} {:>6.1}% {:>7.0} MB", p.name, p.cpu * 100.0, p.mem / 1_048_576.0)
    }
}

/// Draw a window to `$SNAP/<name>.png`, at twice its size in points.
fn draw(win: &NSWindow, name: &str) {
    const PNG: usize = 4;
    let file = format!("{}/{name}.png", env::var("SNAP").expect("SNAP names a folder"));
    let size = win.frame().size;
    unsafe {
        let new: *mut AnyObject = msg_send![class!(NSBitmapImageRep), alloc];
        let bitmap: *mut AnyObject = msg_send![new,
            initWithBitmapDataPlanes: null_mut::<*mut u8>(),
            pixelsWide: size.width as isize * 2,
            pixelsHigh: size.height as isize * 2,
            bitsPerSample: 8isize,
            samplesPerPixel: 4isize,
            hasAlpha: true,
            isPlanar: false,
            colorSpaceName: &*string("NSDeviceRGBColorSpace"),
            bytesPerRow: 0isize,
            bitsPerPixel: 0isize
        ];
        let _: () = msg_send![bitmap, setSize: size];
        let context: *mut AnyObject =
            msg_send![class!(NSGraphicsContext), graphicsContextWithBitmapImageRep: bitmap];
        let context: *mut CGContext = msg_send![context, CGContext];
        let layer = win.contentView().and_then(|v| v.layer()).expect("layer-backed view");
        let _: () = msg_send![&layer, renderInContext: context];
        let options = NSDictionary::<NSString, AnyObject>::new();
        let png: *mut AnyObject = msg_send![bitmap, representationUsingType: PNG, properties: &*options];
        let _: bool = msg_send![png, writeToFile: &*string(&file), atomically: false];
    }
}
