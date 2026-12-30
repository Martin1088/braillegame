//! Spelling alphabets, because letters like b, d and e sound alike.

const GERMAN: &[&str] = &[
    "Anton",
    "Berta",
    "Cäsar",
    "Dora",
    "Emil",
    "Friedrich",
    "Gustav",
    "Heinrich",
    "Ida",
    "Julius",
    "Kaufmann",
    "Ludwig",
    "Martha",
    "Nordpol",
    "Otto",
    "Paula",
    "Quelle",
    "Richard",
    "Samuel",
    "Theodor",
    "Ulrich",
    "Viktor",
    "Wilhelm",
    "Xanthippe",
    "Ypsilon",
    "Zacharias",
    "Ärger",
    "Ökonom",
    "Übermut",
];

const ENGLISH: &[&str] = &[
    "alfa", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india", "juliett",
    "kilo", "lima", "mike", "november", "oscar", "papa", "quebec", "romeo", "sierra", "tango",
    "uniform", "victor", "whiskey", "x-ray", "yankee", "zulu",
];

pub fn german(symbol: char) -> String {
    match find(GERMAN, symbol) {
        Some(word) => format!("{symbol} wie {word}"),
        None if symbol == 'ß' => "ß, scharfes S".to_string(),
        None => format!("Ziffer {symbol}"),
    }
}

pub fn english(symbol: char) -> String {
    match find(ENGLISH, symbol) {
        Some(word) => format!("{symbol} as in {word}"),
        None => format!("digit {symbol}"),
    }
}

fn find<'a>(words: &[&'a str], symbol: char) -> Option<&'a str> {
    words
        .iter()
        .copied()
        .find(|word| word.to_lowercase().starts_with(symbol))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::braille::{GERMAN_LETTERS, LETTERS};

    #[test]
    fn every_letter_has_a_word() {
        for letter in LETTERS.chars() {
            assert!(german(letter).contains(" wie "), "{letter}");
            assert!(english(letter).contains(" as in "), "{letter}");
        }
        assert_eq!(german('ü'), "ü wie Übermut");
        assert!(GERMAN_LETTERS
            .chars()
            .all(|l| !german(l).contains("Ziffer")));
        assert_eq!(english('5'), "digit 5");
    }
}
