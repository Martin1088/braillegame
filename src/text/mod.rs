//! Everything the game says, in each language.

mod english;
mod german;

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
    pub menu: [&'static str; 3],
    pub goodbye: &'static str,
    pub read_intro: &'static str,
    pub one_character: &'static str,
    pub right: &'static str,
    pub try_again: &'static str,
    /// The solution after a wrong answer, then after a skip.
    pub wrong: fn(&str) -> String,
    pub skipped: fn(&str) -> String,
    pub hint: fn(&str) -> String,
    /// Right answers, answered questions and seconds.
    pub score: fn(usize, usize, u64) -> String,
    pub practise: fn(&str) -> String,
}

pub fn text(language: Language) -> &'static Text {
    match language {
        Language::German => &german::TEXT,
        Language::English => &english::TEXT,
    }
}
