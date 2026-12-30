use rand::seq::SliceRandom;

use crate::braille::{cells_for, Cell, DIGITS, GERMAN_LETTERS, LETTERS};
use crate::config::{CellStyle, Language, Level, Settings};

/// The characters that can come up at the player's level.
pub fn symbols(settings: &Settings) -> Vec<char> {
    let extra = match settings.language {
        Language::German => GERMAN_LETTERS,
        Language::English => "",
    };
    match settings.level {
        Level::Easy => LETTERS.chars().take(10).collect(),
        Level::Medium => LETTERS.chars().collect(),
        Level::Advanced => [LETTERS, extra, DIGITS].concat().chars().collect(),
    }
}

/// Up to `count` different items in random order.
pub fn pick<T>(mut items: Vec<T>, count: usize) -> Vec<T> {
    items.shuffle(&mut rand::rng());
    items.truncate(count);
    items
}

/// The braille for a text, written the way the player prefers.
pub fn show(text: &str, style: CellStyle) -> String {
    let cells = cells_for(text).expect("every playable text has braille");
    let dots = cells
        .iter()
        .map(|cell| cell.dots())
        .collect::<Vec<_>>()
        .join(" ");
    let unicode: String = cells.into_iter().map(Cell::unicode).collect();
    match style {
        CellStyle::Dots => dots,
        CellStyle::Unicode => unicode,
        CellStyle::Both => format!("{dots}  {unicode}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_symbol_can_be_shown() {
        for language in [Language::German, Language::English] {
            for level in [Level::Easy, Level::Medium, Level::Advanced] {
                let settings = Settings {
                    language,
                    cell_style: CellStyle::Both,
                    level,
                };
                let symbols = symbols(&settings);
                assert!(symbols.len() >= 10);
                for symbol in symbols {
                    assert!(!show(&symbol.to_string(), settings.cell_style).is_empty());
                }
            }
        }
        assert_eq!(show("6", CellStyle::Both), "3-4-5-6 1-2-4  ⠼⠋");
    }
}
