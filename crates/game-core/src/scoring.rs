use unicode_segmentation::UnicodeSegmentation;
pub const CHARS_PER_WORD: f64 = 5.0;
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


