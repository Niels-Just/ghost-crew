//! What is left of the terminal after it goes: a closed window drifts off like a ghost while the bosun drops, a
//! minimised one fades as he dives after it, and a terminal that quits altogether sinks beneath the waves with him
//! still holding on.
//!
//! [`Kind::scene`] is plain arithmetic, so the tests can check it without a window.

use objc2::rc::Retained;
use objc2_app_kit::NSBezierPath;
use objc2_foundation::{NSPoint, NSTimer};
use std::{f64::consts::PI, time::Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// One window was closed.
    Drift,
    /// The window was minimised.
    Dive,
    /// The whole terminal quit.
    Sink,
}

/// One moment of the farewell. Offsets in points, angles in radians, opacities from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub x: f64,
    pub y: f64,
    pub turn: f64,
    pub scale: f64,
    /// Opacities of the window's dark ghost, its lines and the sea.
    pub panel: f64,
    pub lines: f64,
    pub sea: f64,
    /// The bosun's own offset, turn and opacity.
    pub man: (f64, f64),
    pub spin: f64,
    pub man_opacity: f64,
}

/// A farewell in progress.
pub struct Farewell {
    pub kind: Kind,
    from: Instant,
    owner: i32,
    timer: Retained<NSTimer>,
}

impl Farewell {
    /// `owner` is the process the window belonged to.
    pub fn new(kind: Kind, owner: i32, timer: Retained<NSTimer>) -> Farewell {
        Farewell { kind, from: Instant::now(), owner, timer }
    }

    pub fn time(&self) -> f64 {
        self.from.elapsed().as_secs_f64()
    }

    /// When an app quits, its windows close a moment before it is gone. If that happens, sink instead.
    pub fn notice_quit(&mut self) {
        let gone = || unsafe { libc::kill(self.owner, 0) } != 0; // signal 0 only asks whether it exists
        if self.kind == Kind::Drift && self.time() < 0.3 && gone() {
            self.kind = Kind::Sink;
            self.from = Instant::now()
        }
    }
}

impl Drop for Farewell {
    fn drop(&mut self) {
        self.timer.invalidate()
    }
}

impl Kind {
    /// Seconds until everything has faded or gone under.
    pub fn length(self) -> f64 {
        match self {
            Kind::Drift => 1.15,
            Kind::Dive => 0.9,
            Kind::Sink => 2.1,
        }
    }

    /// The scene after `t` seconds, for a window of this height.
    pub fn scene(self, t: f64, height: f64) -> Scene {
        match self {
            Kind::Drift => {
                let rise = 1.0 - (1.0 - (t / 1.1).clamp(0.0, 1.0)).powi(3);
                let left = 1.0 - ease(t / 1.05);
                let fall = (t - 0.2).max(0.0); // he hangs in the air for a beat, then notices
                Scene {
                    x: (t * 5.0).sin() * 5.0 * rise,
                    y: 54.0 * rise,
                    turn: (t * 3.0).sin() * 0.012,
                    scale: 1.0 - 0.05 * rise,
                    panel: 0.55 * left * left,
                    lines: left,
                    sea: 0.0,
                    man: (14.0 * fall, -760.0 * fall * fall),
                    spin: -3.2 * fall,
                    man_opacity: 1.0 - ease((t - 0.75) / 0.35),
                }
            }
            Kind::Dive => {
                let away = ease(t / 0.4);
                Scene {
                    x: 0.0,
                    y: -40.0 * away,
                    turn: 0.0,
                    scale: 1.0 - 0.08 * away,
                    panel: 0.0, // macOS shows the real window on its way to the Dock
                    lines: 1.0 - away,
                    sea: 0.0,
                    man: (50.0 * t, 190.0 * t - 850.0 * t * t), // a small hop, then down
                    spin: -PI * ease(t / 0.65),                 // until he falls hands first
                    man_opacity: 1.0 - ease((t - 0.6) / 0.28),
                }
            }
            Kind::Sink => Scene {
                x: 0.0,
                y: -(height + 130.0) * (t / 1.75).clamp(0.0, 1.0).powi(2),
                turn: 0.13 * ease(t / 0.9),
                scale: 1.0,
                panel: 0.6,
                lines: 1.0,
                sea: ease(t / 0.3) * (1.0 - ease((t - 1.75) / 0.35)),
                man: (0.0, 0.0),
                spin: (t * 9.0).sin() * 0.12,
                man_opacity: 1.0,
            },
        }
    }
}

impl Scene {
    /// Where a point of the window, measured from its middle, has been carried to.
    pub fn carry(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (sin, cos) = self.turn.sin_cos();
        (x * cos - y * sin + self.x, x * sin + y * cos + self.y)
    }
}

/// The surface of the sea from `x0` to `x1`, flat at both ends.
pub fn waves(x0: f64, x1: f64, level: f64, t: f64) -> Retained<NSBezierPath> {
    let path = NSBezierPath::bezierPath();
    path.moveToPoint(NSPoint::new(x0, level));
    let mut x = x0;
    while x < x1 {
        x += 4.0;
        let calm_ends = ((x - x0).min(x1 - x) / 60.0).clamp(0.0, 1.0);
        let wave = (x / 23.0 + t * 5.0).sin() * 4.0 + (x / 11.0 - t * 7.0).sin() * 2.0;
        path.lineToPoint(NSPoint::new(x, level + calm_ends * wave));
    }
    path
}

fn ease(t: f64) -> f64 {
    (1.0 - (t.clamp(0.0, 1.0) * PI).cos()) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_where_the_window_was() {
        for kind in [Kind::Drift, Kind::Dive, Kind::Sink] {
            let s = kind.scene(0.0, 400.0);
            assert!(s.x == 0.0 && s.y == 0.0 && s.turn == 0.0 && s.scale == 1.0 && s.lines == 1.0, "{s:?}");
            assert!(s.man == (0.0, 0.0) && s.man_opacity == 1.0, "{s:?}");
        }
    }

    #[test]
    fn leaves_nothing_behind() {
        let s = Kind::Drift.scene(Kind::Drift.length(), 400.0);
        assert!(s.lines < 0.01 && s.panel < 0.01 && s.man_opacity < 0.01, "{s:?}");
        let s = Kind::Dive.scene(Kind::Dive.length(), 400.0);
        assert!(s.lines < 0.01 && s.man_opacity < 0.01, "{s:?}");
        for height in [200.0, 446.0, 1000.0] {
            let s = Kind::Sink.scene(Kind::Sink.length(), height);
            assert!(s.y < -height && s.sea < 0.01, "{s:?}");
        }
    }

    #[test]
    fn moves_smoothly() {
        for kind in [Kind::Drift, Kind::Dive, Kind::Sink] {
            let mut last = kind.scene(0.0, 446.0);
            for i in 1..(kind.length() * 60.0) as usize {
                let s = kind.scene(i as f64 / 60.0, 446.0);
                let steps = ((s.y - last.y).abs(), (s.lines - last.lines).abs(), (s.turn - last.turn).abs());
                assert!(steps.0 < 14.0 && steps.1 < 0.07 && steps.2 < 0.01, "{kind:?} frame {i}: {steps:?}");
                last = s
            }
        }
    }
}
