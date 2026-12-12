use game_core::scoring::graphemes_character;
#[cfg(test)]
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
}