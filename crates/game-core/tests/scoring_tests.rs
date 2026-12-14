use game_core::scoring::{graphemes_character, words_per_minute, accuracy};
#[cfg(test)]
// Considered 1e-9 since it is far smalleler than anything the matters for a typing score and far larger than round error 1e-14
fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 //0.0000000001
}
mod tests {
    use super::*;
    #[test] 
    fn graphemes_plain_text() {
        let result = graphemes_character("abc");
        assert_eq!(result.len(),3);
        assert_eq!(result, vec!["a","b","c"]);
    }

    #[test]
    fn graphemes_combining_accent() {
        let result = graphemes_character("e\u{301}");
        assert_eq!(result.len(),1);
    }

    #[test]
    fn graphemes_family_emoji() {
        let result = graphemes_character("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}");
        assert_eq!(result.len(),1);
    }

    #[test]
    fn graphemes_empty_string() {
        let result = graphemes_character("");
        assert_eq!(result.len(),0);
    }

    #[test]
    fn graphemes_with_space() {
        let result = graphemes_character("a b");
        assert_eq!(result.len(),3);
    }

    #[test]
    fn wpm_one_minute() {
        assert_eq!(words_per_minute(300, 60_000), 60.0);
    }

    #[test]
    fn wpm_half_minute() {
        assert_eq!(words_per_minute(50, 30_000),20.0);
    }

    #[test]
    fn wpm_non_round_numbers() {
        assert_eq!(words_per_minute(37, 8_000),55.5);
    }

    #[test]
    fn wpm_zero_elapsed_is_zero() {
        assert_eq!(words_per_minute(100, 0),0.0);
    }

    #[test]
    fn wpm_zero_chars_is_zero() {
        assert_eq!(words_per_minute(0, 60_000), 0.0);
    }

    #[test]
    fn wpm_tiny_elapsed_gives_huge_rate_not_a_panic() {
        // 5 chars in 1 ms = 60,000 WPM. Valid math, impossible typing.
        // This is why the server later needs a plausibility ceiling.
        assert_eq!(words_per_minute(5, 1), 60_000.0);
    }

    #[test]
    fn accuracy_nine_of_ten() {
        assert!(approx(accuracy(9, 10), 90.0));
    }

    #[test]
    fn accuracy_perfect() {
        assert!(approx(accuracy(10, 10), 100.0));
    }

    #[test]
    fn accuracy_all_wrong() {
        assert!(approx(accuracy(0, 10), 0.0));
    }

    #[test]
    fn accuracy_one_third() {
        assert!(approx(accuracy(1, 3), 100.0 / 3.0));
    }

    #[test]
    fn accuracy_no_keystrokes_is_zero() {
        assert_eq!(accuracy(0, 0), 0.0);
    }
    
}