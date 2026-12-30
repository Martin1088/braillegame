mod braille;
mod config;
mod game;
mod terminal;
mod text;

use std::io;

use terminal::Console;

fn main() -> io::Result<()> {
    let mut console = Console::new(io::stdin().lock(), io::stdout());
    game::run(&mut console, config::settings_path().as_deref())
}
