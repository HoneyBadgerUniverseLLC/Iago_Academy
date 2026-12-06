//! Iago Academy 5.0 native desktop application.
//!
//! The library half holds everything that is not drawing: the session model, the
//! background search worker and the appearance palette. The binary half is a
//! thin `eframe` wrapper. Keeping them apart means the game logic can be tested
//! without a window, a GPU or a display.

/// Product version, taken from the crate metadata.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod app;
pub mod notation;
pub mod persist;
pub mod session;
pub mod theme;
pub mod worker;
