use std::io::{self, BufRead, Write};
use std::path::Path;

use super::pool::show;
use crate::config::{self, CellStyle, Language, Level, Settings};
use crate::terminal::Console;
use crate::text::text;

/// Asks for every setting and saves them. `None` when the player backs out.
pub fn run<R: BufRead, W: Write>(
    console: &mut Console<R, W>,
    settings_path: Option<&Path>,
) -> io::Result<Option<Settings>> {
    let languages = [Language::German, Language::English];
    let title = "Sprache / Language";
    let Some(choice) = console.choose(title, &["Deutsch", "English"], "Nummer / Number:")? else {
        return Ok(None);
    };
    let language = languages[choice];
    let text = text(language);

    let styles = [
        (CellStyle::Dots, text.style_dots),
        (CellStyle::Unicode, text.style_unicode),
        (CellStyle::Both, text.style_both),
    ];
    let samples = styles.map(|(style, name)| format!("{name} {}", show("f", style)));
    let options = samples.each_ref().map(String::as_str);
    let Some(choice) = console.choose(text.style_title, &options, text.choose)? else {
        return Ok(None);
    };
    let cell_style = styles[choice].0;

    let levels = [Level::Easy, Level::Medium, Level::Advanced];
    let Some(choice) = console.choose(text.level_title, &text.levels, text.choose)? else {
        return Ok(None);
    };
    let settings = Settings {
        language,
        cell_style,
        level: levels[choice],
    };

    if settings_path.is_none_or(|path| config::save(path, &settings).is_err()) {
        console.say(text.not_saved)?;
    }
    Ok(Some(settings))
}
