use std::path::{Path, PathBuf};
use std::{env, fs, io};

use super::{CellStyle, Language, Level, Settings};

/// `$XDG_CONFIG_HOME/braillegame/settings.txt`, or the same under `~/.config`.
pub fn settings_path() -> Option<PathBuf> {
    let dir = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = dir("XDG_CONFIG_HOME").or_else(|| Some(dir("HOME")?.join(".config")))?;
    Some(base.join("braillegame").join("settings.txt"))
}

/// `None` when the file is missing or incomplete, so the setup runs again.
pub fn load(path: &Path) -> Option<Settings> {
    parse(&fs::read_to_string(path).ok()?)
}

pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, format(settings))
}

fn parse(content: &str) -> Option<Settings> {
    let value = |key: &str| {
        content
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(name, _)| name.trim() == key)
            .map(|(_, value)| value.trim())
    };
    Some(Settings {
        language: match value("language")? {
            "de" => Language::German,
            "en" => Language::English,
            _ => return None,
        },
        cell_style: match value("cells")? {
            "dots" => CellStyle::Dots,
            "unicode" => CellStyle::Unicode,
            "both" => CellStyle::Both,
            _ => return None,
        },
        level: match value("level")? {
            "easy" => Level::Easy,
            "medium" => Level::Medium,
            "advanced" => Level::Advanced,
            _ => return None,
        },
    })
}

fn format(settings: &Settings) -> String {
    let language = match settings.language {
        Language::German => "de",
        Language::English => "en",
    };
    let cells = match settings.cell_style {
        CellStyle::Dots => "dots",
        CellStyle::Unicode => "unicode",
        CellStyle::Both => "both",
    };
    let level = match settings.level {
        Level::Easy => "easy",
        Level::Medium => "medium",
        Level::Advanced => "advanced",
    };
    format!("language = {language}\ncells = {cells}\nlevel = {level}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip() {
        for language in [Language::German, Language::English] {
            for cell_style in [CellStyle::Dots, CellStyle::Unicode, CellStyle::Both] {
                for level in [Level::Easy, Level::Medium, Level::Advanced] {
                    let settings = Settings {
                        language,
                        cell_style,
                        level,
                    };
                    assert_eq!(parse(&format(&settings)), Some(settings));
                }
            }
        }
    }

    #[test]
    fn incomplete_or_unknown_settings_are_ignored() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("language = fr\ncells = dots\nlevel = easy"), None);
    }
}
