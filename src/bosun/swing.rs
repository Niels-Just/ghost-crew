//! The bosun as a pendulum hung from a moving window edge.
//! Angles in radians: 0 hangs straight down, positive swings right.

const LENGTH: f64 = 90.0; // points from hand to middle of the body
const GRAVITY: f64 = 2070.0; // points per second squared
const WIND: f64 = 0.065; // how much he trails while the window keeps moving
const DAMPING: f64 = 1.5; // how soon he settles
const LIMIT: f64 = 2.0; // he never swings further than this
const STRAIN: f64 = 0.75; // beyond this angle his grip starts to slip

pub struct Swing {
    /// Where his hand is, and its smoothed speed.
    at: (f64, f64),
    v: (f64, f64),
    pub angle: f64,
    /// Turning speed, radians per second.
    spin: f64,
    /// How far his grip has slipped, 0 to 1.
    slip: f64,
}

impl Swing {
    pub fn new(at: (f64, f64)) -> Swing {
        Swing { at, v: (0.0, 0.0), angle: 0.0, spin: 0.0, slip: 0.0 }
    }

    /// The hand is now at `p`, `dt` seconds after the last call.
    pub fn step(&mut self, p: (f64, f64), dt: f64) {
        let dt = dt.clamp(0.001, 0.034);
        let ease = 1.0 - (-dt / 0.045).exp();
        let (sin, cos) = self.angle.sin_cos();
        // the change of speed he feels along one axis, smoothed so single jumps of the window do not throw him
        let feel = |now: f64, old: f64, v: &mut f64| {
            let d = (((now - old) / dt).clamp(-1600.0, 1600.0) - *v) * ease;
            *v += d;
            d
        };
        let (dx, dy) = (feel(p.0, self.at.0, &mut self.v.0), feel(p.1, self.at.1, &mut self.v.1));
        self.at = p;
        // the edge is pulled away under his hand; then gravity, wind and friction
        self.spin -= (dx * cos + dy * sin) / LENGTH;
        self.spin -=
            dt * (GRAVITY / LENGTH * sin + WIND * (self.v.0 * cos + self.v.1 * sin) + DAMPING * self.spin);
        self.angle += self.spin * dt;
        if self.angle.abs() > LIMIT {
            self.angle = LIMIT.copysign(self.angle);
            self.spin *= -0.3
        }
        self.slip = (self.slip + dt * if self.angle.abs() > STRAIN { 3.5 } else { -0.45 }).clamp(0.0, 1.0);
    }

    /// 0 = firm grip, 1 = fingertips. Climbing back goes hand over hand, not smoothly.
    pub fn slipped(&self) -> f64 {
        (self.slip + 0.035 * (self.slip * 25.0).sin()).clamp(0.0, 1.0)
    }

    /// Give him a push; `spin` is in radians per second.
    pub fn push(&mut self, spin: f64) {
        self.spin += spin
    }

    /// Scared enough to kick his legs.
    pub fn scared(&self) -> bool {
        self.angle.abs() > 0.4 || self.slip > 0.25
    }

    /// Hanging still again.
    pub fn calm(&self) -> bool {
        self.angle.abs() < 0.015
            && self.spin.abs() < 0.06
            && self.slip == 0.0
            && self.v.0.abs() + self.v.1.abs() < 5.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn drag(s: &mut Swing, x: &mut f64, speed: f64, secs: f64) -> (f64, f64) {
        let (mut lo, mut hi) = (0f64, 0f64);
        for _ in 0..(secs * 60.0) as usize {
            *x += speed / 60.0;
            s.step((*x, 0.0), 1.0 / 60.0);
            lo = lo.min(s.angle);
            hi = hi.max(s.angle)
        }
        (lo, hi)
    }

    #[test]
    fn swings_away_from_the_movement() {
        for d in [-1.0, 1.0] {
            let (mut s, mut x) = (Swing::new((0.0, 0.0)), 0.0);
            drag(&mut s, &mut x, 500.0 * d, 0.8);
            assert!(s.angle * d < -0.4, "{}", s.angle)
        }
    }

    #[test]
    fn hard_pull_slips_then_he_recovers() {
        let (mut s, mut x) = (Swing::new((0.0, 0.0)), 0.0);
        drag(&mut s, &mut x, -900.0, 0.6);
        assert!(s.slip > 0.8 && s.scared());
        let (lo, _) = drag(&mut s, &mut x, 0.0, 1.0);
        assert!(lo < -0.3, "swings back past the middle: {lo}");
        drag(&mut s, &mut x, 0.0, 7.0);
        assert!(s.calm() && !s.scared(), "{} {}", s.angle, s.slip);
    }

    #[test]
    fn gentle_move_keeps_his_grip() {
        let (mut s, mut x) = (Swing::new((0.0, 0.0)), 0.0);
        drag(&mut s, &mut x, 100.0, 1.0);
        assert!(s.slip == 0.0 && s.angle < 0.0)
    }

    #[test]
    fn a_jump_across_the_screen_stays_sane() {
        let mut s = Swing::new((0.0, 0.0));
        for i in 0..600 {
            s.step((if i > 3 { 3000.0 } else { 0.0 }, -900.0), 1.0 / 60.0);
            assert!(s.angle.is_finite() && s.angle.abs() <= LIMIT)
        }
        assert!(s.calm())
    }
}
