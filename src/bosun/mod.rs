//! The frame around the front iTerm2 window, and the bosun hanging from its right edge.
//!
//! The overlay is a separate, click-through window that is kept exactly around the terminal's. Three timers do
//! that, and each runs only while it is needed:
//! - `watch`, 10 times a second while iTerm2 is in front: has the window moved, or gone?
//! - `idle`, 15 times a second while the overlay shows: his gentle sway
//! - `chase`, 240 times a second, only while the window moves, is held, or he still swings

mod art;
mod farewell;
mod leap;
mod swing;

use crate::app::{every, stop, with_bosun};
use crate::mac::{layers::*, rect, windows::*, Id};
use crate::theme::*;
use farewell::{Farewell, Kind};
use leap::Leaper;
use objc2::{rc::Retained, MainThreadMarker};
use objc2_app_kit::*;
use objc2_foundation::*;
use objc2_quartz_core::*;
use std::time::Instant;
use swing::Swing;

/// Room around the terminal window, enough for a full swing.
const PAD: f64 = 140.0;
/// The line sits this far outside the window.
const EDGE: f64 = 1.0;
/// How high up the edge he hangs, as a share of the window's height.
const GRIP_HEIGHT: f64 = 0.62;
/// Seconds to aim ahead of a moving window. What we draw appears a moment late; 0 would trail behind.
const LEAD: f64 = 0.018;
/// Above this speed, in points per second, the lines thin out: no overlay can match it exactly.
const FADE_SPEED: f64 = 2200.0;
/// Seconds to keep an eye on the window after iTerm2 has left the front. An app that quits hands the front to the
/// next one before its windows close, and only what follows tells that apart from switching apps.
const PARTING: f64 = 3.0;
/// Every so many looks, check whether another window has come to the front. A click is noticed at once; this is for
/// the keyboard. Such a check takes 0.05 ms.
const FULL_LOOK: u32 = 2;

pub struct Bosun {
    pub win: Retained<NSWindow>,
    // Layers. `clip` holds everything but the sea, `stage` what drifts off or sinks with the window.
    clip: Retained<CALayer>,
    stage: Retained<CALayer>,
    ghost: Retained<CALayer>,
    lines: Vec<Retained<CAShapeLayer>>,
    corners: Retained<CAShapeLayer>,
    man: Retained<CALayer>,
    sea: Retained<CAShapeLayer>,
    /// Pictures of him: hanging quietly, then four of him kicking.
    pictures: Vec<Id>,
    picture: usize,

    /// The terminal window we follow, and the program it belongs to.
    id: u32,
    owner: i32,
    /// Where the overlay is now, in AppKit coordinates.
    frame: NSRect,
    /// The last two places where the window really was, in CoreGraphics coordinates.
    seen: [(Instant, NSRect); 2],
    /// How far ahead of the window we draw at the moment.
    ahead: (f64, f64),
    /// Opacity of the lines: wanted, and last drawn.
    shown: f64,
    drawn: f64,

    swing: Swing,
    swung: Instant,
    clock: f64,
    looks: u32,
    moved: Instant,
    idle: Option<Retained<NSTimer>>,
    chase: Option<Retained<NSTimer>>,
    watch: Option<Retained<NSTimer>>,
    /// When iTerm2 left the front, while that may still turn out to be a goodbye.
    parting: Option<Instant>,
    farewell: Option<Farewell>,
    leaper: Leaper,
    /// The window he dived after; when it comes back from the Dock, so does he.
    dived: Option<u32>,
}

impl Bosun {
    pub fn new(mtm: MainThreadMarker, assets: &str) -> Bosun {
        let nowhere = rect(0.0, 0.0, 0.0, 0.0);
        let (win, root) = window(mtm, rect(0.0, 0.0, 400.0, 300.0), NSFloatingWindowLevel);
        win.setIgnoresMouseEvents(true);
        win.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );

        let clip = add_layer(&root, nowhere);
        let stage = add_layer(&clip, nowhere);
        let ghost = add_layer(&stage, nowhere);
        ghost.setBackgroundColor(Some(&color(NIGHT, 1.0).CGColor()));
        ghost.setCornerRadius(RADIUS);
        ghost.setOpacity(0.0);
        // from the outside in: three faint, wide strokes for the glow, a dark rim, and the line itself
        let lines =
            [(BLUE, 0.05, 14.0), (BLUE, 0.09, 9.0), (BLUE, 0.14, 6.0), (NIGHT, 1.0, 4.0), (BLUE, 1.0, 1.75)]
                .map(|(hex, alpha, width)| add_line(&stage, hex, alpha, width))
                .into();
        let corners = add_line(&stage, LIGHT, 0.9, 1.75);

        let pictures: Vec<Id> =
            ["hanger", "kick_0", "kick_1", "kick_2", "kick_3"].iter().map(|n| image(assets, n)).collect();
        let man = add_picture(&clip, &pictures[0], rect(0.0, 0.0, art::SIZE.0, art::SIZE.1));
        man.setAnchorPoint(NSPoint::new(art::GRIP.0, art::GRIP.1)); // he turns about his gripping hand
        let leaper = Leaper::new(mtm, &pictures[1]);
        let sea = add_line(&root, LIGHT, 1.0, 2.0);
        sea.setOpacity(0.0);

        let now = Instant::now();
        Bosun {
            win,
            clip,
            stage,
            ghost,
            lines,
            corners,
            man,
            sea,
            pictures,
            picture: 0,
            id: 0,
            owner: 0,
            frame: nowhere,
            seen: [(now, nowhere); 2],
            ahead: (0.0, 0.0),
            shown: 1.0,
            drawn: 1.0,
            swing: Swing::new((0.0, 0.0)),
            swung: now,
            clock: 0.0,
            looks: 0,
            moved: now,
            idle: None,
            chase: None,
            watch: None,
            parting: None,
            farewell: None,
            leaper,
            dived: None,
        }
    }

    // ---- finding the window ----

    /// Put the overlay around the front window of iTerm2 (`pid`), or hide it when there is none.
    pub fn track(&mut self, pid: Option<i32>) {
        if self.farewell.is_some() || self.say_goodbye_if_closed(pid) {
            return;
        }
        let Some(pid) = pid else { return self.part() };
        if self.parting.take().is_some() {
            stop(&mut self.watch) // back in front: watch at the usual pace again
        }
        if self.watch.is_none() {
            self.watch = Some(every(0.1, 0.03, || with_bosun(|b, pid| b.glance(pid))))
        }
        let Some((id, bounds)) = front_window(pid) else { return self.hide() };
        if is_minimised(id) || self.dived == Some(id) && is_animated(id) {
            return self.hide(); // still on its way to or from the Dock; `glance` keeps asking
        }
        let another = id != self.id;
        // he leaps only from a window he is seen hanging on, or on from the middle of a leap
        let leap = another && self.win.isVisible();
        let from = (self.leaper.at().unwrap_or(self.grip()), self.swing.angle);
        self.id = id;
        self.owner = pid;
        self.fit(bounds);
        if another {
            self.swing = Swing::new(self.grip())
        }
        if leap {
            self.leap(from.0, from.1)
        }
    }

    /// iTerm2 is no longer in front. Hide, but look on for a moment: perhaps it is quitting.
    fn part(&mut self) {
        if !self.win.isVisible() {
            if self.parting.is_none() {
                stop(&mut self.watch)
            }
            return self.hide();
        }
        self.hide();
        self.parting = Some(Instant::now());
        stop(&mut self.watch);
        self.watch = Some(every(1.0 / 60.0, 0.0, || with_bosun(|b, _| b.look_back())));
    }

    fn look_back(&mut self) {
        let over = self.parting.is_none_or(|since| since.elapsed().as_secs_f64() > PARTING);
        if !self.say_goodbye_if_closed(None) && over {
            self.parting = None;
            stop(&mut self.watch)
        }
    }

    /// Cheap check of the one window we already know; a full look only now and then, or when it is gone.
    fn glance(&mut self, pid: Option<i32>) {
        self.looks += 1;
        if self.chase.is_some() {
            // the chase already watches this window far more closely, but only this one
            let front = pid.filter(|_| self.looks.is_multiple_of(FULL_LOOK) && !mouse_held());
            if front.and_then(front_window).is_some_and(|(id, _)| id != self.id) {
                self.track(pid)
            }
            return;
        }
        if self.dive_if_minimised() {
            return;
        }
        match window_bounds(self.id) {
            Some(b) if self.win.isVisible() && is_shrinking(b, self.seen[1].1) => self.hide(),
            Some(b) if self.win.isVisible() && !self.looks.is_multiple_of(FULL_LOOK) => self.fit(b),
            _ => self.track(pid),
        }
    }

    fn hide(&mut self) {
        self.end_leap();
        stop(&mut self.idle);
        stop(&mut self.chase);
        if self.win.isVisible() {
            self.win.orderOut(None)
        }
    }

    // ---- following it ----

    /// Stay with the window at screen speed until it has rested and he has stopped swinging.
    pub fn follow(&mut self) {
        self.moved = Instant::now();
        if self.chase.is_some() || !self.win.isVisible() {
            return;
        }
        self.swung = Instant::now();
        self.ahead = (0.0, 0.0);
        if let Some(b) = window_bounds(self.id) {
            self.seen = [(Instant::now(), b); 2]
        }
        self.chase = Some(every(1.0 / 240.0, 0.0, || {
            with_bosun(|b, _| {
                if b.chase.is_some() {
                    b.chase_step()
                }
            })
        }));
    }

    fn chase_step(&mut self) {
        // a window that is held can take off at any moment, so keep watching it
        let rested = self.moved.elapsed().as_millis() >= 600 && self.swing.calm() && self.drawn == 1.0;
        if rested && !mouse_held() {
            return stop(&mut self.chase);
        }
        if self.dive_if_minimised() {
            return;
        }
        let Some(bounds) = window_bounds(self.id) else {
            if !self.say_goodbye_if_closed(None) {
                self.hide()
            }
            return;
        };
        if is_shrinking(bounds, self.seen[1].1) {
            return self.hide();
        }

        let speed = self.speed(bounds);
        self.ahead = ((speed.0 * lead()).round(), (speed.1 * lead()).round());
        self.fade_lines(speed.0.hypot(speed.1));
        let (x, y) = (bounds.origin.x + self.ahead.0, bounds.origin.y + self.ahead.1);
        self.fit(rect(x, y, bounds.size.width, bounds.size.height));

        // he feels the window's real movement, not our guess of where it is going
        let (grip, dt) = (self.grip(), self.swung.elapsed().as_secs_f64());
        self.swung = Instant::now();
        self.swing.step((grip.0 - self.ahead.0, grip.1 + self.ahead.1), dt);
        still(|| self.place_man());
    }

    /// Speed of the window in points per second, judged from its last two real moves.
    fn speed(&mut self, bounds: NSRect) -> (f64, f64) {
        let now = Instant::now();
        if bounds != self.seen[1].1 {
            self.seen = [self.seen[1], (now, bounds)]
        }
        let [(t0, from), (t1, to)] = self.seen;
        let step = (t1 - t0).as_secs_f64();
        let moving = (now - t1).as_secs_f64() < 0.022 && step < 0.05 && to.size == from.size;
        if !moving {
            return (0.0, 0.0); // it rests, has only just started, or is being resized
        }
        let step = step.max(0.006);
        ((to.origin.x - from.origin.x) / step, (to.origin.y - from.origin.y) / step)
    }

    /// Thin the lines out like a ghost at high speed; they return as the window slows down.
    fn fade_lines(&mut self, speed: f64) {
        let wanted = 1.0 - ((speed - FADE_SPEED) / 2500.0).clamp(0.0, 0.85);
        self.shown += (wanted - self.shown) * if wanted < self.shown { 0.6 } else { 0.12 };
        let back = wanted == 1.0 && self.shown > 0.97;
        if (self.shown - self.drawn).abs() > 0.03 || back && self.drawn != 1.0 {
            self.drawn = if self.shown > 0.97 { 1.0 } else { self.shown };
            still(|| self.set_line_opacity(self.drawn))
        }
    }

    fn set_line_opacity(&self, opacity: f64) {
        for l in &self.lines {
            l.setOpacity(opacity as f32)
        }
        self.corners.setOpacity(opacity as f32)
    }

    /// Lay the overlay around a window with these bounds, and show it if it was hidden.
    fn fit(&mut self, b: NSRect) {
        let mtm = MainThreadMarker::new().expect("main thread");
        let Some(main) = NSScreen::screens(mtm).iter().next() else { return };
        let top = main.frame().size.height; // CoreGraphics counts from the top, AppKit from the bottom
        let (w, h) = (b.size.width, b.size.height);
        let frame = rect(b.origin.x - PAD, top - b.origin.y - h - PAD, w + 2.0 * PAD, h + 2.0 * PAD);
        if frame != self.frame {
            let resized = frame.size != self.frame.size;
            self.frame = frame;
            self.follow();
            if resized {
                self.win.setFrame_display(frame, false);
                still(|| self.draw_lines())
            } else {
                self.win.setFrameOrigin(frame.origin)
            }
        }
        if !self.win.isVisible() {
            self.swing = Swing::new(self.grip());
            if self.dived.take() == Some(self.id) {
                self.swing.push(7.0); // he lands with a swing
            }
            self.sway(0.0);
            self.win.orderFrontRegardless();
            self.follow()
        }
        if self.idle.is_none() {
            self.idle = Some(every(1.0 / FPS, 0.03, || {
                with_bosun(|b, _| {
                    if b.idle.is_some() {
                        b.sway(1.0 / FPS)
                    }
                })
            }))
        }
    }

    fn draw_lines(&self) {
        let (w, h) = (self.frame.size.width, self.frame.size.height);
        let all = rect(0.0, 0.0, w, h);
        self.clip.setFrame(all);
        self.stage.setFrame(all);
        self.ghost.setFrame(rect(PAD, PAD, w - 2.0 * PAD, h - 2.0 * PAD));
        let inset = PAD - EDGE;
        let edge = rect(inset, inset, w - 2.0 * inset, h - 2.0 * inset);
        let radius = RADIUS + EDGE;
        let outline = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(edge, radius, radius);
        for l in &self.lines {
            set_path(l, &outline)
        }
        set_path(&self.corners, &corner_strokes(edge, radius, 14.0));
    }

    // ---- the man himself ----

    /// Where he holds on, in screen points.
    fn grip(&self) -> (f64, f64) {
        let f = self.frame;
        let height = f.size.height - 2.0 * PAD;
        (f.origin.x + f.size.width - PAD + EDGE, f.origin.y + PAD + height * GRIP_HEIGHT)
    }

    /// Idle movement; he kicks his legs while he is scared.
    fn sway(&mut self, dt: f64) {
        self.clock += dt;
        let picture = if self.swing.scared() { 1 + (self.clock * 7.0) as usize % 4 } else { 0 };
        still(|| {
            self.show_picture(picture);
            self.place_man()
        });
        self.picture = picture;
    }

    fn show_picture(&self, picture: usize) {
        if picture != self.picture {
            set_picture(&self.man, &self.pictures[picture])
        }
    }

    fn place_man(&self) {
        let grip = self.grip();
        let slip = 34.0 * self.swing.slipped();
        let sway = (self.clock * 1.6).sin() * 0.05;
        let at = NSPoint::new(grip.0 - self.frame.origin.x, grip.1 - self.frame.origin.y - slip);
        self.man.setPosition(at);
        self.man.setTransform(turned(self.swing.angle + sway));
    }

    // ---- changing windows ----

    /// The frame is already around the new window; he lets go of the old one at `from` and jumps after it.
    fn leap(&mut self, from: (f64, f64), angle: f64) {
        let timer = every(1.0 / 120.0, 0.0, || with_bosun(|b, _| b.leap_step()));
        self.leaper.start(from, angle, timer);
        (self.shown, self.drawn) = (0.0, 0.0); // `fade_lines` brings the lines up
        still(|| {
            self.man.setOpacity(0.0);
            self.set_line_opacity(0.0)
        });
        self.leap_step();
        self.follow()
    }

    fn leap_step(&mut self) {
        let grip = self.grip();
        let Some(before) = self.leaper.at() else { return };
        if !self.leaper.step(grip, &self.pictures) {
            self.swing = Swing::new(grip);
            self.swing.push(5.0f64.copysign(grip.0 - before.0)); // his legs swing on the way he was going
            still(|| self.place_man());
            self.end_leap();
            self.follow()
        }
    }

    fn end_leap(&mut self) {
        if self.leaper.at().is_some() {
            still(|| self.man.setOpacity(1.0));
            self.leaper.stop()
        }
    }

    // ---- saying goodbye ----

    /// True while the terminal is playing its last scene.
    #[cfg(feature = "snapshot")]
    pub fn leaving(&self) -> bool {
        self.farewell.is_some()
    }

    #[cfg(feature = "snapshot")]
    pub fn leaper(&self) -> Option<&NSWindow> {
        self.leaper.at().map(|_| self.leaper.window())
    }

    #[cfg(feature = "snapshot")]
    pub fn following(&self) -> bool {
        self.chase.is_some()
    }

    /// If the window we follow was closed, and not just minimised or hidden, start the farewell.
    fn say_goodbye_if_closed(&mut self, pid: Option<i32>) -> bool {
        if self.farewell.is_some() {
            return true;
        }
        let watching = self.win.isVisible() || self.parting.is_some();
        if !watching || window_bounds(self.id).is_some() || !was_closed(self.id) {
            return false;
        }
        // it gave up the front and has no window left: the whole terminal is going down
        let quitting = self.parting.take().is_some() && front_window(self.owner).is_none();
        let kind = if quitting { Kind::Sink } else { Kind::Drift };
        self.begin_farewell(kind, pid.unwrap_or(self.owner));
        true
    }

    /// If the window we follow is off to the Dock, dive after it.
    fn dive_if_minimised(&mut self) -> bool {
        if self.farewell.is_some() || !self.win.isVisible() || !is_minimised(self.id) {
            return false;
        }
        self.dived = Some(self.id);
        self.begin_farewell(Kind::Dive, self.owner);
        true
    }

    fn begin_farewell(&mut self, kind: Kind, owner: i32) {
        self.end_leap();
        for timer in [&mut self.idle, &mut self.watch, &mut self.chase] {
            stop(timer)
        }
        let timer = every(1.0 / 60.0, 0.0, || {
            with_bosun(|b, pid| {
                if b.farewell_step() {
                    b.track(pid) // another terminal window may have been waiting behind it
                }
            })
        });
        self.farewell = Some(Farewell::new(kind, owner, timer));
        self.farewell_step();
        self.win.orderFrontRegardless()
    }

    /// One frame of the farewell; true when it has ended.
    fn farewell_step(&mut self) -> bool {
        let Some(farewell) = self.farewell.as_mut() else { return false };
        farewell.notice_quit();
        let (kind, t) = (farewell.kind, farewell.time());
        if t >= kind.length() {
            self.end_farewell();
            return true;
        }
        let (w, h) = (self.frame.size.width, self.frame.size.height);
        let scene = kind.scene(t, h - 2.0 * PAD);
        let sinking = kind == Kind::Sink;
        let water = PAD - 6.0;
        let picture = 1 + (t * 9.0) as usize % 4;
        still(|| {
            if sinking && !self.clip.masksToBounds() {
                self.clip_to(rect(0.0, water, w, h - water), true) // nothing shows below the water
            }
            let turn_and_move =
                turned(scene.turn).concat(CATransform3D::new_translation(scene.x, scene.y, 0.0));
            self.stage
                .setTransform(CATransform3D::new_scale(scene.scale, scene.scale, 1.0).concat(turn_and_move));
            self.stage.setOpacity(scene.lines as f32);
            // `ghost` lies inside `stage`, whose opacity it already gets
            self.ghost.setOpacity((scene.panel / scene.lines.max(0.01)).min(1.0) as f32);

            // he is loose in the air, or still holding on to the sinking edge
            let grip = ((w - 2.0 * PAD) / 2.0 + EDGE, (h - 2.0 * PAD) * (GRIP_HEIGHT - 0.5));
            let hand = if sinking { scene.carry(grip) } else { grip };
            let at = NSPoint::new(w / 2.0 + hand.0 + scene.man.0, h / 2.0 + hand.1 + scene.man.1);
            self.man.setPosition(at);
            self.man.setTransform(turned(self.swing.angle * (-3.0 * t).exp() + scene.spin));
            self.man.setOpacity(scene.man_opacity as f32);
            self.show_picture(picture);

            self.sea.setOpacity(scene.sea as f32);
            if sinking {
                set_path(&self.sea, &farewell::waves(PAD - 70.0, w - PAD + 70.0, water, t))
            }
        });
        self.picture = picture;
        false
    }

    /// Hide, and put every layer back for the next window.
    fn end_farewell(&mut self) {
        self.farewell = None;
        self.win.orderOut(None);
        (self.shown, self.drawn) = (1.0, 1.0);
        still(|| {
            self.stage.setTransform(turned(0.0));
            self.stage.setOpacity(1.0);
            self.ghost.setOpacity(0.0);
            self.sea.setOpacity(0.0);
            self.man.setOpacity(1.0);
            self.show_picture(0);
            self.clip_to(rect(0.0, 0.0, self.frame.size.width, self.frame.size.height), false);
            self.set_line_opacity(1.0)
        });
        self.picture = 0;
    }

    fn clip_to(&self, area: NSRect, on: bool) {
        self.clip.setFrame(area);
        self.clip.setBounds(area);
        self.clip.setMasksToBounds(on)
    }
}

fn turned(angle: f64) -> CATransform3D {
    CATransform3D::new_rotation(angle, 0.0, 0.0, 1.0)
}

/// How far to aim ahead; test builds can try other values.
fn lead() -> f64 {
    #[cfg(feature = "snapshot")]
    if let Some(v) = std::env::var("LEAD").ok().and_then(|v| v.parse().ok()) {
        return v;
    }
    LEAD
}
