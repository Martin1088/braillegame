use std::io::{self, BufRead, Write};
use std::time::Duration;

use super::pool::{pick, symbols};
use super::question::{Answer, Question};
use super::round::{self, Answered, QUESTIONS};
use crate::config::Settings;
use crate::terminal::Console;
use crate::text::{text, Text};

/// Letter Chasing: a letter is announced and the player types it quickly.
pub fn play<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
) -> io::Result<()> {
    let text = text(settings.language);
    let questions = pick(symbols(settings), QUESTIONS)
        .into_iter()
        .map(|symbol| Question {
            name: symbol.to_string(),
            prompt: symbol.to_string(),
            hint: (text.spell)(symbol),
            solution: (text.spell)(symbol),
            answer: Answer::Character(symbol),
        })
        .collect();
    let results = round::play(console, settings, text.chase_intro, questions)?;
    if let Some(line) = speed(&results, text) {
        console.say(&line)?;
    }
    Ok(())
}

/// How fast the right answers were. One alone has no slowest.
fn speed(results: &[Answered], text: &Text) -> Option<String> {
    let right: Vec<&Answered> = results.iter().filter(|result| result.right).collect();
    if right.len() < 2 {
        return None;
    }
    let total: Duration = right.iter().map(|result| result.time).sum();
    let average = total.as_secs_f64() / right.len() as f64;
    let slowest = right.iter().max_by_key(|result| result.time)?;
    Some((text.speed)(
        average,
        &slowest.name,
        slowest.time.as_secs_f64(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Language;

    fn answered(name: &str, right: bool, millis: u64) -> Answered {
        Answered {
            name: name.into(),
            right,
            time: Duration::from_millis(millis),
        }
    }

    #[test]
    fn speed_counts_only_right_answers() {
        let results = [
            answered("a", true, 1000),
            answered("b", false, 9000),
            answered("c", true, 2000),
        ];
        let german = speed(&results, text(Language::German)).unwrap();
        assert_eq!(german, "Im Schnitt 1,5 Sekunden, am längsten bei c: 2,0");
        let english = speed(&results, text(Language::English)).unwrap();
        assert_eq!(english, "Average 1.5 seconds, slowest was c: 2.0");
        assert!(speed(&results[..2], text(Language::English)).is_none());
    }
}
