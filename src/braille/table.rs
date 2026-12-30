use super::Cell;

pub const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";
pub const GERMAN_LETTERS: &str = "äöüß";
pub const DIGITS: &str = "1234567890";

const NUMBER_SIGN: &str = "3456";

/// The uncontracted braille for lowercase letters and digits.
/// A number sign starts each run of digits, which are written as a to j.
pub fn cells_for(text: &str) -> Option<Vec<Cell>> {
    let cell = |dots: &str| dots.parse().expect("the table holds valid dots");
    let mut cells = Vec::new();
    let mut in_number = false;
    for symbol in text.chars() {
        let digit = DIGITS.chars().position(|digit| digit == symbol);
        if digit.is_some() && !in_number {
            cells.push(cell(NUMBER_SIGN));
        }
        in_number = digit.is_some();
        let letter = match digit {
            Some(index) => LETTERS.chars().nth(index)?,
            None => symbol,
        };
        cells.push(cell(dots_for(letter)?));
    }
    Some(cells)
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
        cells_for(text)
            .unwrap()
            .into_iter()
            .map(Cell::unicode)
            .collect()
    }

    #[test]
    fn matches_the_braille_alphabet() {
        assert_eq!(unicode(LETTERS), "⠁⠃⠉⠙⠑⠋⠛⠓⠊⠚⠅⠇⠍⠝⠕⠏⠟⠗⠎⠞⠥⠧⠺⠭⠽⠵");
        assert_eq!(unicode(GERMAN_LETTERS), "⠜⠪⠳⠮");
        assert_eq!(unicode("10"), "⠼⠁⠚");
        assert_eq!(cells_for("a!"), None);
    }
}
