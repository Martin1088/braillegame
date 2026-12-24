use super::Cell;

pub const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";
pub const GERMAN_LETTERS: &str = "äöüß";
pub const DIGITS: &str = "1234567890";

const NUMBER_SIGN: &str = "3456";

/// The uncontracted braille for a lowercase letter or a digit.
/// Digits are a number sign followed by the letters a to j.
pub fn cells_for(symbol: char) -> Option<Vec<Cell>> {
    let cell = |dots: &str| dots.parse().expect("the table holds valid dots");
    if let Some(index) = DIGITS.chars().position(|digit| digit == symbol) {
        let letter = LETTERS.chars().nth(index)?;
        return Some(vec![cell(NUMBER_SIGN), cell(dots_for(letter)?)]);
    }
    dots_for(symbol).map(|dots| vec![cell(dots)])
}

fn dots_for(letter: char) -> Option<&'static str> {
    Some(match letter {
        'a' => "1",
        'b' => "12",
        'c' => "14",
        'd' => "145",
        'e' => "15",
        'f' => "124",
        'g' => "1245",
        'h' => "125",
        'i' => "24",
        'j' => "245",
        'k' => "13",
        'l' => "123",
        'm' => "134",
        'n' => "1345",
        'o' => "135",
        'p' => "1234",
        'q' => "12345",
        'r' => "1235",
        's' => "234",
        't' => "2345",
        'u' => "136",
        'v' => "1236",
        'w' => "2456",
        'x' => "1346",
        'y' => "13456",
        'z' => "1356",
        'ä' => "345",
        'ö' => "246",
        'ü' => "1256",
        'ß' => "2346",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unicode(text: &str) -> String {
        text.chars()
            .flat_map(|c| cells_for(c).unwrap())
            .map(Cell::unicode)
            .collect()
    }

    #[test]
    fn matches_the_braille_alphabet() {
        assert_eq!(unicode(LETTERS), "⠁⠃⠉⠙⠑⠋⠛⠓⠊⠚⠅⠇⠍⠝⠕⠏⠟⠗⠎⠞⠥⠧⠺⠭⠽⠵");
        assert_eq!(unicode(GERMAN_LETTERS), "⠜⠪⠳⠮");
        assert_eq!(unicode("10"), "⠼⠁⠼⠚");
        assert_eq!(cells_for('!'), None);
    }
}
