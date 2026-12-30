#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    German,
    English,
}

/// How a braille cell is written on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellStyle {
    Dots,
    Unicode,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Medium,
    Advanced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub language: Language,
    pub cell_style: CellStyle,
    pub level: Level,
}
