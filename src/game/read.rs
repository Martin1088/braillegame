use std::io::{self, BufRead, Write};

use rand::seq::IndexedRandom;

use super::pool::{pick, show, symbols};
use super::question::{Answer, Question};
use super::round::{self, QUESTIONS};
use crate::config::Settings;
use crate::terminal::Console;
use crate::text::text;

/// Read braille: a cell is shown and the player types the character.
pub fn play<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
) -> io::Result<()> {
    play_symbols(console, settings, &pick(symbols(settings), QUESTIONS))
}

fn play_symbols<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
    symbols: &[char],
) -> io::Result<()> {
    let text = text(settings.language);
    let questions = symbols
        .iter()
        .map(|&symbol| {
            let prompt = show(&symbol.to_string(), settings.cell_style);
            Question {
                name: symbol.to_string(),
                hint: (text.hint_choices)(&hint_choices(settings, symbol)),
                solution: format!("{symbol}: {prompt}"),
                prompt,
                answer: Answer::Character(symbol),
            }
        })
        .collect();
    round::play(console, settings, text.read_intro, questions)?;
    Ok(())
}

/// The right character and two others, in alphabetical order.
fn hint_choices(settings: &Settings, symbol: char) -> String {
    let mut others = symbols(settings);
    others.retain(|other| *other != symbol);
    let mut choices: Vec<char> = others
        .choose_multiple(&mut rand::rng(), 2)
        .copied()
        .collect();
    choices.push(symbol);
    choices.sort_unstable();
    choices
        .iter()
        .map(char::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CellStyle, Language, Level};

    fn play(level: Level, questions: &[char], input: &str) -> String {
        let settings = Settings {
            language: Language::English,
            cell_style: CellStyle::Dots,
            level,
        };
        let mut output = Vec::new();
        let mut console = Console::new(input.as_bytes(), &mut output);
        play_symbols(&mut console, &settings, questions).unwrap();
        String::from_utf8(output).unwrap()
    }

    #[test]
    fn counts_right_and_wrong_answers() {
        let output = play(Level::Medium, &['f', 'b'], "F\nx\n");
        assert!(output.contains("Wrong. b: 1-2\n"), "{output}");
        assert!(output.contains("1 of 2 right"), "{output}");
        assert!(output.contains("Keep practising: b\n"), "{output}");
    }

    #[test]
    fn easy_gives_a_second_try() {
        let output = play(Level::Easy, &['f'], "b\nf\n");
        assert!(output.contains("Try again."), "{output}");
        assert!(output.contains("1 of 1 right"), "{output}");
    }

    #[test]
    fn repeats_hints_and_typos_cost_no_try() {
        let output = play(Level::Medium, &['f'], "?\n\nabc\n:h\n:h\nf\n");
        assert!(output.contains("1 of 1 right"), "{output}");
        let hints: Vec<_> = output
            .lines()
            .filter_map(|l| l.split_once("One of these: "))
            .collect();
        assert_eq!(hints.len(), 2);
        assert_eq!(hints[0].1, hints[1].1);
        assert!(hints[0].1.contains('f'));
    }

    #[test]
    fn quitting_scores_only_answered_questions() {
        assert!(play(Level::Medium, &['f', 'b'], "f\n:q\n").contains("1 of 1 right"));
        assert!(!play(Level::Medium, &['f'], ":q\n").contains(" of "));
    }
}
