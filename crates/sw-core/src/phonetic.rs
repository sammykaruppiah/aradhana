//! Spelling-tolerant keys for searching songs in English letters
//! (Aradhana).
//!
//! People type the words of an Indian-language song the way they say
//! them: "Nandri", "Nanri" or "Nanree"; "Yesu", "Yeshu" or "Jesu";
//! "Aaradhanai" or "Aradanai". [`key`] folds every such spelling to the
//! same simple form, and is applied both to the songs (after
//! [`crate::transliterate::to_latin`]) and to what is typed, so any of
//! them finds the song.
//!
//! The rules are deliberately broad: a song search is better with a few
//! extra results than with the right song missing.

/// The key of every word in `text`, separated by spaces. Letters that
/// aren't English are dropped (run [`crate::transliterate::to_latin`]
/// first); digits stay.
pub fn key(text: &str) -> String {
    text.split(|c: char| !c.is_alphanumeric())
        .map(word_key)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The key of one word.
pub fn word_key(word: &str) -> String {
    // Lower case, accents off ("Yēśu" → "yesu"), English letters only.
    let mut s: String = word
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(fold_accent)
        .collect();
    if s.is_empty() {
        return s;
    }

    // Letters written more than one way.
    for (from, to) in [
        ("zh", "l"), // Tamil ழ: "Yezhuppu", "Yeluppu"
        ("x", "ks"),
        ("q", "k"),
        ("w", "v"),
        ("ph", "p"),
        ("f", "p"),
        ("z", "j"),
        ("j", "y"), // য is "j" in Bengali and Odia, "y" elsewhere
        ("ck", "k"),
    ] {
        s = s.replace(from, to);
    }

    // An "h" after a consonant only marks breath: th/t, dh/d, sh/s, kh/k…
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let after_consonant = out.chars().last().is_some_and(is_consonant);
        if c == 'h' && after_consonant {
            continue;
        }
        out.push(c);
    }
    s = out;

    // Tamil ன்ற is written "ndr" or "nr": "Nandri", "Nanri".
    s = s.replace("ndr", "nr");
    // Tamil writes t/d, k/g and p/b with one letter each, so people type
    // either: "Aaraathanai", "Aradanai".
    s = s.replace('d', "t").replace('g', "k").replace('b', "p");
    // Long vowels: "ee" and "i", "oo" and "u".
    s = s.replace("ee", "i").replace("oo", "u");

    // Doubled letters count once: "Hallelooyya" → "haleluya".
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    s = out;

    // A breath at the end of a word: "Maseeh", "Masih", "Masi".
    if s.len() > 2 && s.ends_with('h') {
        s.pop();
    }
    s
}

fn is_consonant(c: char) -> bool {
    c.is_ascii_lowercase() && !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'h')
}

/// `é` → `e`; other letters that aren't English are dropped.
fn fold_accent(c: char) -> Option<char> {
    if c.is_ascii_alphanumeric() {
        return Some(c);
    }
    let base = match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => 'a',
        'è' | 'é' | 'ê' | 'ë' | 'ē' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'ī' => 'i',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ō' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'ū' => 'u',
        'ñ' | 'ṇ' | 'ṅ' => 'n',
        'ś' | 'ṣ' => 's',
        'ṭ' => 't',
        'ḍ' => 'd',
        'ṛ' | 'ṟ' => 'r',
        'ḷ' | 'ḻ' => 'l',
        'ḥ' => 'h',
        'ṃ' | 'ṁ' => 'm',
        'ç' => 'c',
        _ => return None,
    };
    Some(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transliterate::to_latin;

    fn same(a: &str, b: &str) {
        assert_eq!(key(a), key(b), "{a:?} and {b:?} should match");
    }

    #[test]
    fn common_spellings_of_the_same_words_match() {
        same("Nandri Yesuve", "nanri yesuve");
        same("Nandri", "Nanree");
        same("Yeshu", "Yesu");
        same("Jeeshu", "Jishu");
        same("Aaraathanai", "Aradanai");
        same("Sthothram", "Stotram");
        same("Hallelooyya", "Halleluya");
        same("Maseeh", "Masih");
        same("Yezhuppu", "Yeluppu");
        same("Swaami", "Svami");
        same("Prabhu", "Prabu");
    }

    #[test]
    fn songs_in_the_scripts_of_india_match_what_people_type() {
        same(&to_latin("நன்றி நன்றி இயேசுவே"), "Nandri Nandri Yesuve");
        same(&to_latin("நன்றி இயேசுவே"), "nanri yesuve");
        same(&to_latin("येशु मसीह"), "Yesu Masih");
        same(&to_latin("যীশু খ্রীষ্ট"), "Jishu Khrist");
        same(&to_latin("ആരാധന"), "Aradhana");
        same(&to_latin("స్తోత్రము"), "stotramu");
    }

    #[test]
    fn different_words_stay_different() {
        assert_ne!(key("nandri"), key("nadhi"));
        assert_ne!(key("yesu"), key("raja"));
        assert_ne!(key("devan"), key("dhevi"));
    }

    #[test]
    fn keeps_word_breaks_and_digits() {
        assert_eq!(key("Psalm 23, verse 1!"), "psalm 23 verse 1");
        assert_eq!(key("  "), "");
        assert_eq!(key("நன்றி"), "", "non-English letters are dropped");
    }
}
