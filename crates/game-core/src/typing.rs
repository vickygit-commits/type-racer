use crate::scoring::graphemes_character;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Char(String),
    Backspace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypingError {
    InvalidInput,
}
#[derive(Debug, Clone, Default)]
pub struct Typing {
    typed: Vec<String>,
    total_keystrokes: usize,
    correct_keystrokes: usize,
}
impl Typing {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn correct_chars(&self, passage: &[String]) -> usize {
        let mut count = 0;
        for (typed_char, passage_char) in self.typed.iter().zip(passage.iter()) {
            if typed_char == passage_char {
                count += 1;
            }
        }
        count
    }
    pub fn is_complete(&self, passage: &[String]) -> bool {
        if self.typed.len() != passage.len() {
            return false;
        }
        for (typed_char, passage_char) in self.typed.iter().zip(passage.iter()) {
            if typed_char != passage_char {
                return false;
            }
        }
        true
    }
    pub fn typed_len(&self) -> usize {
        return self.typed.len();
    }
    pub fn total_keystrokes(&self) -> usize {
        return self.total_keystrokes;
    }
    pub fn correct_keystrokes(&self) -> usize {
        return self.correct_keystrokes;
    }
    pub fn apply(&mut self, key: Key, passage: &[String]) -> Result<(), TypingError> {
        match key {
            Key::Backspace => {
                self.typed.pop();
            }
            Key::Char(g) => {
                if graphemes_character(&g).len() != 1 {
                    return Err(TypingError::InvalidInput)
                }
                let position = self.typed.len();
                if position >= passage.len() {
                    return Ok(());
                }
                self.total_keystrokes += 1;
                if g == passage[position] {
                    self.correct_keystrokes += 1;
                }
                self.typed.push(g);
            }
        }
        Ok(())
    }
}