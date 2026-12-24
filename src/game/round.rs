use std::time::Instant;

use crate::text::Text;

pub const QUESTIONS: usize = 10;

/// Keeps the score of one round.
pub struct Round {
    started: Instant,
    right: usize,
    missed: Vec<String>,
}

impl Round {
    pub fn start() -> Self {
        Round {
            started: Instant::now(),
            right: 0,
            missed: Vec::new(),
        }
    }

    pub fn right(&mut self) {
        self.right += 1;
    }

    pub fn missed(&mut self, answer: String) {
        self.missed.push(answer);
    }

    /// The lines to say at the end; empty if nothing was answered.
    pub fn summary(&self, text: &Text) -> Vec<String> {
        let answered = self.right + self.missed.len();
        if answered == 0 {
            return Vec::new();
        }
        let seconds = self.started.elapsed().as_secs();
        let mut lines = vec![(text.score)(self.right, answered, seconds)];
        if !self.missed.is_empty() {
            lines.push((text.practise)(&self.missed.join(", ")));
        }
        lines
    }
}
