use super::Text;

pub static TEXT: Text = Text {
    welcome: "Braille-Spiel",
    choose: "Nummer:",
    level_title: "Stufe",
    levels: [
        "Leicht: a bis j, zwei Versuche",
        "Mittel: a bis z",
        "Schwer: a bis z, Umlaute, ß und Ziffern",
    ],
    style_title: "Welche Zeile kannst du am besten lesen? Alle zeigen f.",
    style_dots: "Punktnummern:",
    style_unicode: "Braillezeichen:",
    style_both: "Beides:",
    not_saved: "Einstellungen konnten nicht gespeichert werden.",
    menu_title: "Menü",
    menu: ["Braille lesen", "Einstellungen", "Beenden"],
    goodbye: "Tschüss!",
    read_intro: "Welches Zeichen ist es? Tippe es und drücke Enter. \
                 ? wiederholt, :h hilft, :s überspringt, :q beendet.",
    one_character: "Bitte genau ein Zeichen.",
    right: "Richtig.",
    try_again: "Falsch. Noch ein Versuch.",
    wrong: |solution| format!("Falsch. {solution}"),
    skipped: |solution| format!("Übersprungen. {solution}"),
    hint: |choices| format!("Eins davon: {choices}"),
    score: |right, answered, seconds| {
        format!("{right} von {answered} richtig, {seconds} Sekunden.")
    },
    practise: |symbols| format!("Übe noch: {symbols}"),
};
