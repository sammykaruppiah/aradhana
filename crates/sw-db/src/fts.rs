//! Helpers for SQLite full-text search (FTS5), shared by songs and Bibles.

/// Turns what the operator typed into an FTS5 query: every word must match
/// as a prefix. Returns `None` if there are no searchable words.
///
/// Each word is quoted, so characters that mean something in FTS5 syntax
/// (`-`, `*`, `"`, `AND`) are treated as plain text.
pub(crate) fn to_fts_query(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        .split(|c: char| !is_word_char(c) && c != '\'')
        .map(|word| word.trim_matches('\''))
        .filter(|word| !word.is_empty())
        .map(|word| format!("\"{}\"*", word.replace('"', "")))
        .collect();

    (!terms.is_empty()).then(|| terms.join(" "))
}

/// Whether `c` belongs inside a word. Letters and digits do, and so do the
/// signs that join the letters of the scripts of India and of Urdu: the
/// virama (Tamil pulli, Hindi halant), vowel signs, nukta and the
/// zero-width joiners. Without them "நன்றி" would be cut into "நன" and
/// "றி", and nothing would match.
fn is_word_char(c: char) -> bool {
    if c.is_alphanumeric() {
        return true;
    }
    let code = c as u32;
    let indic = (0x0900..=0x0DFF).contains(&code) && !matches!(code, 0x0964 | 0x0965);
    let arabic_marks = (0x064B..=0x065F).contains(&code) || code == 0x0670;
    indic || arabic_marks || matches!(c, '\u{200C}' | '\u{200D}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fts_query_quotes_every_word() {
        assert_eq!(
            to_fts_query("amazing grace").unwrap(),
            "\"amazing\"* \"grace\"*"
        );
        assert_eq!(to_fts_query("don't").unwrap(), "\"don't\"*");
        assert_eq!(to_fts_query(" - * "), None);
    }

    #[test]
    fn words_of_the_scripts_of_india_stay_whole() {
        assert_eq!(
            to_fts_query("நன்றி இயேசுவே").unwrap(),
            "\"நன்றி\"* \"இயேசுவே\"*"
        );
        assert_eq!(to_fts_query("प्रभु यीशु").unwrap(), "\"प्रभु\"* \"यीशु\"*");
        // The danda ends a line, like a full stop.
        assert_eq!(to_fts_query("प्रभु।").unwrap(), "\"प्रभु\"*");
    }
}
