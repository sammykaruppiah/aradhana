//! Lyrics copied from a web page, set out as slides.
//!
//! Lyrics copied from Google, lyrics sites, church song sites or a chord
//! sheet come with all sorts of extra text and odd spacing. [`tidy`] turns
//! them into Aradhana's tagged form with little left to fix by hand:
//!
//! - Text from the page that is not part of the song goes ("Source:
//!   Musixmatch", "You might also like", "123 Contributors", "Embed",
//!   "Show more", web addresses, lines of chords). The song's details are
//!   kept: "Songwriters: …" becomes the author, "© 2021 …" the copyright,
//!   "CCLI Song # 123" the CCLI number, and "Song Title Lyrics" the title.
//! - Section names in many spellings become section tags: `[Verse 1: Name]`,
//!   `Chorus:`, `(Chorus)`, `V1:`, `1.` at the start of a verse, "Verse
//!   One", and the names used in India: Pallavi, Anupallavi, Charanam and
//!   Antara, in English letters or in their own scripts (பல்லவி, सरणम…).
//! - A section sung again ("Repeat Chorus", "(Chorus x2)", or the chorus
//!   written out again in full) is kept once and goes into the order.
//! - Lyrics with no section names get them: a verse sung more than once is
//!   the chorus, the others are verses.
//! - Pages that put a blank line after every line are recognised, and
//!   repeat marks at the end of a line ("x2", "(2x)") are removed.
//! - A verse longer than [`MAX_LINES_PER_SLIDE`] lines is split into slides
//!   of even length.

use crate::ImportedSong;
use sw_core::chords::{self, is_chord, is_chord_line};
use sw_core::lyrics::{SectionKind, SectionLabel};

/// The most lines on one slide: a longer verse is split in even parts.
pub const MAX_LINES_PER_SLIDE: usize = 4;

/// Sets out pasted lyrics as a song. Never fails: text it doesn't
/// recognise is kept as lyrics.
///
/// The title is the one found in the text or, failing that, the first line
/// of the lyrics (trimmed of punctuation), as songs are often known by it.
pub fn tidy(text: &str) -> ImportedSong {
    let mut details = Details::default();
    let lines = read_lines(text, &mut details);
    let parts = group(&lines);
    let (sections, order) = resolve(parts);

    let first_line = sections
        .iter()
        .flat_map(|section| section.stanzas.iter().flatten())
        .next()
        .map(|line| title_from_line(line))
        .unwrap_or_default();
    let (lyrics, arrangement) = write(&sections, &order);
    let chords = if details.chords {
        chord_sheet(&details.sheet)
    } else {
        String::new()
    };

    ImportedSong {
        title: if details.title.is_empty() {
            first_line
        } else {
            details.title
        },
        author: details.author,
        copyright: details.copyright,
        ccli_number: details.ccli,
        lyrics,
        arrangement,
        chords,
        source: String::new(),
    }
}

/// The pasted lines kept for the chord sheet, set out with the chords
/// above the words, without runs of blank lines.
fn chord_sheet(lines: &[String]) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for line in lines {
        if line.trim().is_empty() && kept.last().is_none_or(|last| last.trim().is_empty()) {
            continue;
        }
        kept.push(line);
    }
    chords::normalize(&kept.join("\n"))
}

/// Song details found among the lines.
#[derive(Default)]
struct Details {
    title: String,
    author: String,
    copyright: String,
    ccli: String,
    /// The lines as pasted, spacing kept, for the chord sheet: everything
    /// but the song's details.
    sheet: Vec<String>,
    /// Whether the paste had chords in it.
    chords: bool,
}

/// One line, once read.
#[derive(Debug, PartialEq)]
enum Line {
    Blank,
    Text(String),
    /// A section name: the label, or `None` for one we can't name.
    Heading(Option<SectionLabel>),
}

// ---------------------------------------------------------------------------
// Reading lines

fn read_lines(text: &str, details: &mut Details) -> Vec<Line> {
    let text = clean_chars(text);
    let raw: Vec<String> = text.lines().map(collapse_spaces).collect();
    let originals: Vec<&str> = text.lines().map(str::trim_end).collect();
    let last_text = raw.iter().rposition(|line| !line.is_empty());

    let mut out: Vec<Line> = Vec::new();
    let mut seen_text = false;
    for (index, line) in raw.iter().enumerate() {
        let mut line = line.replace("You might also like", "");
        if Some(index) == last_text {
            line = strip_embed(&line);
        }
        let line = line.trim();
        if line.is_empty() {
            out.push(Line::Blank);
            details.sheet.push(String::new());
            continue;
        }
        if take_detail(line, seen_text, details) {
            continue;
        }
        details.sheet.push(originals[index].to_owned());
        if is_chord_line(line) {
            details.chords = true;
            continue;
        }
        if strip_inline_chords(line) != collapse_spaces(line) {
            details.chords = true;
        }
        let line = strip_inline_chords(line);
        if let Some((label, _)) = heading(&line) {
            out.push(Line::Heading(label));
            continue;
        }
        if let Some((label, rest)) = heading_then_text(&line) {
            out.push(Line::Heading(Some(label)));
            out.push(Line::Text(rest));
            seen_text = true;
            continue;
        }
        let starts_stanza = matches!(out.last(), None | Some(Line::Blank | Line::Heading(_)));
        if starts_stanza && let Some((number, rest)) = numbered_verse(&line) {
            out.push(Line::Heading(Some(SectionLabel::new(
                SectionKind::Verse,
                Some(number),
            ))));
            if !rest.is_empty() {
                out.push(Line::Text(rest));
                seen_text = true;
            }
            continue;
        }
        let line = strip_repeat_marks(&line);
        if !line.is_empty() {
            out.push(Line::Text(line));
            seen_text = true;
        }
    }
    out
}

/// Line endings, spaces and invisible characters as plain text has them.
/// The joiners (U+200C, U+200D) stay: Indian scripts need them.
fn clean_chars(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    text.chars()
        .filter_map(|c| match c {
            '\r' | '\u{2028}' | '\u{2029}' | '\u{85}' => Some('\n'),
            '\t' | '\u{a0}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' => {
                Some(' ')
            }
            '\u{200b}' | '\u{feff}' | '\u{ad}' | '\u{2060}' | '\u{200e}' | '\u{200f}' => None,
            c => Some(c),
        })
        .collect()
}

fn collapse_spaces(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Genius ends its lyrics with "Embed", often glued on: "…me3Embed".
fn strip_embed(line: &str) -> String {
    match line.strip_suffix("Embed") {
        Some(rest) => rest
            .trim_end_matches(|c: char| c.is_ascii_digit())
            .to_owned(),
        None => line.to_owned(),
    }
}

/// Lines from the page around the lyrics, which say nothing on a slide.
const JUNK: &[&str] = &[
    "lyrics",
    "song lyrics",
    "full lyrics",
    "the lyrics",
    "embed",
    "translate",
    "translate to english",
    "show translation",
    "see translation",
    "translation",
    "translations",
    "show more",
    "show less",
    "see more",
    "see less",
    "read more",
    "more lyrics",
    "report",
    "report a problem",
    "report lyrics",
    "share",
    "print",
    "copy",
    "copy lyrics",
    "advertisement",
    "feedback",
    "videos",
    "people also search for",
    "people also ask",
    "other recordings of this song",
    "listen on spotify",
    "apple music",
    "youtube music",
    "music video",
    "similar songs",
    "related songs",
    "see all",
    "view all",
    "download",
    "download mp3",
    "download ppt",
    "download pdf",
    "all rights reserved",
    "musixmatch",
    "lyricfind",
];

/// Starts of lines from the page.
const JUNK_STARTS: &[&str] = &[
    "source:",
    "lyrics powered by",
    "powered by",
    "lyrics licensed",
    "lyrics provided by",
    "lyrics last updated",
    "last updated",
    "get tickets",
    "for use solely with the songselect",
    "ccli license",
    "ccli licence",
    "submitted by",
    "posted by",
    "uploaded by",
    "sponsored",
];

/// Keys before a colon that name the writer.
const AUTHOR_KEYS: &[&str] = &[
    "songwriter",
    "songwriters",
    "writer",
    "writers",
    "written by",
    "words and music by",
    "words & music by",
    "lyrics and music by",
    "lyrics & music by",
    "lyrics and music",
    "lyrics & music",
    "words by",
    "music by",
    "lyrics by",
    "lyricist",
    "lyricists",
    "lyrics",
    "words",
    "author",
    "authors",
    "composer",
    "composers",
    "composed by",
];

/// Keys before a colon that name the song.
const TITLE_KEYS: &[&str] = &[
    "title",
    "song",
    "song title",
    "song name",
    "பாடல்",
    "गीत",
    "गाना",
    "ਗੀਤ",
    "ગીત",
    "పాట",
    "ಹಾಡು",
    "ഗാനം",
    "গান",
    "ଗୀତ",
];

/// Keys before a colon for details a slide doesn't show.
const OTHER_KEYS: &[&str] = &[
    "artist",
    "artists",
    "singer",
    "singers",
    "sung by",
    "vocals",
    "album",
    "movie",
    "released",
    "release date",
    "genre",
    "genres",
    "label",
    "language",
    "key",
    "tempo",
    "time",
    "bpm",
    "year",
    "duration",
    "category",
    "scripture",
    "theme",
    "themes",
    "topics",
    "tags",
    "views",
    "added",
    "music",
];

/// Takes the song's details and the page's own text out of the lyrics.
/// Returns true if the line is not a lyric.
fn take_detail(line: &str, seen_text: bool, details: &mut Details) -> bool {
    let lower = line.to_lowercase();
    let bare = lower.trim_matches(|c: char| !c.is_alphanumeric());

    if JUNK.contains(&bare) || JUNK_STARTS.iter().any(|start| lower.starts_with(start)) {
        return true;
    }
    if lower.contains("http://")
        || lower.contains("https://")
        || lower.contains("www.")
        || lower.ends_with("read more")
        || (lower.starts_with("see ") && lower.ends_with(" live"))
    {
        return true;
    }

    // Genius: "12 ContributorsTranslationsEspañolGoodness of God Lyrics".
    if let Some(after) = contributors(line) {
        if let Some(title) = title_before_lyrics(after) {
            set(&mut details.title, title);
        }
        return true;
    }
    if !seen_text && let Some(title) = title_before_lyrics(line) {
        set(&mut details.title, title);
        return true;
    }

    // CCLI: the song's number, not the church's licence.
    if let Some(rest) = lower.strip_prefix("ccli") {
        let rest = rest.trim_start();
        if rest.starts_with("song")
            || rest.starts_with('#')
            || rest.starts_with("number")
            || rest.starts_with("no")
            || rest.starts_with(':')
        {
            let digits: String = rest.chars().filter(char::is_ascii_digit).collect();
            if !digits.is_empty() {
                set(&mut details.ccli, digits);
            }
            return true;
        }
    }

    // Copyright.
    // "Lyrics © …", "Goodness of God lyrics © …".
    let copyright = match line.find('©') {
        Some(at) if lower[..at].trim_end().ends_with("lyrics") => &line[at..],
        _ => line,
    };
    let copy_lower = copyright.to_lowercase();
    if copyright.starts_with('©')
        || copyright.starts_with('℗')
        || copy_lower.starts_with("copyright")
        || (copy_lower.starts_with("(c)")
            && copyright[3..]
                .trim_start()
                .starts_with(|c: char| c.is_ascii_digit()))
    {
        set(&mut details.copyright, copyright.to_owned());
        return true;
    }

    // "Written by …", "Words and Music by …" with no colon.
    for key in AUTHOR_KEYS.iter().filter(|key| key.ends_with(" by")) {
        if let Some(rest) = lower.strip_prefix(key).filter(|rest| rest.starts_with(' ')) {
            let name = &line[line.len() - rest.len()..];
            add_author(details, name.trim());
            return true;
        }
    }

    // "Key: value".
    if let Some((key, value)) = line.split_once([':', '：']) {
        let key = key.trim().to_lowercase();
        let value = value.trim();
        if !value.is_empty() && key.split_whitespace().count() <= 4 {
            if AUTHOR_KEYS.contains(&key.as_str()) {
                add_author(details, value);
                return true;
            }
            if TITLE_KEYS.contains(&key.as_str()) {
                set(&mut details.title, value.to_owned());
                return true;
            }
            if OTHER_KEYS.contains(&key.as_str()) {
                return true;
            }
        }
    }
    false
}

fn set(field: &mut String, value: String) {
    if field.is_empty() {
        value.trim().clone_into(field);
    }
}

/// "Brian Johnson / Ed Cash" → "Brian Johnson, Ed Cash", added to any
/// author already found.
fn add_author(details: &mut Details, names: &str) {
    let names = names
        .split(" / ")
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(", ");
    if names.is_empty() || details.author.contains(&names) {
        return;
    }
    if !details.author.is_empty() {
        details.author.push_str(", ");
    }
    details.author.push_str(&names);
}

/// The rest of Genius's "12 Contributors…" header line.
fn contributors(line: &str) -> Option<&str> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = line[digits..].trim_start();
    rest.strip_prefix("Contributors")
        .or_else(|| rest.strip_prefix("Contributor"))
}

/// Languages Genius lists before the title when a song has translations.
const GENIUS_LANGUAGES: &[&str] = &[
    "English",
    "Español",
    "Português",
    "Français",
    "Deutsch",
    "Italiano",
    "Русский",
    "Türkçe",
    "Polski",
    "Nederlands",
    "Svenska",
    "Tagalog",
    "Română",
    "Українська",
    "한국어",
    "日本語",
    "中文",
    "Bahasa Indonesia",
    "हिन्दी",
    "Kiswahili",
    "العربية",
    "עברית",
    "Ελληνικά",
    "Magyar",
    "Čeština",
    "Suomi",
    "Norsk",
    "Dansk",
    "Tiếng Việt",
    "ไทย",
];

/// "Goodness of God Lyrics" → "Goodness of God"; also with an artist after
/// it ("Lyrics - Bethel Music") and Genius's translation list before it.
fn title_before_lyrics(line: &str) -> Option<String> {
    let mut line = line.trim();
    if let Some(rest) = line.strip_prefix("Translations") {
        line = rest;
        while let Some(language) = GENIUS_LANGUAGES.iter().find(|l| line.starts_with(*l)) {
            line = &line[language.len()..];
        }
    }
    let lower = line.to_lowercase();
    let at = lower.rfind(" lyrics")?;
    let after = lower[at + " lyrics".len()..].trim();
    let artist_after = after.is_empty()
        || after.starts_with('-')
        || after.starts_with('–')
        || after.starts_with('|')
        || after.starts_with("by ");
    let title = line[..at].trim().trim_end_matches(['-', '–', '|']).trim();
    (artist_after && !title.is_empty() && title.chars().count() <= 80).then(|| {
        title
            .trim_matches('"')
            .trim_matches('“')
            .trim_matches('”')
            .to_owned()
    })
}

/// Chords in square brackets inside a line ("Amazing [G]grace") go.
fn strip_inline_chords(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']') else {
            break;
        };
        let inner = &rest[open + 1..open + close];
        out.push_str(&rest[..open]);
        if !is_chord(inner)
            || rest[..open].trim().is_empty() && rest[open + close + 1..].trim().is_empty()
        {
            out.push_str(&rest[open..=open + close]);
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    collapse_spaces(&out)
}

// ---------------------------------------------------------------------------
// Section names

/// Words for sections, mapped to the English names Aradhana knows. Those of
/// India: the pallavi is the refrain, the anupallavi follows it, and the
/// charanams (antaras in Hindi) are the verses.
const SECTION_WORDS: &[(&str, &str)] = &[
    ("stanza", "Verse"),
    ("hook", "Chorus"),
    ("pallavi", "Chorus"),
    ("anupallavi", "Pre-Chorus"),
    ("anu pallavi", "Pre-Chorus"),
    ("charanam", "Verse"),
    ("charanamu", "Verse"),
    ("charana", "Verse"),
    ("saranam", "Verse"),
    ("sharanam", "Verse"),
    ("antara", "Verse"),
    ("antra", "Verse"),
    ("mukhda", "Chorus"),
    ("mukhada", "Chorus"),
    ("sthayi", "Chorus"),
    // Tamil
    ("பல்லவி", "Chorus"),
    ("அனுபல்லவி", "Pre-Chorus"),
    ("சரணம்", "Verse"),
    ("கோரஸ்", "Chorus"),
    // Hindi, Marathi
    ("अंतरा", "Verse"),
    ("अन्तरा", "Verse"),
    ("मुखड़ा", "Chorus"),
    ("मुखडा", "Chorus"),
    ("स्थायी", "Chorus"),
    ("कोरस", "Chorus"),
    // Telugu
    ("పల్లవి", "Chorus"),
    ("అనుపల్లవి", "Pre-Chorus"),
    ("చరణం", "Verse"),
    ("చరణము", "Verse"),
    ("కోరస్", "Chorus"),
    // Kannada
    ("ಪಲ್ಲವಿ", "Chorus"),
    ("ಅನುಪಲ್ಲವಿ", "Pre-Chorus"),
    ("ಚರಣ", "Verse"),
    ("ಚರಣಂ", "Verse"),
    ("ಕೋರಸ್", "Chorus"),
    // Malayalam
    ("പല്ലവി", "Chorus"),
    ("അനുപല്ലവി", "Pre-Chorus"),
    ("ചരണം", "Verse"),
    ("കോറസ്", "Chorus"),
    // Bengali, Assamese
    ("স্থায়ী", "Chorus"),
    ("অন্তরা", "Verse"),
    ("কোরাস", "Chorus"),
    // Punjabi
    ("ਅੰਤਰਾ", "Verse"),
    ("ਕੋਰਸ", "Chorus"),
    // Gujarati
    ("અંતરો", "Verse"),
    ("અંતરા", "Verse"),
    ("કોરસ", "Chorus"),
    // Odia
    ("ଘୋଷା", "Chorus"),
    ("ପଦ", "Verse"),
];

const NUMBER_WORDS: &[&str] = &[
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];
const ORDINALS: &[&str] = &[
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
];

/// A line that is only a section name, in any of the usual spellings.
/// Returns the label (a name in square brackets that we don't know, such
/// as `[Spontaneous]`, keeps its own name) and whether it asks for a repeat.
fn heading(line: &str) -> Option<(Option<SectionLabel>, bool)> {
    let trimmed = line.trim();
    let (inner, bracket) = unwrap_brackets(trimmed);
    let colon = bracket.is_none() && trimmed.ends_with([':', '：']);
    // "- Pallavi": a repeat, as Indian song sites write it.
    let mut name = inner
        .trim_end_matches([':', '：'])
        .trim_start_matches(['-', '–', '—', '*', '•'])
        .trim();

    // Genius names the singer: "[Verse 1: Brian Johnson]".
    if bracket.is_some()
        && let Some((before, _)) = name.split_once(':')
    {
        name = before.trim();
    }
    let (name, repeat) = strip_repeat_word(name);
    let name = strip_repeat_marks(&name);
    if name.is_empty() || name.chars().count() > 30 {
        return None;
    }

    if let Some(label) = known_section(&name) {
        let short = name.chars().filter(|c| c.is_alphabetic()).count() < 3;
        // A bare "I" or "C" is a lyric; "V1:" or "[C]" is a name.
        if !short || bracket.is_some() || colon || name.chars().any(|c| c.is_ascii_digit()) {
            // A plain line such as "Chorus 2" may not be very long.
            if bracket.is_some() || colon || trimmed.len() <= 40 {
                return Some((Some(label), repeat));
            }
        }
        return None;
    }
    // Unknown names count only in square or curly brackets: a line in
    // round brackets is usually sung ("(Hallelujah)").
    if matches!(bracket, Some('[' | '{'))
        && name.split_whitespace().count() <= 4
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " -'&".contains(c))
    {
        return Some((Some(SectionLabel::parse(&name)), repeat));
    }
    None
}

/// "Chorus: Nandri nandri" → the chorus, and its first line.
fn heading_then_text(line: &str) -> Option<(SectionLabel, String)> {
    let (name, rest) = line.split_once([':', '：'])?;
    let rest = rest.trim();
    if rest.is_empty() || name.chars().count() > 20 {
        return None;
    }
    let label = known_section(name.trim())?;
    let letters = name.chars().filter(|c| c.is_alphabetic()).count();
    (letters >= 3 || name.chars().any(|c| c.is_ascii_digit()))
        .then(|| (label, strip_repeat_marks(rest)))
}

/// The text inside brackets that wrap the whole line, and the bracket.
fn unwrap_brackets(line: &str) -> (&str, Option<char>) {
    for (open, close) in [('[', ']'), ('(', ')'), ('{', '}')] {
        if let Some(inner) = line.strip_prefix(open).and_then(|l| l.strip_suffix(close))
            && !inner.contains([open, close])
        {
            return (inner.trim(), Some(open));
        }
    }
    (line, None)
}

/// "Repeat Chorus", "Chorus again", "Rpt: C" → ("Chorus", true).
fn strip_repeat_word(name: &str) -> (String, bool) {
    let lower = name.to_lowercase();
    for word in ["repeat", "rpt", "rep.", "sing"] {
        if let Some(rest) = lower.strip_prefix(word)
            && rest.starts_with([' ', ':', '-'])
        {
            let rest = &name[name.len() - rest.len()..];
            return (rest.trim_start_matches([' ', ':', '-']).to_owned(), true);
        }
    }
    if let Some(rest) = lower.strip_suffix(" again") {
        return (name[..rest.len()].to_owned(), true);
    }
    (name.to_owned(), false)
}

/// The label for a section name, in English or in a language of India.
fn known_section(name: &str) -> Option<SectionLabel> {
    let name = ascii_digits(name);
    let name = name.trim().trim_end_matches(['.', '-', ':']).trim();
    let lower = name.to_lowercase();

    // Words for sections, then any number.
    for (word, english) in SECTION_WORDS {
        if let Some(rest) = lower.strip_prefix(word) {
            let rest = rest.trim_start_matches([' ', '-', '.', ':']);
            if rest.is_empty() || rest.chars().all(|c| c.is_ascii_digit()) {
                return Some(SectionLabel::parse(&format!("{english} {rest}")));
            }
        }
    }

    // "Verse One", "First Verse".
    let words: Vec<&str> = lower.split_whitespace().collect();
    let name = match words.as_slice() {
        [kind, number] if NUMBER_WORDS.contains(number) => {
            let n = NUMBER_WORDS.iter().position(|w| w == number).unwrap_or(0) + 1;
            format!("{kind} {n}")
        }
        [ordinal, kind] if ORDINALS.contains(ordinal) => {
            let n = ORDINALS.iter().position(|w| w == ordinal).unwrap_or(0) + 1;
            format!("{kind} {n}")
        }
        _ => name.to_owned(),
    };
    let label = SectionLabel::parse(&name);
    (label.kind != SectionKind::Other).then_some(label)
}

/// "1." or "1)" starting a verse, as hymn sites number them: the number
/// and the rest of the line.
fn numbered_verse(line: &str) -> Option<(u32, String)> {
    let line = ascii_digits(line);
    let digits: String = line.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() || digits.len() > 2 {
        return None;
    }
    let rest = &line[digits.len()..];
    let rest = rest.strip_prefix(['.', ')'])?;
    if !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    let number: u32 = digits.parse().ok()?;
    (1..=30)
        .contains(&number)
        .then(|| (number, strip_repeat_marks(rest.trim())))
}

/// The digits of India's scripts as ASCII digits.
fn ascii_digits(text: &str) -> String {
    text.chars()
        .map(|c| {
            let code = c as u32;
            if (0x0900..0x0D80).contains(&code) && (0x66..=0x6F).contains(&(code & 0x7F)) {
                char::from(b'0' + (code & 0x7F) as u8 - 0x66)
            } else {
                c
            }
        })
        .collect()
}

/// "Jesus loves me (x2)" → "Jesus loves me": repeat marks at the end of a
/// line, which the singers don't need to see.
fn strip_repeat_marks(line: &str) -> String {
    let mut line = line.trim();
    loop {
        let before = line;
        if line.ends_with(')') {
            if let Some(open) = line.rfind('(')
                && is_repeat_mark(&line[open + 1..line.len() - 1], true)
            {
                line = line[..open].trim_end();
            }
        } else if let Some((rest, last)) = line.rsplit_once(' ') {
            if is_repeat_mark(last, false) {
                line = rest.trim_end();
            }
        } else if is_repeat_mark(line, false) {
            line = "";
        }
        line = line.trim_end_matches([' ', '-', '–']);
        if line == before {
            return line.to_owned();
        }
    }
}

/// "x2", "2x", "×3", "*2"; in brackets also "2", "repeat", "twice".
fn is_repeat_mark(mark: &str, bracketed: bool) -> bool {
    let mark: String = mark
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let number =
        |text: &str| (1..=2).contains(&text.len()) && text.chars().all(|c| c.is_ascii_digit());
    let times = mark.strip_prefix(['x', '×', '*']).is_some_and(number)
        || mark.strip_suffix(['x', '×']).is_some_and(number)
        || mark.strip_suffix("times").is_some_and(number);
    if times {
        return true;
    }
    bracketed
        && (number(&mark)
            || mark == "twice"
            || ["repeat", "rpt", "rep"].iter().any(|word| {
                mark.strip_prefix(word).is_some_and(|rest| {
                    rest.is_empty()
                        || rest.strip_prefix(['x', '×']).is_some_and(number)
                        || rest.strip_suffix(['x', '×']).is_some_and(number)
                })
            }))
}

/// The first line of the lyrics as a title: "Nandri, nandri," → "Nandri, nandri".
fn title_from_line(line: &str) -> String {
    let title = line.trim_end_matches(|c: char| ",.;:!?…-–".contains(c) || c.is_whitespace());
    if title.chars().count() > 60 {
        let cut: String = title.chars().take(60).collect();
        match cut.rsplit_once(' ') {
            Some((words, _)) => words.trim_end_matches([',', ';']).to_owned(),
            None => cut,
        }
    } else {
        title.to_owned()
    }
}

// ---------------------------------------------------------------------------
// Sections

/// A section as written in the text, before repeats are found.
struct Part {
    label: Option<SectionLabel>,
    named: bool,
    stanzas: Vec<Vec<String>>,
}

impl Part {
    fn new(label: Option<SectionLabel>, named: bool) -> Self {
        Self {
            label,
            named,
            stanzas: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.stanzas.is_empty()
    }
}

/// Groups the lines into sections and stanzas.
fn group(lines: &[Line]) -> Vec<Part> {
    // Some pages put a blank line after every line: then only two or more
    // blank lines end a verse (and with none, nothing does).
    let (mut together, mut single, mut double) = (0, 0, 0);
    let mut blanks: Option<usize> = None;
    for line in lines {
        match line {
            Line::Blank => blanks = blanks.map(|n| n + 1),
            Line::Text(_) => {
                match blanks {
                    Some(0) => together += 1,
                    Some(1) => single += 1,
                    Some(_) => double += 1,
                    None => {}
                }
                blanks = Some(0);
            }
            Line::Heading(_) => blanks = None,
        }
    }
    let spaced = single >= 3 && together * 4 <= single && single > double;
    let breaks_at = match (spaced, double) {
        (false, _) => 1,
        (true, 0) => usize::MAX,
        (true, _) => 2,
    };

    let mut parts = vec![Part::new(None, false)];
    let mut stanza: Vec<String> = Vec::new();
    let mut blank_run = 0;
    for line in lines {
        let part = parts.last_mut().expect("there is always a part");
        match line {
            Line::Blank => blank_run += 1,
            Line::Text(text) => {
                if blank_run >= breaks_at && !stanza.is_empty() {
                    part.stanzas.push(std::mem::take(&mut stanza));
                }
                blank_run = 0;
                stanza.push(text.clone());
            }
            Line::Heading(label) => {
                if !stanza.is_empty() {
                    part.stanzas.push(std::mem::take(&mut stanza));
                }
                blank_run = 0;
                parts.push(Part::new(label.clone(), true));
            }
        }
    }
    if !stanza.is_empty() {
        parts.last_mut().expect("a part").stanzas.push(stanza);
    }
    parts.retain(|part| part.named || !part.is_empty());

    // With no section names at all, each verse is a section of its own.
    if parts.iter().all(|part| !part.named) {
        parts = parts
            .into_iter()
            .flat_map(|part| part.stanzas)
            .map(|stanza| Part {
                stanzas: vec![stanza],
                ..Part::new(None, false)
            })
            .collect();
    }
    parts
}

/// A section of the finished song.
struct Section {
    label: Option<SectionLabel>,
    stanzas: Vec<Vec<String>>,
    /// The words alone, to recognise the section written out again.
    key: String,
}

/// Finds the sections sung again, and names any without a name. Returns
/// the sections and the order they are sung in (indexes into them).
fn resolve(parts: Vec<Part>) -> (Vec<Section>, Vec<usize>) {
    let named = parts.iter().any(|part| part.named);
    let mut sections: Vec<Section> = Vec::new();
    let mut order = Vec::new();

    for part in parts {
        if part.is_empty() {
            // "Chorus" again with no words, or "Repeat Chorus": sing the
            // last section it names.
            if let Some(token) = &part.label {
                let earlier = sections.iter().rposition(|s| {
                    s.label
                        .as_ref()
                        .is_some_and(|label| same_section(label, token))
                });
                if let Some(index) = earlier {
                    order.push(index);
                }
            }
            continue;
        }
        // A line of a section's first words ("- Nandri nandri…") means
        // "sing it again", as Indian song sites write it: the words before
        // it and after it are sections of their own.
        let mut label = part.label;
        let mut run: Vec<Vec<String>> = Vec::new();
        for stanza in part.stanzas {
            match cue(&stanza, &sections) {
                Some(index) => {
                    add_section(
                        &mut sections,
                        &mut order,
                        label.take(),
                        std::mem::take(&mut run),
                    );
                    order.push(index);
                }
                None => run.push(stanza),
            }
        }
        add_section(&mut sections, &mut order, label, run);
    }

    if named {
        number_alike(&mut sections);
        // Words before the first name, in a song whose verses start at 2,
        // are verse 1.
        let verse = |n| {
            sections.iter().any(|s| {
                s.label
                    .as_ref()
                    .is_some_and(|l| l.kind == SectionKind::Verse && l.number == Some(n))
            })
        };
        if sections.first().is_some_and(|s| s.label.is_none()) && verse(2) && !verse(1) {
            sections[0].label = Some(SectionLabel::new(SectionKind::Verse, Some(1)));
        }
    } else if sections.len() > 1 {
        name_sections(&mut sections, &order);
    }
    (sections, order)
}

/// Adds a section to the song, or, if it is one already there written out
/// again, sings that one again.
fn add_section(
    sections: &mut Vec<Section>,
    order: &mut Vec<usize>,
    label: Option<SectionLabel>,
    stanzas: Vec<Vec<String>>,
) {
    if stanzas.is_empty() {
        return;
    }
    let key = words_key(&stanzas);
    let same = sections.iter().position(|s| {
        s.key == key
            && match (&s.label, &label) {
                (Some(a), Some(b)) => a.kind == b.kind,
                _ => true,
            }
    });
    match same {
        Some(index) => order.push(index),
        None => {
            order.push(sections.len());
            sections.push(Section {
                label,
                stanzas,
                key,
            });
        }
    }
}

/// The section a one-line stanza calls for again by its first words:
/// "- நன்றி நன்றி", "Nandri nandri…", or the first line whole.
fn cue(stanza: &[String], sections: &[Section]) -> Option<usize> {
    let [line] = stanza else {
        return None;
    };
    let dashed = line.starts_with(['-', '–', '—', '*', '•']);
    let words = line
        .trim_start_matches(['-', '–', '—', '*', '•', ' '])
        .trim_end_matches(['.', '…', ' ']);
    let key = words_key(&[vec![words.to_owned()]]);
    if key.chars().count() < 3 {
        return None;
    }
    sections.iter().position(|section| {
        let first = section.stanzas.first().and_then(|s| s.first());
        let first_key = first.map(|line| words_key(&[vec![line.clone()]]));
        let is_start = first_key.is_some_and(|first| first.starts_with(&key));
        // A line that is the whole section's words is the section itself.
        is_start && (dashed || line.ends_with(['.', '…']) || key != section.key)
    })
}

/// Whether a section name, written again, means this section.
fn same_section(label: &SectionLabel, again: &SectionLabel) -> bool {
    if label.kind == SectionKind::Other {
        label.name.eq_ignore_ascii_case(&again.name)
    } else {
        label.matches(again) || label.kind == again.kind
    }
}

/// The words of a section alone: no case, spaces or punctuation.
fn words_key(stanzas: &[Vec<String>]) -> String {
    stanzas
        .iter()
        .flatten()
        .flat_map(|line| line.chars())
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Two different sections both called "Verse" become Verse 1 and Verse 2.
fn number_alike(sections: &mut [Section]) {
    let kinds: Vec<SectionKind> = sections
        .iter()
        .filter_map(|s| s.label.as_ref().map(|l| l.kind))
        .collect();
    for kind in [
        SectionKind::Verse,
        SectionKind::Chorus,
        SectionKind::PreChorus,
        SectionKind::Bridge,
    ] {
        let of_kind = kinds.iter().filter(|k| **k == kind).count();
        let unnumbered = sections.iter().all(|s| {
            s.label
                .as_ref()
                .is_none_or(|l| l.kind != kind || l.number.is_none())
        });
        if of_kind > 1 && unnumbered {
            let mut n = 0;
            for section in sections.iter_mut() {
                if section.label.as_ref().is_some_and(|l| l.kind == kind) {
                    n += 1;
                    section.label = Some(SectionLabel::new(kind, Some(n)));
                }
            }
        }
    }
}

/// Names sections in lyrics that had no names: a section sung more than
/// once is the chorus, the others are verses, numbered in order.
fn name_sections(sections: &mut [Section], order: &[usize]) {
    let sung = |index: usize| order.iter().filter(|i| **i == index).count();
    let repeated: Vec<usize> = (0..sections.len()).filter(|i| sung(*i) > 1).collect();
    let mut verse = 0;
    for (index, section) in sections.iter_mut().enumerate() {
        section.label = Some(match repeated.iter().position(|i| *i == index) {
            Some(n) if repeated.len() > 1 => {
                SectionLabel::new(SectionKind::Chorus, Some(n as u32 + 1))
            }
            Some(_) => SectionLabel::new(SectionKind::Chorus, None),
            None => {
                verse += 1;
                SectionLabel::new(SectionKind::Verse, Some(verse))
            }
        });
    }
}

// ---------------------------------------------------------------------------
// Writing

/// The lyrics with section tags, and the order if a section is sung again.
fn write(sections: &[Section], order: &[usize]) -> (String, String) {
    let in_order = order.iter().copied().eq(0..sections.len());
    let shortcuts: Option<Vec<String>> = sections
        .iter()
        .map(|s| s.label.as_ref().and_then(SectionLabel::shortcut))
        .collect();
    let distinct = shortcuts
        .as_ref()
        .is_some_and(|all| all.iter().enumerate().all(|(i, s)| !all[..i].contains(s)));

    let (written, arrangement): (Vec<usize>, String) = if in_order {
        (order.to_vec(), String::new())
    } else if let (Some(shortcuts), true) = (&shortcuts, distinct) {
        let arrangement = order
            .iter()
            .map(|i| shortcuts[*i].as_str())
            .collect::<Vec<_>>()
            .join(" ");
        ((0..sections.len()).collect(), arrangement)
    } else {
        // Sections that can't be named in an order are written out again.
        (order.to_vec(), String::new())
    };

    let mut lines: Vec<String> = Vec::new();
    for index in written {
        let section = &sections[index];
        if !lines.is_empty() {
            lines.push(String::new());
        }
        if let Some(label) = &section.label {
            lines.push(format!("[{}]", label.name));
        }
        let mut first = true;
        for stanza in &section.stanzas {
            for slide in split_slides(stanza) {
                if !first {
                    lines.push(String::new());
                }
                first = false;
                lines.extend(slide.iter().cloned());
            }
        }
    }
    (lines.join("\n"), arrangement)
}

/// A verse longer than [`MAX_LINES_PER_SLIDE`] in even slides: 6 lines as
/// 3 + 3, 8 as 4 + 4, 10 as 4 + 3 + 3.
fn split_slides(stanza: &[String]) -> Vec<&[String]> {
    if stanza.len() <= MAX_LINES_PER_SLIDE {
        return vec![stanza];
    }
    let count = stanza.len().div_ceil(MAX_LINES_PER_SLIDE);
    let (size, extra) = (stanza.len() / count, stanza.len() % count);
    let mut slides = Vec::with_capacity(count);
    let mut start = 0;
    for n in 0..count {
        let len = size + usize::from(n < extra);
        slides.push(&stanza[start..start + len]);
        start += len;
    }
    slides
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_with_musixmatch_details() {
        let pasted = "I love You Lord\nOh Your mercy never fails me\nAll my days\nI've been held in Your hands\n\nWith my life laid down\nI'm surrendered now\n\nAll my life You have been faithful\nAll my life You have been so, so good\nWith every breath that I am able\nOh, I will sing of the goodness of God\n\nI love Your voice\nYou have led me through the fire\n\nAll my life You have been faithful\nAll my life You have been so, so good\nWith every breath that I am able\nOh, I will sing of the goodness of God\n\nSource: Musixmatch\nSongwriters: Ed Cash / Jason Ingram / Ben Fielding\nGoodness of God lyrics © Capitol CMG Publishing";
        let song = tidy(pasted);
        assert_eq!(song.author, "Ed Cash, Jason Ingram, Ben Fielding");
        assert_eq!(song.title, "I love You Lord");
        assert!(song.lyrics.starts_with("[Verse 1]\nI love You Lord\n"));
        assert!(
            song.lyrics
                .contains("[Chorus]\nAll my life You have been faithful")
        );
        assert_eq!(song.arrangement, "V1 V2 C V3 C");
        assert!(!song.lyrics.contains("Musixmatch"));
        assert_eq!(
            song.lyrics
                .matches("All my life You have been faithful")
                .count(),
            1
        );
    }

    #[test]
    fn genius_with_its_extra_text() {
        let pasted = "12 ContributorsTranslationsEspañolGoodness of God Lyrics\n\"Goodness of God\" is a song about God's faithfulness… Read More\n[Verse 1: Jenn Johnson]\nI love You, Lord\nFor Your mercy never failed me\nYou might also like\n[Chorus]\nAll my life You have been faithful\nAll my life You have been so, so good\n\n[Verse 2]\nI love Your voice\n[Chorus]\nAll my life You have been faithful\nAll my life You have been so, so good3Embed";
        let song = tidy(pasted);
        assert_eq!(song.title, "Goodness of God");
        assert_eq!(
            song.lyrics,
            "[Verse 1]\nI love You, Lord\nFor Your mercy never failed me\n\n[Chorus]\nAll my life You have been faithful\nAll my life You have been so, so good\n\n[Verse 2]\nI love Your voice"
        );
        assert_eq!(song.arrangement, "V1 C V2 C");
    }

    #[test]
    fn a_blank_line_after_every_line() {
        let pasted = "Amazing grace\n\nhow sweet the sound\n\nthat saved a wretch\n\nlike me\n\n\nI once was lost\n\nbut now am found";
        let song = tidy(pasted);
        assert_eq!(
            song.lyrics,
            "[Verse 1]\nAmazing grace\nhow sweet the sound\nthat saved a wretch\nlike me\n\n[Verse 2]\nI once was lost\nbut now am found"
        );
    }

    #[test]
    fn tamil_song_with_pallavi_and_charanam() {
        let pasted = "பாடல்: நன்றி\nwww.tamilsongs.example\n\nபல்லவி\nநன்றி நன்றி இயேசுவே\nநன்றி நன்றி ராஜனே (2)\n\nசரணம் 1\nஎன்னை மீட்டவரே\nஎன்றும் காப்பவரே\n\n- பல்லவி\n\nசரணம் 2\nஉம்மைப் பாடுவேன்\nஉம்மைப் போற்றுவேன்\n\n- நன்றி நன்றி\n\nShare";
        let song = tidy(pasted);
        assert_eq!(song.title, "நன்றி");
        assert_eq!(
            song.lyrics,
            "[Chorus]\nநன்றி நன்றி இயேசுவே\nநன்றி நன்றி ராஜனே\n\n[Verse 1]\nஎன்னை மீட்டவரே\nஎன்றும் காப்பவரே\n\n[Verse 2]\nஉம்மைப் பாடுவேன்\nஉம்மைப் போற்றுவேன்"
        );
        assert_eq!(song.arrangement, "C V1 C V2 C");
    }

    #[test]
    fn names_in_many_spellings() {
        let heading = |line: &str| heading(line).and_then(|(label, _)| label).map(|l| l.name);
        assert_eq!(
            heading("[Verse 1: Brian Johnson]").as_deref(),
            Some("Verse 1")
        );
        assert_eq!(heading("Chorus:").as_deref(), Some("Chorus"));
        assert_eq!(heading("(Chorus x2)").as_deref(), Some("Chorus"));
        assert_eq!(heading("V1:").as_deref(), Some("Verse 1"));
        assert_eq!(heading("Verse One").as_deref(), Some("Verse 1"));
        assert_eq!(heading("Second Verse").as_deref(), Some("Verse 2"));
        assert_eq!(heading("Pallavi").as_deref(), Some("Chorus"));
        assert_eq!(heading("Anupallavi").as_deref(), Some("Pre-Chorus"));
        assert_eq!(heading("Charanam - 2").as_deref(), Some("Verse 2"));
        assert_eq!(heading("சரணம் ௨").as_deref(), Some("Verse 2"));
        assert_eq!(heading("अंतरा 1").as_deref(), Some("Verse 1"));
        assert_eq!(heading("పల్లవి").as_deref(), Some("Chorus"));
        assert_eq!(heading("Repeat Chorus").as_deref(), Some("Chorus"));
        assert_eq!(heading("I"), None, "a lyric");
        assert_eq!(heading("(Hallelujah)"), None, "a sung line");
        assert_eq!(heading("Bridge over troubled water"), None);
        assert_eq!(heading("[Spontaneous]").as_deref(), Some("Spontaneous"));
    }

    #[test]
    fn numbered_hymn_verses() {
        let pasted = "1. Amazing grace how sweet the sound\nThat saved a wretch like me\n\n2. 'Twas grace that taught my heart to fear\nAnd grace my fears relieved";
        let song = tidy(pasted);
        assert_eq!(
            song.lyrics,
            "[Verse 1]\nAmazing grace how sweet the sound\nThat saved a wretch like me\n\n[Verse 2]\n'Twas grace that taught my heart to fear\nAnd grace my fears relieved"
        );
        assert_eq!(
            tidy("10,000 reasons for my heart to find").lyrics,
            "10,000 reasons for my heart to find"
        );
    }

    #[test]
    fn chord_sheets_keep_their_chords_apart_from_the_lyrics() {
        let pasted = "Title: Amazing Grace\n\nVerse 1\nG          D/F#      Em\nAmazing grace how sweet the sound\n    C        G\nThat saved a [D]wretch like me";
        let song = tidy(pasted);
        assert_eq!(
            song.lyrics,
            "[Verse 1]\nAmazing grace how sweet the sound\nThat saved a wretch like me"
        );
        // The chords stay, spacing and all, for the musicians; the song's
        // details do not.
        assert_eq!(
            song.chords,
            "Verse 1\nG          D/F#      Em\nAmazing grace how sweet the sound\n    C        G\n             D\nThat saved a wretch like me"
        );
        assert_eq!(tidy("Amazing grace\nHow sweet").chords, "");
        assert!(is_chord_line("Am7  Bbmaj7  Dsus4  C/G"));
        assert!(!is_chord_line("Am I a soldier"));
        assert!(!is_chord_line("A"));
    }

    #[test]
    fn long_verses_become_even_slides() {
        let lines: Vec<String> = (1..=10).map(|n| format!("line {n}")).collect();
        let sizes: Vec<usize> = split_slides(&lines).iter().map(|s| s.len()).collect();
        assert_eq!(sizes, [4, 3, 3]);
        let sizes: Vec<usize> = split_slides(&lines[..6]).iter().map(|s| s.len()).collect();
        assert_eq!(sizes, [3, 3]);
        let song = tidy("[Chorus]\na\nb\nc\nd\ne\nf");
        assert_eq!(song.lyrics, "[Chorus]\na\nb\nc\n\nd\ne\nf");
    }

    #[test]
    fn details_and_repeat_marks() {
        let pasted = "Title: Way Maker\nWritten by Osinachi Okoro\nCCLI Song # 7115744\n© 2016 Integrity Music\n\nYou are here, moving in our midst x2\nI worship You (2x)\n\nWay maker, miracle worker (Repeat)";
        let song = tidy(pasted);
        assert_eq!(song.title, "Way Maker");
        assert_eq!(song.author, "Osinachi Okoro");
        assert_eq!(song.ccli_number, "7115744");
        assert_eq!(song.copyright, "© 2016 Integrity Music");
        assert_eq!(
            song.lyrics,
            "[Verse 1]\nYou are here, moving in our midst\nI worship You\n\n[Verse 2]\nWay maker, miracle worker"
        );
    }

    #[test]
    fn tagged_lyrics_stay_as_they_are() {
        let lyrics = "[Verse 1]\nAmazing grace\nhow sweet the sound\n\n[Chorus]\nMy chains are gone\n\n[Spontaneous]\nHallelujah";
        assert_eq!(tidy(lyrics).lyrics, lyrics);
        assert_eq!(tidy(&tidy(lyrics).lyrics).lyrics, lyrics);
        // An empty name of no section ("[Instrumental]") goes.
        assert_eq!(
            tidy("[Verse]\nAmazing grace\n\n[Instrumental]").lyrics,
            "[Verse]\nAmazing grace"
        );
    }

    #[test]
    fn one_verse_stays_unnamed() {
        assert_eq!(
            tidy("\n\nJesus loves me\nthis I know\n\n").lyrics,
            "Jesus loves me\nthis I know"
        );
    }

    #[test]
    fn keeps_indian_joiners_and_drops_invisible_spaces() {
        let song = tidy("എന്\u{200d}റെ\u{200b} ദൈവം\u{a0}നല്ലവൻ");
        assert_eq!(song.lyrics, "എന്\u{200d}റെ ദൈവം നല്ലവൻ");
    }
}
