use std::io::{self, BufRead, Write};

use super::pool::{pick, show};
use super::question::{write_question, Answer, Question};
use super::round::{self, QUESTIONS};
use crate::config::{Level, Settings};
use crate::terminal::Console;
use crate::text::text;

/// Quiz: numbers and words, in turn to read and to write.
pub fn play<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings: &Settings,
) -> io::Result<()> {
    let text = text(settings.language);
    let Some(topic) = console.choose(text.quiz_title, &text.quiz_topics, text.choose)? else {
        return Ok(());
    };
    let items = match topic {
        0 => pick(numbers(settings.level), QUESTIONS),
        1 => pick(words(text.words, settings.level), QUESTIONS),
        2 => pick(words(text.animals, settings.level), QUESTIONS),
        _ => mixed(settings),
    };
    let questions = items
        .iter()
        .enumerate()
        .map(|(index, item)| match index % 2 {
            0 => read_question(settings, item),
            _ => write_question(settings, item, (text.write_prompt)(item)),
        })
        .collect();
    round::play(console, settings, text.quiz_intro, questions)?;
    Ok(())
}

fn read_question(settings: &Settings, item: &str) -> Question {
    let text = text(settings.language);
    let braille = show(item, settings.cell_style);
    Question {
        name: item.to_string(),
        prompt: (text.read_prompt)(&braille),
        hint: item.chars().take(1).map(text.hint_starts).collect(),
        solution: format!("{item}: {braille}"),
        answer: Answer::Text(item.to_string()),
    }
}

/// One, two or three digits, depending on the level.
fn numbers(level: Level) -> Vec<String> {
    let range = match level {
        Level::Easy => 0..=9,
        Level::Medium => 10..=99,
        Level::Advanced => 100..=999,
    };
    range.map(|number: u32| number.to_string()).collect()
}

/// The words that fit the level. Umlauts and ß come only at the last one.
fn words(all: &[&str], level: Level) -> Vec<String> {
    let longest = match level {
        Level::Easy => 4,
        Level::Medium => 6,
        Level::Advanced => usize::MAX,
    };
    all.iter()
        .filter(|word| level == Level::Advanced || word.is_ascii())
        .filter(|word| word.chars().count() <= longest)
        .map(|word| word.to_string())
        .collect()
}

/// About the same number of items from every topic.
fn mixed(settings: &Settings) -> Vec<String> {
    let text = text(settings.language);
    let each = QUESTIONS.div_ceil(3);
    let topics = [
        numbers(settings.level),
        words(text.words, settings.level),
        words(text.animals, settings.level),
    ];
    let items = topics.into_iter().flat_map(|topic| pick(topic, each));
    pick(items.collect(), QUESTIONS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::braille::cells_for;
    use crate::config::{CellStyle, Language};
    use std::collections::HashSet;

    #[test]
    fn every_level_has_enough_playable_words() {
        for language in [Language::German, Language::English] {
            let text = text(language);
            for list in [text.words, text.animals] {
                assert_eq!(list.iter().collect::<HashSet<_>>().len(), list.len());
                assert!(list.iter().all(|word| cells_for(word).is_some()));
                for level in [Level::Easy, Level::Medium, Level::Advanced] {
                    assert!(words(list, level).len() >= QUESTIONS);
                }
            }
        }
    }

    #[test]
    fn questions_can_be_read_and_written() {
        let settings = Settings {
            language: Language::English,
            cell_style: CellStyle::Unicode,
            level: Level::Medium,
        };
        let read = read_question(&settings, "42");
        assert_eq!(read.prompt, "Read: ⠼⠙⠃");
        assert_eq!(read.hint, "Starts with digit 4");
        let write = write_question(&settings, "dog", "Write: dog".into());
        assert_eq!(write.hint, "3 cells, the first is 1-4-5");
        assert_eq!(write.solution, "dog: 1-4-5 1-3-5 1-2-4-5  ⠙⠕⠛");
    }
}
