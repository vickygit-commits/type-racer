use game_core::scoring::{accuracy,graphemes_character};
use game_core::typing::{Key,Typing, TypingError};

fn ch(s: &str) -> Key {
    Key::Char(s.to_string())
}

fn type_chars(t: &mut Typing, passage: &[String], chars: &[&str]) {
    for c in chars {
        t.apply(ch(c), passage).unwrap();
    }
}
#[test]
fn new_state_is_empty() {
    let passage = graphemes_character("cat");
    let t = Typing::new();
    assert_eq!(t.typed_len(), 0);
    assert_eq!(t.total_keystrokes(), 0);
    assert_eq!(t.correct_keystrokes(), 0);
    assert_eq!(t.correct_chars(&passage), 0);
    assert!(!t.is_complete(&passage));
}

#[test]
fn clean_typing_completes() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["c", "a", "t"]);
    assert!(t.is_complete(&passage));
    assert_eq!(t.correct_chars(&passage), 3);
    assert_eq!(t.total_keystrokes(), 3);
    assert_eq!(t.correct_keystrokes(), 3);
}

#[test]
fn partial_typing_is_not_complete() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["c", "a"]);
    assert!(!t.is_complete(&passage));
    assert_eq!(t.typed_len(), 2);
}

#[test]
fn wrong_char_still_advances_cursor() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["x"]);
    assert_eq!(t.typed_len(), 1);
    assert_eq!(t.total_keystrokes(), 1);
    assert_eq!(t.correct_keystrokes(), 0);
    assert_eq!(t.correct_chars(&passage), 0);
}

#[test]
fn wrong_last_char_is_not_complete() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["c", "a", "x"]);
    assert_eq!(t.typed_len(), 3);
    assert!(!t.is_complete(&passage));
}

#[test]
fn fixing_the_last_char_completes() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["c", "a", "x"]);
    t.apply(Key::Backspace, &passage).unwrap();
    type_chars(&mut t, &passage, &["t"]);
    assert!(t.is_complete(&passage));
}

#[test]
fn backspace_removes_char_but_keeps_the_record() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["x"]);
    t.apply(Key::Backspace, &passage).unwrap();
    assert_eq!(t.typed_len(), 0);
    assert_eq!(t.total_keystrokes(), 1);
    assert_eq!(t.correct_keystrokes(), 0);
}

#[test]
fn corrected_mistake_still_counts_against_accuracy() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["c", "x"]);
    t.apply(Key::Backspace, &passage).unwrap();
    type_chars(&mut t, &passage, &["a", "t"]);

    assert!(t.is_complete(&passage));
    assert_eq!(t.total_keystrokes(), 4);
    assert_eq!(t.correct_keystrokes(), 3);
    let acc = accuracy(t.correct_keystrokes(), t.total_keystrokes());
    assert!((acc - 75.0).abs() < 1e-9);
}

#[test]
fn correct_chars_drops_when_a_correct_char_is_deleted() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["c", "a"]);
    assert_eq!(t.correct_chars(&passage), 2);

    t.apply(Key::Backspace, &passage).unwrap();
    assert_eq!(t.correct_chars(&passage), 1); // screen state went down
    assert_eq!(t.correct_keystrokes(), 2); // history did not
}

#[test]
fn typing_past_the_end_is_ignored() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["c", "a", "t", "z"]);
    assert_eq!(t.typed_len(), 3);
    assert_eq!(t.total_keystrokes(), 3);
    assert!(t.is_complete(&passage));
}

#[test]
fn backspace_on_empty_does_nothing() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    assert_eq!(t.apply(Key::Backspace, &passage), Ok(()));
    assert_eq!(t.typed_len(), 0);
    assert_eq!(t.total_keystrokes(), 0);
}

#[test]
fn invalid_input_is_rejected_and_changes_nothing() {
    let passage = graphemes_character("cat");
    let mut t = Typing::new();
    type_chars(&mut t, &passage, &["c"]);

    assert_eq!(t.apply(ch("ab"), &passage), Err(TypingError::InvalidInput));
    assert_eq!(t.apply(ch(""), &passage), Err(TypingError::InvalidInput));

    assert_eq!(t.typed_len(), 1);
    assert_eq!(t.total_keystrokes(), 1);
    assert_eq!(t.correct_keystrokes(), 1);
}

#[test]
fn combining_accent_counts_as_one_character() {
    let passage = graphemes_character("e\u{301}x"); // "é" then "x" = 2 graphemes
    let mut t = Typing::new();
    t.apply(ch("e\u{301}"), &passage).unwrap();
    assert_eq!(t.typed_len(), 1);
    assert_eq!(t.correct_chars(&passage), 1);

    t.apply(ch("x"), &passage).unwrap();
    assert!(t.is_complete(&passage));
}

#[test]
fn plain_e_does_not_match_accented_e() {
    let passage = graphemes_character("e\u{301}x");
    let mut t = Typing::new();
    t.apply(ch("e"), &passage).unwrap(); // looks similar, is a different character
    assert_eq!(t.correct_keystrokes(), 0);
}