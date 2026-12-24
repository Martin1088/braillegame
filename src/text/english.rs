use super::Text;

pub static TEXT: Text = Text {
    welcome: "Braille game",
    choose: "Number:",
    level_title: "Level",
    levels: [
        "Easy: a to j, two tries",
        "Medium: a to z",
        "Advanced: a to z and digits",
    ],
    style_title: "Which line can you read best? All of them show f.",
    style_dots: "Dot numbers:",
    style_unicode: "Braille characters:",
    style_both: "Both:",
    not_saved: "Could not save the settings.",
    menu_title: "Menu",
    menu: ["Read braille", "Settings", "Quit"],
    goodbye: "Goodbye!",
    read_intro: "Which character is it? Type it and press Enter. \
                 ? repeats, :h gives a hint, :s skips, :q ends.",
    one_character: "Please type exactly one character.",
    right: "Right.",
    try_again: "Wrong. Try again.",
    wrong: |solution| format!("Wrong. {solution}"),
    skipped: |solution| format!("Skipped. {solution}"),
    hint: |choices| format!("One of these: {choices}"),
    score: |right, answered, seconds| format!("{right} of {answered} right, {seconds} seconds."),
    practise: |symbols| format!("Keep practising: {symbols}"),
};
