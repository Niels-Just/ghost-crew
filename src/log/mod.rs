//! The Ship's Log: a small activity monitor on the desktop. The processor's last few minutes are the sea, a ship
//! sails along it, and the captain peeps over the top edge.

mod captain;
mod controls;
mod ship;

use crate::app::{every, stop, with};
use crate::mac::{layers::*, rect, string, windows::desktop_level, Id};
use crate::system::{battery, bytes, disk, rate, Stats};
use crate::theme::*;
use captain::{Act, Captain, Head, Pose};
use controls::{Bar, Label, Style};
use objc2::{rc::Retained, MainThreadMarker};
use objc2_app_kit::*;
use objc2_foundation::*;
use objc2_quartz_core::*;

/// Size of the panel; the window is higher, because the captain leans over the panel's top edge.
const WIDTH: f64 = 264.0;
const PANEL: f64 = 328.0;
const HEIGHT: f64 = PANEL + 87.0;
const MARGIN: f64 = 16.0;
/// The sea, inside the panel.
const SEA_WIDTH: f64 = WIDTH - 2.0 * MARGIN;
const SEA_HEIGHT: f64 = 66.0;
const SHIP: f64 = 36.0;
/// Number of readings in the processor line, and of programs in the list.
const HISTORY: usize = 48;
const PROGRAMS: usize = 5;
/// Battery and disk are read once in so many readings.
const SLOW: u32 = 20;
const SAYINGS: [&str; 3] = ["Quiet as a grave.", "The dead are rowing!", "She's going under!"];

pub struct ShipsLog {
    win: Retained<NSWindow>,
    // the captain
    head: Retained<CALayer>,
    hands: Retained<CALayer>,
    head_pictures: Vec<Id>,
    hand_pictures: Vec<Id>,
    captain: Captain,
    pose: Pose,
    /// 0 quiet, 1 working, 2 overloaded.
    mood: usize,
    // the sea and the ship
    sea: Retained<CAShapeLayer>,
    ship: Retained<CALayer>,
    /// Processor load, oldest first.
    history: Vec<f64>,
    load: f64,
    /// Distance sailed, and the smoothed height of the deck.
    sailed: f64,
    deck: f64,
    clock: f64,
    sailing: Option<Retained<NSTimer>>,
    // the readings
    texts: Texts,
    memory_bar: Bar,
    disk_bar: Bar,
    readings: u32,
}

/// The labels that change.
struct Texts {
    saying: Label,
    battery: Label,
    processor: Label,
    memory: Label,
    disk: Label,
    network: Label,
    /// Name, processor and memory of each program.
    programs: Vec<[Label; 3]>,
}

impl ShipsLog {
    pub fn new(mtm: MainThreadMarker, assets: &str) -> ShipsLog {
        let (win, root) = place_window(mtm);
        draw_panel(&root);

        let head_pictures: Vec<Id> = ["calm", "busy", "storm", "closed", "left", "right"]
            .iter()
            .map(|n| image(assets, &format!("head_{n}")))
            .collect();
        let hand_pictures: Vec<Id> = (0..3).map(|i| image(assets, &format!("hands_{i}"))).collect();
        // his head shows only above the panel's edge; his hands lie over it
        let (edge, bottom) = (PANEL - 1.5, PANEL - 22.0);
        let sky = add_layer(&root, rect(0.0, edge, WIDTH, HEIGHT - edge));
        sky.setMasksToBounds(true);
        let head = add_picture(&sky, &head_pictures[0], rect(8.0, bottom - edge, 124.0, 108.5));
        let hands = add_picture(&root, &hand_pictures[0], rect(8.0, bottom, 124.0, 108.5));

        let water = add_layer(&root, rect(MARGIN, PANEL - 148.0, SEA_WIDTH, SEA_HEIGHT));
        water.setMasksToBounds(true);
        water.setCornerRadius(6.0);
        let ship = add_picture(&water, &image(assets, "ship"), rect(0.0, 0.0, SHIP, SHIP));
        ship.setAnchorPoint(NSPoint::new(0.5, 0.08)); // just above the keel, so that she lies in the water
        let sea = add_line(&water, LIGHT, 1.0, 1.5);
        sea.setFillColor(Some(&color(DEEP, 0.45).CGColor()));

        let half = (SEA_WIDTH - 20.0) / 2.0;
        let bar = |x: f64| Bar::new(&root, rect(x, PANEL - 177.0, half, 3.0));
        ShipsLog {
            texts: Texts::new(&root, half),
            memory_bar: bar(MARGIN),
            disk_bar: bar(WIDTH - MARGIN - half),
            win,
            head,
            hands,
            head_pictures,
            hand_pictures,
            captain: Captain::new(std::process::id()),
            pose: Act::Rest.pose(0.0, Head::Calm),
            mood: 0,
            sea,
            ship,
            history: vec![],
            load: 0.0,
            sailed: SEA_WIDTH * 0.6,
            deck: 0.0,
            clock: 0.0,
            sailing: None,
            readings: 0,
        }
    }

    pub fn show(&self) {
        self.win.orderFrontRegardless()
    }

    /// Can any of it be seen? At the start macOS does not know yet.
    pub fn visible(&self) -> bool {
        self.readings < 3 || self.win.occlusionState().contains(NSWindowOcclusionState::Visible)
    }

    /// Show new readings; called every few seconds.
    pub fn update(&mut self, stats: &mut Stats, load: f64) {
        if self.sailing.is_none() {
            self.sailing = Some(every(1.0 / FPS, 0.03, || {
                with(|a| {
                    if let Some(l) = a.log.as_mut() {
                        l.step(1.0 / FPS)
                    }
                })
            }))
        }
        self.load = load;
        if self.history.is_empty() {
            self.history = vec![load; HISTORY]
        } else {
            self.history.remove(0);
            self.history.push(load)
        }
        let first = self.readings == 0;
        let slow = self.readings.is_multiple_of(SLOW).then(|| (disk(), battery()));
        self.readings += 1;
        let (memory, network, programs) = (stats.memory(), stats.network(), stats.busiest(PROGRAMS));
        let mood = self.judge_mood();

        let t = &self.texts;
        still(|| {
            self.draw_sea();
            if first || mood != self.mood {
                t.saying.set(SAYINGS[mood])
            }
            t.processor.set(format!("{:.0}%", load * 100.0));
            t.memory.set(format!("{:.1} GB", memory / 1_073_741_824.0));
            self.memory_bar.set(memory / Stats::physical());
            t.network.set(format!("Down {}     Up {}", rate(network.0), rate(network.1)));
            if let Some((disk, battery)) = slow {
                t.disk.set(format!("{:.0}%", disk * 100.0));
                self.disk_bar.set(disk);
                if let Some((charge, plugged_in)) = battery {
                    let word = if plugged_in { "Charging" } else { "Battery" };
                    t.battery.set(format!("{word} {:.0}%", charge * 100.0))
                }
            }
            for (i, [name, cpu, memory]) in t.programs.iter().enumerate() {
                let Some(p) = programs.get(i) else {
                    for label in [name, cpu, memory] {
                        label.set("")
                    }
                    continue;
                };
                name.set(&*p.name);
                cpu.set(format!("{:.0}%", p.cpu * 100.0));
                memory.set(if p.mem > 0.0 { bytes(p.mem) } else { "–".into() });
            }
        });
        self.mood = mood;
    }

    /// His mood follows the last few readings. Calming down needs a clear margin, or he would flicker between faces.
    fn judge_mood(&self) -> usize {
        let load = self.history.iter().rev().take(3).sum::<f64>() / 3.0;
        let mood = match load {
            ..=0.4 => 0,
            ..=0.8 => 1,
            _ => 2,
        };
        if mood < self.mood && load > [0.0, 0.35, 0.72][self.mood] {
            self.mood
        } else {
            mood
        }
    }

    /// One step of the captain and the ship.
    fn step(&mut self, dt: f64) {
        if !self.visible() {
            return stop(&mut self.sailing); // the next update starts it again
        }
        let pose = self.captain.step(dt, self.mood);
        self.strike(pose);
        self.sail(dt)
    }

    /// Put the captain in a pose.
    fn strike(&mut self, pose: Pose) {
        let old = std::mem::replace(&mut self.pose, pose);
        if pose == old {
            return;
        }
        still(|| {
            if pose.head != old.head {
                set_picture(&self.head, &self.head_pictures[pose.head as usize])
            }
            if pose.hands != old.hands {
                set_picture(&self.hands, &self.hand_pictures[pose.hands])
            }
            let tilt = CATransform3D::new_rotation(pose.tilt, 0.0, 0.0, 1.0);
            self.head.setTransform(tilt.concat(CATransform3D::new_translation(0.0, -pose.sink, 0.0)));
        })
    }

    /// The ship follows the processor line back and forth: brisk at normal load, labouring when overloaded.
    fn sail(&mut self, dt: f64) {
        if self.history.len() < HISTORY {
            return;
        }
        self.clock += dt;
        self.sailed += dt * 9.0 * ship::pace(self.load);
        let (x, to_the_right) = ship::sail(self.sailed, SEA_WIDTH - 32.0);
        let x = x + 16.0;
        let water = |x: f64| water_level(ship::on_line(&self.history, x / SEA_WIDTH));
        let follow = if self.deck == 0.0 { 1.0 } else { 0.2 };
        self.deck += (water(x) - self.deck) * follow;
        let slope = ((water(x + 8.0) - water(x - 8.0)) / 16.0).atan().clamp(-0.45, 0.45);
        let bob = (self.clock * 2.4).sin() * (0.7 + self.load);
        let roll = (self.clock * 1.7).sin() * 0.05;
        still(|| {
            self.ship.setPosition(NSPoint::new(x, self.deck + 0.5 + bob));
            let facing = CATransform3D::new_scale(if to_the_right { 1.0 } else { -1.0 }, 1.0, 1.0);
            self.ship.setTransform(facing.concat(CATransform3D::new_rotation(slope + roll, 0.0, 0.0, 1.0)))
        })
    }

    /// Draw the processor line as a smooth surface with water below it.
    fn draw_sea(&self) {
        let step = SEA_WIDTH / (HISTORY - 1) as f64;
        let over = 4.0; // drawn past the edges, so that the outline itself stays out of sight
        let path = NSBezierPath::bezierPath();
        let mut last = NSPoint::new(-over, water_level(self.history[0]));
        path.moveToPoint(NSPoint::new(-over, -over));
        path.lineToPoint(last);
        for (i, load) in self.history.iter().enumerate() {
            let x = i as f64 * step + if i == HISTORY - 1 { over } else { 0.0 };
            let next = NSPoint::new(x, water_level(*load));
            let middle = (last.x + next.x) / 2.0;
            let (a, b) = (NSPoint::new(middle, last.y), NSPoint::new(middle, next.y));
            path.curveToPoint_controlPoint1_controlPoint2(next, a, b);
            last = next
        }
        path.lineToPoint(NSPoint::new(SEA_WIDTH + over, -over));
        path.closePath();
        set_path(&self.sea, &path)
    }
}

/// Height of the processor line for a load of 0 to 1; low enough that the ship always fits.
fn water_level(load: f64) -> f64 {
    9.0 + load * 22.0
}

/// The widget's window: top left at first, afterwards wherever it was dragged to.
fn place_window(mtm: MainThreadMarker) -> (Retained<NSWindow>, Retained<CALayer>) {
    let screen = NSScreen::mainScreen(mtm).map_or(rect(0.0, 0.0, 1280.0, 800.0), |s| s.visibleFrame());
    let top = screen.origin.y + screen.size.height;
    let (win, root) =
        window(mtm, rect(screen.origin.x + 20.0, top - HEIGHT - 10.0, WIDTH, HEIGHT), desktop_level());
    win.setMovableByWindowBackground(true);
    win.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    win.setFrameAutosaveName(&string("ShipsLogSlim"));
    let f = win.frame(); // keep the remembered place, but not the size of an older version
    win.setFrame_display(rect(f.origin.x, f.origin.y + f.size.height - HEIGHT, WIDTH, HEIGHT), false);
    (win, root)
}

fn draw_panel(root: &CALayer) {
    let panel = add_layer(root, rect(1.0, 1.0, WIDTH - 2.0, PANEL - 2.0));
    panel.setCornerRadius(RADIUS);
    panel.setBackgroundColor(Some(&color(NIGHT, 0.86).CGColor()));
    panel.setBorderColor(Some(&color(BLUE, 0.6).CGColor()));
    panel.setBorderWidth(1.0);
    let edge = rect(1.5, 1.5, WIDTH - 3.0, PANEL - 3.0);
    set_path(&add_line(root, LIGHT, 0.9, 1.5), &corner_strokes(edge, RADIUS - 0.5, 8.0));
}

impl Texts {
    /// Lay out all text. `down` is the distance from the panel's top to the bottom of a line.
    fn new(root: &CALayer, half: f64) -> Texts {
        let label = |x: f64, down: f64, width: f64, style: Style| {
            Label::new(root, rect(x, PANEL - down, width, style.size * 1.35), style)
        };
        let plain = Style { size: 11.0, color: SOFT, bold: false, right: false };
        let strong = Style { color: TEXT, bold: true, right: true, ..plain };
        let small = Style { size: 10.0, right: true, ..plain };
        let end = WIDTH - MARGIN;
        let right = end - half;

        // headings, which never change
        label(MARGIN, 40.0, 110.0, Style { size: 14.0, right: false, ..strong }).set("Ship's Log");
        label(MARGIN, 80.0, 70.0, plain).set("Processor");
        label(MARGIN, 170.0, 60.0, plain).set("Memory");
        label(right, 170.0, 50.0, plain).set("Disk");
        label(MARGIN, 223.0, 120.0, Style { size: 12.0, color: LIGHT, bold: true, right: false })
            .set("Restless souls");
        label(end - 110.0, 222.0, 46.0, small).set("CPU");
        label(end - 60.0, 222.0, 60.0, small).set("Memory");

        let programs = (0..PROGRAMS).map(|i| {
            let down = 242.0 + 18.0 * i as f64;
            [
                label(MARGIN, down, 118.0, Style { color: TEXT, ..plain }),
                label(end - 110.0, down, 46.0, strong),
                label(end - 60.0, down, 60.0, Style { right: true, ..plain }),
            ]
        });
        Texts {
            saying: label(MARGIN, 56.0, SEA_WIDTH, plain),
            battery: label(end - 84.0, 39.0, 84.0, Style { right: true, ..plain }),
            processor: label(end - 60.0, 81.0, 60.0, Style { size: 14.0, ..strong }),
            memory: label(66.0, 170.0, half - 50.0, strong),
            disk: label(end - 50.0, 170.0, 50.0, strong),
            network: label(MARGIN, 198.0, SEA_WIDTH, plain),
            programs: programs.collect(),
        }
    }
}

/// Development only: made-up readings and a fixed programme of acts, for the film in the README.
#[cfg(feature = "snapshot")]
impl ShipsLog {
    pub fn window(&self) -> &NSWindow {
        &self.win
    }

    pub fn rehearse(&mut self, fps: f64, mut show: impl FnMut(&NSWindow)) {
        let crew = [
            ("Bosun", "12%", "84 MB"),
            ("Cannoneer", "7%", "210 MB"),
            ("Ship's cook", "4%", "96 MB"),
            ("Lookout", "2%", "31 MB"),
            ("Stowaway", "1%", "8 MB"),
        ];
        let t = &self.texts;
        for ([name, cpu, memory], who) in t.programs.iter().zip(crew) {
            name.set(who.0);
            cpu.set(who.1);
            memory.set(who.2);
        }
        t.saying.set(SAYINGS[0]);
        t.processor.set("24%");
        t.memory.set("6.4 GB");
        t.disk.set("52%");
        t.battery.set("Battery 88%");
        t.network.set("Down 120 KB/s     Up 14 KB/s");
        self.memory_bar.set(0.4);
        self.disk_bar.set(0.52);
        let swell = |i: f64| 0.28 + 0.16 * (i * 0.33).sin() + 0.08 * (i * 0.9).sin();
        self.history = (0..HISTORY).map(|i| swell(i as f64)).collect();
        (self.load, self.sailed) = (0.24, 20.0);
        self.draw_sea();
        let programme = [
            (Act::Rest, 0.8),
            (Act::Blink, 0.2),
            (Act::Rest, 0.6),
            (Act::Duck, 3.6),
            (Act::Rest, 0.8),
            (Act::Look, 3.4),
            (Act::Rest, 0.4),
            (Act::Drum, 2.4),
            (Act::Rest, 0.5),
        ];
        for (act, secs) in programme {
            for frame in 0..(secs * fps) as usize {
                self.sail(1.0 / fps);
                self.strike(act.pose(frame as f64 / fps, Head::Calm));
                show(&self.win)
            }
        }
    }
}
