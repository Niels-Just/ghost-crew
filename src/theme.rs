//! The look shared by the frame and the widget: one ink-blue palette and a few measurements.

pub const NIGHT: u32 = 0x0b0e1a; // background
pub const DEEP: u32 = 0x1f56aa; // water
pub const BLUE: u32 = 0x2a63bd; // lines
pub const LIGHT: u32 = 0x6ea6ea; // highlights
pub const TEXT: u32 = 0xb9d4f3;
pub const SOFT: u32 = 0x6d8fbd; // quieter text
pub const BAR: u32 = 0x4a88d8;
pub const BAR_EMPTY: u32 = 0x18294a;
pub const WARNING: u32 = 0xffb454;

/// Corner radius of an iTerm2 window; the widget uses the same.
pub const RADIUS: f64 = 16.0;
/// Steps per second for everything that moves slowly: his idle sway, the captain and the ship.
pub const FPS: f64 = 15.0;
