use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};

use super::question::{Question, Verdict};
use crate::config::{Level, Settings};
use crate::terminal::{Console, Input};
use crate::text::{text, Text};

pub const QUESTIONS: usize = 10;

/// A question the player answered or skipped.
pub struct Answered {
    pub name: String,
    pub right: bool,
    pub time: Duration,
}

enum Outcome {
    Right,
    Missed,
    Quit,
}

/// Asks all questions, says the score and returns the results.
pub fn play<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
    intro: &str,
    questions: Vec<Question>,
) -> io::Result<Vec<Answered>> {
    console.say(intro)?;
    let mut results = Vec::new();
    for question in questions {
        let started = Instant::now();
        let right = match ask(console, settings, &question)? {
            Outcome::Right => true,
            Outcome::Missed => false,
            Outcome::Quit => break,
        };
        let time = started.elapsed();
        results.push(Answered {
            name: question.name,
            right,
            time,
        });
    }
    for line in summary(&results, text(settings.language)) {
        console.say(&line)?;
    }
    Ok(results)
}

fn ask<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
    question: &Question,
) -> io::Result<Outcome> {
    let text = text(settings.language);
    let mut tries = if settings.level == Level::Easy { 2 } else { 1 };
    loop {
        match console.ask(&question.prompt)? {
            Input::Repeat => {}
            Input::Hint => console.say(&question.hint)?,
            Input::Skip => {
                console.say(&(text.skipped)(&question.solution))?;
                return Ok(Outcome::Missed);
            }
            Input::Back => return Ok(Outcome::Quit),
            Input::Text(input) => match question.answer.check(&input, text) {
                Verdict::Right => {
                    console.say(text.right)?;
                    return Ok(Outcome::Right);
                }
                Verdict::Invalid(expected) => console.say(expected)?,
                Verdict::Wrong => {
                    tries -= 1;
                    if tries == 0 {
                        console.say(&(text.wrong)(&question.solution))?;
                        return Ok(Outcome::Missed);
                    }
                    console.say(text.try_again)?;
                }
            },
        }
    }
}

/// Nothing if no question was answered.
fn summary(results: &[Answered], text: &Text) -> Vec<String> {
    if results.is_empty() {
        return Vec::new();
    }
    let missed: Vec<&str> = results
        .iter()
        .filter(|result| !result.right)
        .map(|result| result.name.as_str())
        .collect();
    let time: Duration = results.iter().map(|result| result.time).sum();
    let right = results.len() - missed.len();
    let mut lines = vec![(text.score)(right, results.len(), time.as_secs())];
    if !missed.is_empty() {
        lines.push((text.practise)(&missed.join(", ")));
    }
    lines
}
