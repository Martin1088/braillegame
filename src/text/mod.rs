//! Everything the game says, in each language.

mod english;
mod german;
mod spelling;

use crate::config::Language;

/// Fixed texts are fields; texts with values are functions.
pub struct Text {
    pub welcome: &'static str,
    pub choose: &'static str,
    pub level_title: &'static str,
    pub levels: [&'static str; 3],
    pub style_title: &'static str,
    pub style_dots: &'static str,
    pub style_unicode: &'static str,
    pub style_both: &'static str,
    pub not_saved: &'static str,
    pub menu_title: &'static str,
    pub menu: [&'static str; 6],
    pub goodbye: &'static str,
    pub read_intro: &'static str,
    pub write_intro: &'static str,
    pub chase_intro: &'static str,
    pub quiz_title: &'static str,
    pub quiz_topics: [&'static str; 4],
    pub quiz_intro: &'static str,
    /// Tell the two kinds of quiz questions apart. On a braille display a
    /// word and its Unicode braille look the same.
    pub read_prompt: fn(&str) -> String,
    pub write_prompt: fn(&str) -> String,
    pub one_character: &'static str,
    pub only_text: &'static str,
    pub only_cells: &'static str,
    pub right: &'static str,
    pub try_again: &'static str,
    /// The solution after a wrong answer, then after a skip.
    pub wrong: fn(&str) -> String,
    pub skipped: fn(&str) -> String,
    pub hint_choices: fn(&str) -> String,
    pub hint_starts: fn(char) -> String,
    pub hint_dots: fn(&str, usize) -> String,
    /// The number of cells and the dots of the first one.
    pub hint_cells: fn(usize, &str) -> String,
    /// Tells apart letters that sound alike, for example `b as in bravo`.
    pub spell: fn(char) -> String,
    /// Right answers, answered questions and seconds.
    pub score: fn(usize, usize, u64) -> String,
    pub practise: fn(&str) -> String,
    /// The average seconds, then the slowest character and its seconds.
    pub speed: fn(f64, &str, f64) -> String,
    /// Quiz words, all lowercase.
    pub words: &'static [&'static str],
    pub animals: &'static [&'static str],
}

pub fn text(language: Language) -> &'static Text {
    match language {
        Language::German => &german::TEXT,
        Language::English => &english::TEXT,
    }
}
