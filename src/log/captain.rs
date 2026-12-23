//! Small things the captain does now and then, so that he seems alive without being a distraction.
//! Times in seconds, distances in points, angles in radians.

/// His faces, in the order in which the widget loads their pictures.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Head {
    Calm,
    Busy,
    Storm,
    Closed,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Rest,
    Blink,
    Look,
    Duck,
    Doze,
    Drum,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    pub head: Head,
    /// 0 rests; 1 and 2 have different fingers raised.
    pub hands: usize,
    /// How far he has sunk behind the panel.
    pub sink: f64,
    pub tilt: f64,
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Act {
    pub fn length(self) -> f64 {
        match self {
            Act::Rest => 0.0,
            Act::Blink => 0.2,
            Act::Look => 3.4,
            Act::Duck => 3.6,
            Act::Doze => 5.2,
            Act::Drum => 2.4,
        }
    }

    /// His pose `t` seconds into the act; `face` is what he wears otherwise.
    pub fn pose(self, t: f64, face: Head) -> Pose {
        let mut p = Pose { head: face, hands: 0, sink: 0.0, tilt: 0.0 };
        match self {
            Act::Rest => {}
            Act::Blink => p.head = Head::Closed,
            Act::Look => {
                p.head = match t {
                    ..1.4 => Head::Left,
                    ..1.6 => Head::Closed,
                    ..3.1 => Head::Right,
                    _ => Head::Closed,
                }
            }
            // down behind the panel, a careful peep, then up with a start
            Act::Duck => {
                p.sink = match t {
                    ..1.3 => HIDDEN * ease(t / 0.5),
                    ..2.7 => HIDDEN - (HIDDEN - PEEP) * ease((t - 1.3) / 0.6),
                    _ => {
                        let bounce = (std::f64::consts::PI * ((t - 2.88) / 0.5).clamp(0.0, 1.0)).sin();
                        PEEP * (1.0 - ease((t - 2.7) / 0.18)) - 5.0 * bounce
                    }
                };
                if t > 0.5 {
                    p.head = match t {
                        ..2.0 => Head::Busy,
                        ..2.35 => Head::Left,
                        ..2.7 => Head::Right,
                        _ => Head::Storm,
                    }
                }
            }
            // nods off, sinks, jerks awake
            Act::Doze => {
                if t < 3.8 {
                    p.head = Head::Closed;
                    p.sink = 13.0 * ease(t / 3.4) + (t * 3.0).sin() * 0.8;
                    p.tilt = -0.15 * ease(t / 3.4)
                } else {
                    p.head = Head::Storm;
                    p.sink = -4.0 * (1.0 - ease((t - 3.8) / 0.5))
                }
            }
            Act::Drum => p.hands = if t < 2.2 { 1 + (t * 6.0) as usize % 2 } else { 0 },
        }
        p
    }
}

/// How far he sinks to be out of sight, and to show only his eyes.
const HIDDEN: f64 = 86.0;
const PEEP: f64 = 18.0;

/// Decides what comes next: a blink every few seconds, something bigger a few times a minute.
pub struct Captain {
    act: Act,
    /// Time since the act began.
    t: f64,
    /// Time until the next blink, and until the next bigger act.
    wait: f64,
    big: f64,
    seed: u32,
}

impl Captain {
    pub fn new(seed: u32) -> Captain {
        Captain { act: Act::Rest, t: 0.0, wait: 3.0, big: 9.0, seed: seed | 1 }
    }

    /// A random number from 0 to 1 (xorshift; good enough for a pirate).
    fn chance(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f64 / u32::MAX as f64
    }

    /// One of the bigger acts; he does not hide or sleep while there is work.
    fn big_act(&mut self, mood: usize) -> Act {
        match (mood, self.chance()) {
            (1, ..0.5) => Act::Look,
            (1, _) => Act::Drum,
            (_, ..0.3) => Act::Look,
            (_, ..0.55) => Act::Duck,
            (_, ..0.8) => Act::Doze,
            _ => Act::Drum,
        }
    }

    /// `mood`: 0 quiet, 1 working, 2 overloaded.
    pub fn step(&mut self, dt: f64, mood: usize) -> Pose {
        let face = [Head::Calm, Head::Busy, Head::Storm][mood.min(2)];
        self.t += dt;
        self.wait -= dt;
        self.big -= dt;
        if self.act != Act::Rest && self.t >= self.act.length() {
            self.act = Act::Rest;
            self.wait = 2.5 + 4.0 * self.chance()
        }
        if mood == 2 {
            self.act = Act::Rest;
            return Pose { tilt: (self.t * 40.0).sin() * 0.03, ..Act::Rest.pose(0.0, face) };
        } // too scared for games
        if self.act == Act::Rest {
            let next = if self.big <= 0.0 {
                self.big = 14.0 + 16.0 * self.chance();
                self.big_act(mood)
            } else if self.wait <= 0.0 {
                Act::Blink
            } else {
                Act::Rest
            };
            if next != Act::Rest {
                self.act = next;
                self.t = 0.0
            }
        }
        self.act.pose(self.t, face)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acts_begin_and_end_near_rest() {
        for a in [Act::Blink, Act::Look, Act::Duck, Act::Doze, Act::Drum] {
            for t in [0.0, a.length() - 0.001] {
                let p = a.pose(t, Head::Calm);
                assert!(p.sink.abs() < 1.0 && p.tilt.abs() < 0.03, "{a:?} at {t}: {p:?}")
            }
        }
    }

    #[test]
    fn does_everything_but_mostly_rests() {
        let mut c = Captain::new(7);
        let (mut seen, mut rest) = (std::collections::HashSet::new(), 0);
        for _ in 0..15 * 900 {
            c.step(1.0 / 15.0, 0);
            seen.insert(format!("{:?}", c.act));
            rest += (c.act == Act::Rest) as u32
        }
        assert_eq!(seen.len(), 6);
        assert!(rest > 15 * 900 * 7 / 10, "{rest}");
    }

    #[test]
    fn no_games_when_overloaded() {
        let mut c = Captain::new(3);
        for _ in 0..3000 {
            let p = c.step(1.0 / 15.0, 2);
            assert!(p.head == Head::Storm && p.sink == 0.0)
        }
    }
}
