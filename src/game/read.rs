use std::io::{self, BufRead, Write};

use rand::seq::{IndexedRandom, SliceRandom};

use super::pool::{show, symbols};
use super::round::{Round, QUESTIONS};
use crate::config::{Level, Settings};
use crate::terminal::{Console, Input};
use crate::text::text;

/// Read braille: a cell is shown and the player types the character.
pub fn play<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
) -> io::Result<()> {
    let mut questions = symbols(settings);
    questions.shuffle(&mut rand::rng());
    questions.truncate(QUESTIONS);
    play_questions(console, settings, &questions)
}

enum Outcome {
    Right,
    Missed,
    Quit,
}

fn play_questions<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
    questions: &[char],
) -> io::Result<()> {
    let text = text(settings.language);
    console.say(text.read_intro)?;
    let mut round = Round::start();
    for &symbol in questions {
        match ask(console, settings, symbol)? {
            Outcome::Right => round.right(),
            Outcome::Missed => round.missed(symbol.to_string()),
            Outcome::Quit => break,
        }
    }
    for line in round.summary(text) {
        console.say(&line)?;
    }
    Ok(())
}

fn ask<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
    symbol: char,
) -> io::Result<Outcome> {
    let text = text(settings.language);
    let question = show(symbol, settings.cell_style);
    let solution = format!("{symbol}: {question}");
    let mut tries = if settings.level == Level::Easy { 2 } else { 1 };
    let mut hint = None;
    loop {
        match console.ask(&question)? {
            Input::Repeat => {}
            Input::Hint => {
                // The same hint every time, or repeating it would give the answer away.
                let choices = hint.get_or_insert_with(|| hint_choices(settings, symbol));
                console.say(&(text.hint)(choices))?;
            }
            Input::Skip => {
                console.say(&(text.skipped)(&solution))?;
                return Ok(Outcome::Missed);
            }
            Input::Back => return Ok(Outcome::Quit),
            Input::Text(answer) if answer.chars().count() != 1 => {
                console.say(text.one_character)?;
            }
            Input::Text(answer) if answer.starts_with(symbol) => {
                console.say(text.right)?;
                return Ok(Outcome::Right);
            }
            Input::Text(_) => {
                tries -= 1;
                if tries == 0 {
                    console.say(&(text.wrong)(&solution))?;
                    return Ok(Outcome::Missed);
                }
                console.say(text.try_again)?;
            }
        }
    }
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
    use crate::config::{CellStyle, Language};

    fn play(level: Level, questions: &[char], input: &str) -> String {
        let settings = Settings {
            language: Language::English,
            cell_style: CellStyle::Dots,
            level,
        };
        let mut output = Vec::new();
        let mut console = Console::new(input.as_bytes(), &mut output);
        play_questions(&mut console, &settings, questions).unwrap();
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
