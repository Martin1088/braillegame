//! The player's settings and where they are stored.

mod settings;
mod store;

pub use settings::{CellStyle, Language, Level, Settings};
pub use store::{load, save, settings_path};
