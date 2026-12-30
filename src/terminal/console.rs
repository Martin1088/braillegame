use std::io::{self, BufRead, Write};

use super::Input;

pub struct Console<R, W> {
    input: R,
    output: W,
}

impl<R: BufRead, W: Write> Console<R, W> {
    pub fn new(input: R, output: W) -> Self {
        Console { input, output }
    }

    pub fn say(&mut self, line: &str) -> io::Result<()> {
        writeln!(self.output, "{line}")
    }

    /// Asks on the line where the player types, so that a braille display
    /// following the cursor shows the question and the answer together.
    pub fn ask(&mut self, prompt: &str) -> io::Result<Input> {
        write!(self.output, "{prompt}  ")?;
        self.output.flush()?;
        // Read bytes, because one invalid character must not end the game.
        let mut line = Vec::new();
        if self.input.read_until(b'\n', &mut line)? == 0 {
            writeln!(self.output)?;
            return Ok(Input::Back);
        }
        Ok(Input::parse(&String::from_utf8_lossy(&line)))
    }

    /// Lists the options and returns the index of the chosen one,
    /// or `None` when the player goes back.
    pub fn choose(
        &mut self,
        title: &str,
        options: &[&str],
        prompt: &str,
    ) -> io::Result<Option<usize>> {
        loop {
            self.say(title)?;
            for (index, option) in options.iter().enumerate() {
                self.say(&format!("{} {option}", index + 1))?;
            }
            match self.ask(prompt)? {
                Input::Back => return Ok(None),
                Input::Text(text) => {
                    let number = text.parse::<usize>().unwrap_or(0);
                    if (1..=options.len()).contains(&number) {
                        return Ok(Some(number - 1));
                    }
                }
                Input::Repeat | Input::Hint | Input::Skip => {}
            }
        }
    }
}
