/// What the player entered on one line.
#[derive(Debug, PartialEq, Eq)]
pub enum Input {
    Text(String),
    Repeat,
    Hint,
    Skip,
    /// `:q`, or the end of the input (Ctrl+D).
    Back,
}

impl Input {
    pub fn parse(line: &str) -> Self {
        let line = line.trim().to_lowercase();
        match line.as_str() {
            "" | "?" => Input::Repeat,
            ":h" => Input::Hint,
            ":s" => Input::Skip,
            ":q" => Input::Back,
            _ => Input::Text(compose_umlauts(&line)),
        }
    }
}

/// Joins a letter and a separate combining diaeresis into one umlaut.
fn compose_umlauts(text: &str) -> String {
    text.replace("a\u{308}", "ä")
        .replace("o\u{308}", "ö")
        .replace("u\u{308}", "ü")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_commands_and_text() {
        assert_eq!(Input::parse("\n"), Input::Repeat);
        assert_eq!(Input::parse("?\r\n"), Input::Repeat);
        assert_eq!(Input::parse(":H\n"), Input::Hint);
        assert_eq!(Input::parse(":s\n"), Input::Skip);
        assert_eq!(Input::parse(" :q \n"), Input::Back);
        assert_eq!(Input::parse("Ä\n"), Input::Text("ä".into()));
        assert_eq!(Input::parse("u\u{308}\n"), Input::Text("ü".into()));
    }
}
