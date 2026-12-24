use std::str::FromStr;

/// One six-dot braille cell. Bit 0 is dot 1, bit 5 is dot 6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell(u8);

impl Cell {
    /// The cell as a Unicode braille character, for example `⠋`.
    pub fn unicode(self) -> char {
        char::from_u32(0x2800 + u32::from(self.0)).expect("the braille block covers every cell")
    }

    /// The raised dots, for example `1-2-4`.
    pub fn dots(self) -> String {
        (1..=6)
            .filter(|dot| self.0 & (1 << (dot - 1)) != 0)
            .map(|dot| dot.to_string())
            .collect::<Vec<_>>()
            .join("-")
    }

    /// How many dots are raised.
    pub fn count(self) -> usize {
        self.0.count_ones() as usize
    }
}

/// Reads dot numbers (`124`, `1-2-4`, `1 2 4`) or Perkins keys, where
/// `f d s` are dots 1 2 3 and `j k l` are dots 4 5 6. Order does not matter.
impl FromStr for Cell {
    type Err = ();

    fn from_str(input: &str) -> Result<Self, ()> {
        let symbols: Vec<char> = input
            .to_lowercase()
            .chars()
            .filter(|c| !matches!(c, '-' | ' '))
            .collect();
        let bits = |keys: &str| {
            symbols.iter().try_fold(0u8, |bits, symbol| {
                keys.chars()
                    .position(|key| key == *symbol)
                    .map(|index| bits | 1 << index)
            })
        };
        match bits("123456").or_else(|| bits("fdsjkl")) {
            Some(bits) if bits != 0 => Ok(Cell(bits)),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_dots_and_perkins_keys() {
        let f: Cell = "124".parse().unwrap();
        for input in ["1-2-4", "4 2 1", "fdj", "JDF"] {
            assert_eq!(input.parse(), Ok(f), "{input}");
        }
        assert_eq!(f.dots(), "1-2-4");
        assert_eq!(f.unicode(), '⠋');
    }

    #[test]
    fn rejects_other_input() {
        for input in ["", "-", "7", "0", "1f", "abc"] {
            assert_eq!(input.parse::<Cell>(), Err(()), "{input}");
        }
    }
}
