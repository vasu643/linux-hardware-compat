pub mod quirks;
pub mod daemon;

pub use quirks::{OEMQuirk, QuirkAction};
pub use daemon::{QuirksDaemon, SystemInfo};
