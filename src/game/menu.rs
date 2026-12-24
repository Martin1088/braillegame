use std::io::{self, BufRead, Write};
use std::path::Path;

use super::{read, setup};
use crate::config;
use crate::terminal::Console;
use crate::text::text;

/// Runs the whole game: the setup on the first start, then the menu.
pub fn run<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings_path: Option<&Path>,
) -> io::Result<()> {
    let mut settings = match settings_path.and_then(config::load) {
        Some(settings) => settings,
        None => match setup::run(console, settings_path)? {
            Some(settings) => settings,
            None => return Ok(()),
        },
    };
    console.say(text(settings.language).welcome)?;
    loop {
        let text = text(settings.language);
        match console.choose(text.menu_title, &text.menu, text.choose)? {
            Some(0) => read::play(console, &settings)?,
            Some(1) => {
                if let Some(changed) = setup::run(console, settings_path)? {
                    settings = changed;
                }
            }
            _ => return console.say(text.goodbye),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(input: &str) -> String {
        let mut output = Vec::new();
        run(&mut Console::new(input.as_bytes(), &mut output), None).unwrap();
        String::from_utf8(output).unwrap()
    }

    #[test]
    fn plays_a_skipped_round_in_german() {
        let skips = ":s\n".repeat(10);
        let output = play(&format!("1\n1\n1\n1\n{skips}3\n"));
        assert!(output.contains("0 von 10 richtig"), "{output}");
        assert!(output.ends_with("Tschüss!\n"), "{output}");
    }

    #[test]
    fn settings_can_switch_to_english() {
        let output = play("1\n1\n1\n2\n2\n1\n1\n3\n");
        assert!(output.ends_with("Goodbye!\n"), "{output}");
    }

    #[test]
    fn stops_when_the_input_ends() {
        for input in ["", "1\n", "1\n1\n1\n", "1\n1\n1\n1\n"] {
            play(input);
        }
    }

    #[test]
    fn output_has_no_control_characters() {
        let output = play("1\n3\n3\n1\n:h\n?\nxx\n:q\n3\n");
        assert!(output.chars().all(|c| c == '\n' || !c.is_control()));
    }
}
