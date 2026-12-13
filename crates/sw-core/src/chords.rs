//! Chord sheets, for the musicians.
//!
//! A song can keep a chord sheet beside its lyrics: lines of chords above
//! the words, as chord sheets are printed ("G   D/F#  Em  C" over
//! "Amazing grace how sweet"). It is shown only to the musicians (on the
//! stage display) and never on the screens the congregation sees.
//!
//! Sheets are stored with the chords above the words. Chords written inside
//! the words, as ChordPro does ("[G]Amazing [C]grace"), are set out that way
//! by [`normalize`], and [`transpose`] moves every chord up or down, keeping
//! each one over the word it belongs to.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::lyrics::SectionLabel;

/// The twelve notes, written as they usually are when nothing says
/// otherwise: sharps for C♯ and F♯, flats for the rest.
const PLAIN: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];
/// The twelve notes in sharps, for a chord that was written with a sharp.
const SHARPS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
/// The twelve notes in flats, for a chord that was written with a flat.
const FLATS: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];

/// Separators that may sit among the chords of a chord line.
fn is_separator(token: &str) -> bool {
    matches!(
        token,
        "|" | "-" | "/" | "||" | "N.C." | "NC" | "x2" | "x3" | "x4"
    )
}

/// A note name at the start of `text`: its number (C = 0) and its length
/// in bytes.
fn note(text: &str) -> Option<(usize, usize)> {
    let mut chars = text.chars();
    let base = match chars.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    Some(match chars.next() {
        Some('#') => ((base + 1) % 12, 2),
        Some('b') => ((base + 11) % 12, 2),
        Some('♯') => ((base + 1) % 12, 1 + '♯'.len_utf8()),
        Some('♭') => ((base + 11) % 12, 1 + '♭'.len_utf8()),
        _ => (base, 1),
    })
}

/// Whether a word is a chord name: C, F#m7, Bbmaj7, Dsus4, G/B, Am7(add9)…
pub fn is_chord(token: &str) -> bool {
    let token = token.trim_matches(|c| c == '(' || c == ')' || c == '|');
    let (chord, bass) = token.split_once('/').unwrap_or((token, ""));
    let Some((_, root)) = note(chord) else {
        return false;
    };
    if !bass.is_empty() && note(bass).map(|(_, len)| len) != Some(bass.len()) {
        return false;
    }
    // What follows the note: qualities, numbers, sharps and flats and
    // brackets, in any order ("m7(add9)", "7#9", "sus4").
    let mut rest = &chord[root..];
    loop {
        let before = rest;
        rest = rest.trim_start_matches(|c: char| c.is_ascii_digit() || "()#b".contains(c));
        for quality in [
            "maj", "min", "sus", "dim", "aug", "add", "m", "M", "°", "ø", "+", "-",
        ] {
            if let Some(after) = rest.strip_prefix(quality) {
                rest = after;
            }
        }
        if rest.is_empty() || rest == before {
            return rest.is_empty();
        }
    }
}

/// Whether a line is nothing but chords: "G   D/F#  Em  C".
///
/// A single one-letter chord ("A") is not enough, as it could be a word.
pub fn is_chord_line(line: &str) -> bool {
    let tokens: Vec<&str> = line
        .split_whitespace()
        .filter(|token| !is_separator(token))
        .collect();
    let long = tokens.iter().any(|token| token.chars().count() > 1);
    !tokens.is_empty() && (tokens.len() > 1 || long) && tokens.iter().all(|t| is_chord(t))
}

/// Whether some text has chords in it: a line of chords, or a chord in
/// square brackets inside the words.
pub fn has_chords(text: &str) -> bool {
    text.lines()
        .any(|line| is_chord_line(line) || inline_chords(line).is_some())
}

/// A line with chords inside its words ("[G]Amazing [C]grace"), set out
/// as a line of chords and a line of words. `None` when it has none.
fn inline_chords(line: &str) -> Option<(String, String)> {
    let mut chords = String::new();
    let mut words = String::new();
    let mut found = false;
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']') else {
            break;
        };
        let inner = &rest[open + 1..open + close];
        words.push_str(&rest[..open]);
        if is_chord(inner) {
            found = true;
            let mut column = words.chars().count();
            let taken = chords.chars().count();
            if taken > 0 && column <= taken {
                column = taken + 1;
            }
            while chords.chars().count() < column {
                chords.push(' ');
            }
            chords.push_str(inner);
        } else {
            words.push_str(&rest[open..=open + close]);
        }
        rest = &rest[open + close + 1..];
    }
    words.push_str(rest);
    found.then(|| (chords, words.trim_end().to_owned()))
}

/// Sets out a chord sheet with every chord above its words: lines with
/// chords inside the words are split in two, and spaces at line ends go.
pub fn normalize(sheet: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in sheet.lines() {
        let line = line.trim_end();
        match inline_chords(line) {
            Some((chords, words)) => {
                out.push(chords);
                if !words.trim().is_empty() {
                    out.push(words);
                }
            }
            None => out.push(line.to_owned()),
        }
    }
    out.join("\n").trim_matches('\n').to_owned()
}

/// One chord moved up (or down, when `steps` is negative) by that many
/// semitones. Words that are not chords come back unchanged.
pub fn transpose_chord(token: &str, steps: i32) -> String {
    if !is_chord(token) {
        return token.to_owned();
    }
    let start = token.len() - token.trim_start_matches(['(', '|']).len();
    let end = token.trim_end_matches([')', '|']).len();
    let (before, chord, after) = (&token[..start], &token[start..end], &token[end..]);
    let (main, bass) = match chord.split_once('/') {
        Some((main, bass)) => (main, Some(bass)),
        None => (chord, None),
    };
    let moved = |text: &str| -> String {
        let Some((number, len)) = note(text) else {
            return text.to_owned();
        };
        let names = match text[1..len].chars().next() {
            Some('#' | '♯') => &SHARPS,
            Some('b' | '♭') => &FLATS,
            _ => &PLAIN,
        };
        let number = (number as i32 + steps).rem_euclid(12) as usize;
        format!("{}{}", names[number], &text[len..])
    };
    let mut out = format!("{before}{}", moved(main));
    if let Some(bass) = bass {
        out.push('/');
        out.push_str(&moved(bass));
    }
    out.push_str(after);
    out
}

/// A line of chords transposed, each chord kept where it was (or just
/// after the one before it, when a longer name needs the room).
fn transpose_line(line: &str, steps: i32) -> String {
    let mut out = String::new();
    let mut column = 0;
    let mut chars = line.char_indices().peekable();
    while let Some(&(start, c)) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            column += 1;
            continue;
        }
        let mut end = line.len();
        let mut width = 0;
        while let Some(&(at, c)) = chars.peek() {
            if c.is_whitespace() {
                end = at;
                break;
            }
            chars.next();
            width += 1;
        }
        let taken = out.chars().count();
        let at = if taken > 0 {
            column.max(taken + 1)
        } else {
            column
        };
        while out.chars().count() < at {
            out.push(' ');
        }
        out.push_str(&transpose_chord(&line[start..end], steps));
        column += width;
    }
    out
}

/// A whole chord sheet moved up or down by `steps` semitones. Only the
/// lines of chords change; the words and headings stay as they are.
pub fn transpose(sheet: &str, steps: i32) -> String {
    if steps.rem_euclid(12) == 0 {
        return sheet.to_owned();
    }
    sheet
        .lines()
        .map(|line| {
            if is_chord_line(line) {
                transpose_line(line, steps)
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A line of a chord sheet, for showing it: its text, and whether it is
/// a line of chords (shown in another colour) or of words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "bindings.ts")]
pub struct SheetLine {
    /// The line as written, spacing kept.
    pub text: String,
    /// Whether it is a line of chords.
    pub chord: bool,
}

/// The section heading a line of a chord sheet is, if it is one:
/// "Verse 1", "[Chorus]", "Pre-Chorus 2:".
fn heading(line: &str) -> Option<SectionLabel> {
    if is_chord_line(line) {
        return None;
    }
    let line = line.trim();
    let line = line
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(line);
    SectionLabel::parse_heading(line)
}

/// The part of a chord sheet for one section of the song (the slide's
/// "Verse 2"), without its heading.
///
/// A sheet with no headings is one part, shown for every section. `None`
/// when the sheet is empty or has no part for that section.
pub fn part(sheet: &str, section: &str) -> Option<Vec<SheetLine>> {
    let wanted = SectionLabel::parse(section);
    let same = |label: &SectionLabel| {
        label.kind == wanted.kind
            && (label.number == wanted.number || label.number.is_none() || wanted.number.is_none())
    };
    let lines: Vec<&str> = sheet.lines().collect();
    let has_headings = lines.iter().any(|line| heading(line).is_some());
    let mut taking = !has_headings;
    let mut out: Vec<SheetLine> = Vec::new();
    for line in lines {
        if let Some(label) = heading(line) {
            if taking && !out.is_empty() {
                break;
            }
            taking = same(&label);
            continue;
        }
        if taking && !(out.is_empty() && line.trim().is_empty()) {
            out.push(SheetLine {
                text: line.trim_end().to_owned(),
                chord: is_chord_line(line),
            });
        }
    }
    while out.last().is_some_and(|line| line.text.trim().is_empty()) {
        out.pop();
    }
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_chords_from_words() {
        for chord in ["C", "F#m7", "Bbmaj7", "Dsus4", "G/B", "Am7(add9)", "E♭"] {
            assert!(is_chord(chord), "{chord}");
        }
        for word in ["Amazing", "Grace", "Be", "Verse", "Add"] {
            assert!(!is_chord(word), "{word}");
        }
        assert!(is_chord_line("G   D/F#  Em  C"));
        assert!(is_chord_line("| G | C | x2"));
        assert!(!is_chord_line("A"));
        assert!(!is_chord_line("Amazing grace how sweet the sound"));
    }

    #[test]
    fn sets_chords_inside_the_words_above_them() {
        assert_eq!(
            normalize("[Verse 1]\n[G]Amazing [C]grace how [G]sweet"),
            "[Verse 1]\nG       C         G\nAmazing grace how sweet"
        );
        // Chords that would touch are kept apart.
        assert_eq!(normalize("[G][C]Lord"), "G C\nLord");
        // A line of nothing but chords stays a single line.
        assert_eq!(normalize("[G] [C]"), "G C");
        assert!(has_chords("[G]Amazing"));
        assert!(!has_chords("[Chorus]\nAmazing grace"));
    }

    #[test]
    fn transposes_chords_and_keeps_them_over_their_words() {
        assert_eq!(transpose_chord("G", 2), "A");
        assert_eq!(transpose_chord("G", 1), "Ab");
        assert_eq!(transpose_chord("F#m7", 1), "Gm7");
        assert_eq!(transpose_chord("Bb", 2), "C");
        assert_eq!(transpose_chord("D/F#", 2), "E/G#");
        assert_eq!(transpose_chord("(Em)", -2), "(Dm)");
        assert_eq!(transpose_chord("C", -1), "B");
        assert_eq!(transpose_chord("Amazing", 3), "Amazing");

        let sheet = "Verse 1\nG       C          G\nAmazing grace how sweet";
        assert_eq!(
            transpose(sheet, 2),
            "Verse 1\nA       D          A\nAmazing grace how sweet"
        );
        // A longer name pushes the next chord along rather than joining it.
        assert_eq!(transpose("C D", 1), "C# Eb");
        assert_eq!(transpose(sheet, 12), sheet);
        assert_eq!(transpose(&transpose(sheet, 5), -5), sheet);
    }

    #[test]
    fn finds_the_chords_for_the_section_on_the_screen() {
        let sheet = "[Verse 1]\nG       C\nAmazing grace\n\nChorus:\nD       G\nMy chains are gone\n\nVerse 2\nG\nTwas grace";
        let texts = |lines: Vec<SheetLine>| -> Vec<String> {
            lines.into_iter().map(|line| line.text).collect()
        };
        assert_eq!(
            texts(part(sheet, "Verse 1").unwrap()),
            ["G       C", "Amazing grace"]
        );
        let chorus = part(sheet, "Chorus").unwrap();
        assert!(chorus[0].chord && !chorus[1].chord);
        assert_eq!(texts(part(sheet, "Verse 2").unwrap()), ["G", "Twas grace"]);
        assert_eq!(part(sheet, "Bridge"), None);
        // A sheet without headings is shown for every section.
        assert_eq!(texts(part("G\nLord", "Bridge").unwrap()), ["G", "Lord"]);
        assert_eq!(part("", "Verse 1"), None);
    }
}
