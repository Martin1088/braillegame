use super::pool::show;
use crate::braille::{cells_for, Cell};
use crate::config::{CellStyle, Settings};
use crate::text::{text, Text};

/// One question of any game.
pub struct Question {
    /// Names the question in the list of things to practise.
    pub name: String,
    pub prompt: String,
    pub hint: String,
    pub solution: String,
    pub answer: Answer,
}

/// What the player has to enter.
pub enum Answer {
    Character(char),
    Text(String),
    Cells(Vec<Cell>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Right,
    Wrong,
    /// Not an answer at all, so it costs no try. Says what is expected.
    Invalid(&'static str),
}

impl Answer {
    pub fn check(&self, input: &str, text: &Text) -> Verdict {
        let right = match self {
            Answer::Character(symbol) => {
                if input.chars().count() != 1 {
                    return Verdict::Invalid(text.one_character);
                }
                input.starts_with(*symbol)
            }
            Answer::Text(expected) => {
                if !input.chars().all(char::is_alphanumeric) {
                    return Verdict::Invalid(text.only_text);
                }
                input == expected
            }
            Answer::Cells(expected) => match parse_cells(input, expected.len()) {
                Some(cells) => cells == *expected,
                None => return Verdict::Invalid(text.only_cells),
            },
        };
        if right {
            Verdict::Right
        } else {
            Verdict::Wrong
        }
    }
}

/// Spaces separate cells, unless a single cell is asked for: then `1 2 4`
/// can only mean its dots.
fn parse_cells(input: &str, expected: usize) -> Option<Vec<Cell>> {
    if expected == 1 {
        return Some(vec![input.parse().ok()?]);
    }
    input
        .split_whitespace()
        .map(|cell| cell.parse().ok())
        .collect()
}

/// Asks for the braille of a text. The caller words the prompt.
pub fn write_question(settings: &Settings, name: &str, prompt: String) -> Question {
    let text = text(settings.language);
    let cells = cells_for(name).expect("every playable text has braille");
    let hint = match cells.as_slice() {
        [cell] => {
            let spelled = name.chars().map(text.spell).collect::<String>();
            (text.hint_dots)(&spelled, cell.count())
        }
        _ => (text.hint_cells)(cells.len(), &cells[0].dots()),
    };
    // The answer is given in dots, so the solution always names them.
    let style = match settings.cell_style {
        CellStyle::Unicode => CellStyle::Both,
        style => style,
    };
    Question {
        name: name.to_string(),
        prompt,
        hint,
        solution: format!("{name}: {}", show(name, style)),
        answer: Answer::Cells(cells),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Language;

    fn check(answer: &Answer, input: &str) -> Verdict {
        answer.check(input, text(Language::English))
    }

    #[test]
    fn a_single_cell_may_contain_spaces() {
        let f = Answer::Cells(cells_for("f").unwrap());
        for input in ["124", "1-2-4", "1 2 4", "fdj"] {
            assert_eq!(check(&f, input), Verdict::Right, "{input}");
        }
        assert_eq!(check(&f, "12"), Verdict::Wrong);
        assert!(matches!(check(&f, "hello"), Verdict::Invalid(_)));
    }

    #[test]
    fn spaces_separate_several_cells() {
        let bad = Answer::Cells(cells_for("bad").unwrap());
        assert_eq!(check(&bad, "12 1 145"), Verdict::Right);
        assert_eq!(check(&bad, "fd  f fjk"), Verdict::Right);
        assert_eq!(check(&bad, "12 1"), Verdict::Wrong);
        assert!(matches!(check(&bad, "bad"), Verdict::Invalid(_)));
        let five = Answer::Cells(cells_for("5").unwrap());
        assert_eq!(check(&five, "3456 15"), Verdict::Right);
        assert_eq!(check(&five, "15"), Verdict::Wrong);
    }

    #[test]
    fn stray_keys_are_not_a_wrong_text() {
        let dog = Answer::Text("dog".into());
        assert_eq!(check(&dog, "dog"), Verdict::Right);
        assert_eq!(check(&dog, "cat"), Verdict::Wrong);
        assert!(matches!(check(&dog, "\u{1b}[a"), Verdict::Invalid(_)));
    }
}
