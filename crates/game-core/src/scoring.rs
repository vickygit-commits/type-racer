use unicode_segmentation::UnicodeSegmentation;
pub const CHARS_PER_WORD: f64 = 5.0;
const MS_PER_MINUTE: f64 = 60_000.0;
/// Splitting text into user-perceived characters (grapheme clusters)
/// docs link: https://www.unicodenow.com/guides/what-is-a-grapheme-cluster/
pub fn graphemes_character(text: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    let pieces = text.graphemes(true);
    for piece in pieces {
        let owned: String = piece.to_string();
        result.push(owned);
    }
    result
    
}
// Words per minute
pub fn words_per_minute(correct_chars: usize, elapsed_ms: u64) -> f64 {
    if elapsed_ms == 0 {
        return 0.0;
    }

    let words = correct_chars as f64 / CHARS_PER_WORD;
    let minutes = elapsed_ms as f64 / MS_PER_MINUTE;

    words / minutes
}
//Accuracy
pub fn accuracy(correct_keystrokes: usize, total_keystrokes: usize) -> f64 {
    if total_keystrokes == 0 {
        return 0.0;
    }

    correct_keystrokes as f64 / total_keystrokes as f64 * 100.0
}

