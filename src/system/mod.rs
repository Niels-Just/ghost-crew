//! What the widget shows about this Mac.

mod power;
mod stats;
mod units;

pub use power::{battery, disk};
pub use stats::Stats;
pub use units::{bytes, rate};
