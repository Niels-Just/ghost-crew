//! When another terminal window comes to the front, the bosun leaps across to it.
//!
//! He makes the jump in a small window of his own, because one window cannot stretch over two screens. The frame
//! goes straight to the new window and waits for him there.

use super::{art, turned};
use crate::mac::{layers::*, rect, Id};
use objc2::{rc::Retained, MainThreadMarker};
use objc2_app_kit::{NSFloatingWindowLevel, NSWindow, NSWindowCollectionBehavior};
use objc2_foundation::{NSPoint, NSTimer};
use objc2_quartz_core::CALayer;
use std::{f64::consts::TAU, time::Instant};

/// Half the side of his window: room to turn all the way round his hand.
const REACH: f64 = 150.0;

pub struct Leaper {
    win: Retained<NSWindow>,
    man: Retained<CALayer>,
    jump: Option<Jump>,
}

struct Jump {
    from: (f64, f64),
    /// How he hung when he let go.
    angle: f64,
    since: Instant,
    timer: Retained<NSTimer>,
    /// Where his hand is now.
    at: (f64, f64),
}

impl Leaper {
    pub fn new(mtm: MainThreadMarker, picture: &Id) -> Leaper {
        let (win, root) = window(mtm, rect(0.0, 0.0, 2.0 * REACH, 2.0 * REACH), NSFloatingWindowLevel);
        win.setIgnoresMouseEvents(true);
        win.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        let man = add_picture(&root, picture, rect(0.0, 0.0, art::SIZE.0, art::SIZE.1));
        man.setAnchorPoint(NSPoint::new(art::GRIP.0, art::GRIP.1));
        man.setPosition(NSPoint::new(REACH, REACH));
        Leaper { win, man, jump: None }
    }

    /// Where his hand is, while he is in the air.
    pub fn at(&self) -> Option<(f64, f64)> {
        self.jump.as_ref().map(|j| j.at)
    }

    #[cfg(feature = "snapshot")]
    pub fn window(&self) -> &NSWindow {
        &self.win
    }

    pub fn start(&mut self, from: (f64, f64), angle: f64, timer: Retained<NSTimer>) {
        self.stop();
        self.jump = Some(Jump { from, angle, since: Instant::now(), timer, at: from });
    }

    /// One frame on the way to `to`, which may itself be moving. False once he has landed.
    pub fn step(&mut self, to: (f64, f64), pictures: &[Id]) -> bool {
        let Some(j) = &mut self.jump else { return false };
        let t = j.since.elapsed().as_secs_f64() / length(j.from, to);
        if t >= 1.0 {
            return false;
        }
        let (at, angle) = pose(t, j.from, to, j.angle);
        j.at = at;
        still(|| {
            set_picture(&self.man, &pictures[1 + (t * 6.0) as usize % 4]);
            self.man.setTransform(turned(angle))
        });
        self.win.setFrameOrigin(NSPoint::new(at.0 - REACH, at.1 - REACH));
        if !self.win.isVisible() {
            self.win.orderFrontRegardless()
        }
        true
    }

    pub fn stop(&mut self) {
        if let Some(j) = self.jump.take() {
            j.timer.invalidate();
            self.win.orderOut(None)
        }
    }
}

/// Seconds in the air: a little longer for a wide jump.
fn length(from: (f64, f64), to: (f64, f64)) -> f64 {
    0.42 + ((to.0 - from.0).hypot(to.1 - from.1) / 5000.0).min(0.25)
}

/// Where his hand is and how he is turned, `t` from 0 to 1. One somersault in the direction of the jump.
fn pose(t: f64, from: (f64, f64), to: (f64, f64), angle: f64) -> ((f64, f64), f64) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let height = 70.0 + dx.hypot(dy) * 0.12;
    let round = t * t * (3.0 - 2.0 * t);
    let turn = if dx < 0.0 { TAU } else { -TAU };
    let at = (from.0 + dx * t, from.1 + dy * t + height * 4.0 * t * (1.0 - t));
    (at, angle + (turn - angle) * round)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_one_grip_and_lands_on_the_other() {
        let (a, b) = ((900.0, 500.0), (-300.0, 720.0));
        assert_eq!(pose(0.0, a, b, 0.3), (a, 0.3));
        let (at, angle) = pose(1.0, a, b, 0.3);
        assert!((at.0 - b.0).abs() < 1e-9 && (at.1 - b.1).abs() < 1e-9 && (angle - TAU).abs() < 1e-9);
    }

    #[test]
    fn jumps_up_even_when_the_windows_are_stacked() {
        let ((x, y), _) = pose(0.5, (10.0, 20.0), (10.0, 20.0), 0.0);
        assert!(x == 10.0 && y > 80.0);
        assert!(length((0.0, 0.0), (9000.0, 0.0)) < 0.7);
    }
}
