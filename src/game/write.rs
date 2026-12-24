use std::io::{self, BufRead, Write};

use super::pool::{pick, symbols};
use super::question::write_question;
use super::round::{self, QUESTIONS};
use crate::config::Settings;
use crate::terminal::Console;
use crate::text::text;

/// Write braille: a character is given and the player enters its dots.
pub fn play<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
) -> io::Result<()> {
    let questions = pick(symbols(settings), QUESTIONS)
        .into_iter()
        .map(|symbol| write_question(settings, &symbol.to_string(), symbol.to_string()))
        .collect();
    round::play(
        console,
        settings,
        text(settings.language).write_intro,
        questions,
    )?;
    Ok(())
}
