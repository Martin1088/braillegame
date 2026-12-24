//! Line-based input and output that screen readers can follow: no colours,
//! no cursor movement and no output while the player is thinking.

mod console;
mod input;

pub use console::Console;
pub use input::Input;
