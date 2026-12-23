//! The ship's voyage along the processor line. Plain arithmetic; the widget does the drawing.

/// Ship speed: full up to 60 % load, then slowing to a crawl at 100 %.
pub fn pace(load: f64) -> f64 {
    if load <= 0.6 {
        1.6
    } else {
        (1.6 - (load - 0.6) / 0.4 * 1.45).max(0.15)
    }
}

/// Ship position on a back-and-forth trip: (x, sailing right?).
pub fn sail(distance: f64, width: f64) -> (f64, bool) {
    let w = width.max(1.0);
    let d = distance.rem_euclid(2.0 * w);
    if d < w {
        (d, true)
    } else {
        (2.0 * w - d, false)
    }
}

/// Value of the drawn curve at `t` (0 = left end, 1 = right end) between readings.
pub fn on_line(h: &[f64], t: f64) -> f64 {
    let p = t.clamp(0.0, 1.0) * (h.len() - 1) as f64;
    let i = (p as usize).min(h.len() - 2);
    let f = p - i as f64;
    h[i] + (h[i + 1] - h[i]) * f * f * (3.0 - 2.0 * f)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ship_slows_when_overloaded() {
        assert!(pace(0.1) == pace(0.6) && pace(0.8) < pace(0.6) && pace(1.0) > 0.0 && pace(1.0) < 0.2)
    }

    #[test]
    fn ship_turns_round() {
        assert_eq!(sail(30.0, 100.0), (30.0, true));
        assert_eq!(sail(130.0, 100.0), (70.0, false));
        assert_eq!(sail(200.0, 100.0), (0.0, true))
    }

    #[test]
    fn ship_stays_on_the_line() {
        let h = [0.0, 1.0, 0.5];
        assert_eq!(
            (on_line(&h, 0.0), on_line(&h, 0.25), on_line(&h, 0.5), on_line(&h, 1.0), on_line(&h, 9.0)),
            (0.0, 0.5, 1.0, 0.5, 0.5)
        )
    }
}
