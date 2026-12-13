//! Writing song lyrics in the scripts of India in English letters, the way
//! song sheets do: நன்றி → "Nandri", இயேசு ராஜா → "Yesu Raaja",
//! यीशु मसीह → "Yeeshu Maseeh", എന്റെ ദൈവം → "Ente Daivam".
//!
//! This is a practical spelling for singing along, not a scholarly
//! transliteration: no accents, `aa` / `ee` / `oo` for long vowels inside a
//! word, and each language's sounds where its letters do not say them:
//!
//! - **Tamil** letters stand for more than one sound, so the spelling
//!   follows the sound: க is `k` at the start of a word and `g` between
//!   vowels, ச is `s` or `ch`, ன்ற is `ndr`, ற்ற is `tr`, ழ is `zh`.
//! - **Hindi, Marathi, Punjabi, Gujarati and Bengali** leave out the silent
//!   vowel that the script writes but nobody says: नाम is `naam`,
//!   करना is `karna`, परमेश्वर is `parmeshwar`.
//! - **Malayalam** ends a word on a virama with `u` (ഒന്ന് → `onnu`), and
//!   writes ന്റ as `nt` and റ്റ as `tt`.
//! - **Bengali and Assamese** write the inherent vowel as `o`.
//!
//! Text in any other script (English words, numbers, punctuation) is kept
//! as it is, and the first letter of each line is a capital.
//!
//! Every script of India that Unicode encodes in parallel blocks is covered:
//! Devanagari, Bengali/Assamese, Gurmukhi, Gujarati, Odia, Tamil, Telugu,
//! Kannada and Malayalam.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How a song's lines in the scripts of India are shown on its slides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "bindings.ts")]
pub enum Transliteration {
    /// As written.
    #[default]
    Off,
    /// Each line, then the same line in English letters under it.
    Below,
    /// In English letters instead of the original script.
    Instead,
}

/// Applies a [`Transliteration`] to lyrics or slide text, line by line.
/// Lines with no letters of the scripts of India (English lines, section
/// tags such as `[Chorus]`, blank lines) are left exactly as they are.
pub fn apply(text: &str, mode: Transliteration) -> String {
    if mode == Transliteration::Off || !has_indic(text) {
        return text.to_owned();
    }
    let mut out: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !has_indic(line) {
            out.push(line.to_owned());
            continue;
        }
        let latin = to_latin(line);
        match mode {
            Transliteration::Below => {
                out.push(line.to_owned());
                out.push(latin);
            }
            Transliteration::Instead | Transliteration::Off => out.push(latin),
        }
    }
    out.join("\n")
}

/// Whether the text has any letter of the scripts of India.
pub fn has_indic(text: &str) -> bool {
    text.chars()
        .any(|c| script_of(c).is_some() && letter_offset(c).is_some())
}

/// One line (or any text) in English letters. See the module docs.
pub fn to_latin(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut word: Vec<char> = Vec::new();
    let mut word_script: Option<Script> = None;

    let flush = |word: &mut Vec<char>, script: &mut Option<Script>, out: &mut String| {
        if let Some(s) = script.take() {
            out.push_str(&word_to_latin(word, s));
        }
        word.clear();
    };

    for c in text.chars() {
        let script = script_of(c);
        let joiner = matches!(c, '\u{200C}' | '\u{200D}');
        match script {
            Some(s) if letter_offset(c).is_some() => {
                if word_script.is_some_and(|current| current != s) {
                    flush(&mut word, &mut word_script, &mut out);
                }
                word_script = Some(s);
                word.push(c);
            }
            _ if joiner && word_script.is_some() => word.push(c),
            _ => {
                flush(&mut word, &mut word_script, &mut out);
                if let Some(digit) = indic_digit(c) {
                    out.push(digit);
                } else if matches!(c, '\u{0964}' | '\u{0965}') {
                    // Danda and double danda: the end of a line or verse.
                } else if !joiner {
                    out.push(c);
                }
            }
        }
    }
    flush(&mut word, &mut word_script, &mut out);
    capitalize_first(&tidy_spaces(&out))
}

// ── Scripts ──────────────────────────────────────────────────────────────

/// The scripts of India, in Unicode block order (0x0900 + 0x80 × index).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Script {
    Devanagari,
    Bengali,
    Gurmukhi,
    Gujarati,
    Odia,
    Tamil,
    Telugu,
    Kannada,
    Malayalam,
}

impl Script {
    /// Whether the script's inherent vowel is often silent, and left out
    /// where it is (the "schwa deletion" of Hindi and its neighbours).
    fn drops_silent_vowel(self) -> bool {
        matches!(
            self,
            Script::Devanagari | Script::Gurmukhi | Script::Gujarati | Script::Bengali
        )
    }

    /// The scripts of South India, where त-like letters are `th` and a
    /// final anusvara is `m`.
    fn southern(self) -> bool {
        matches!(
            self,
            Script::Tamil | Script::Telugu | Script::Kannada | Script::Malayalam
        )
    }

    /// The inherent vowel, as written in English letters.
    fn inherent(self) -> &'static str {
        if self == Script::Bengali { "o" } else { "a" }
    }
}

fn script_of(c: char) -> Option<Script> {
    let code = u32::from(c);
    if !(0x0900..0x0D80).contains(&code) {
        return None;
    }
    Some(match (code - 0x0900) / 0x80 {
        0 => Script::Devanagari,
        1 => Script::Bengali,
        2 => Script::Gurmukhi,
        3 => Script::Gujarati,
        4 => Script::Odia,
        5 => Script::Tamil,
        6 => Script::Telugu,
        7 => Script::Kannada,
        _ => Script::Malayalam,
    })
}

/// The character's position in its block (the same for the same letter in
/// every script: க, क, క are all 0x15), for letters and signs; `None` for
/// digits and dandas.
fn letter_offset(c: char) -> Option<u32> {
    let code = u32::from(c);
    script_of(c)?;
    let offset = code & 0x7F;
    if (0x66..=0x6F).contains(&offset) || matches!(code, 0x0964 | 0x0965) {
        return None;
    }
    Some(offset)
}

fn indic_digit(c: char) -> Option<char> {
    script_of(c)?;
    let offset = u32::from(c) & 0x7F;
    (0x66..=0x6F)
        .contains(&offset)
        .then(|| char::from_digit(offset - 0x66, 10))
        .flatten()
}

// ── Reading a word into syllables ────────────────────────────────────────

/// A consonant: its offset, and whether a nukta follows it (ज़ = z).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Consonant {
    offset: u32,
    nukta: bool,
}

/// The vowel of a syllable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Vowel {
    /// The script's own vowel, written by no sign (क = ka).
    Inherent,
    /// A vowel sign or a vowel letter, by the offset of its vowel letter
    /// (ा and आ are both 0x06).
    Sign(u32),
    /// None: the consonant ends in a virama, or is a chillu.
    Killed,
    /// The inherent vowel, left out because nobody says it.
    Silent,
}

/// One syllable (akshara): consonants, a vowel, and what follows it.
#[derive(Clone, Debug)]
struct Syllable {
    consonants: Vec<Consonant>,
    vowel: Vowel,
    /// Anusvara, Gurmukhi tippi or bindi: `n`, or `m` where it is said so.
    nasal: bool,
    /// Chandrabindu: the vowel is nasal, always written `n`.
    chandrabindu: bool,
    visarga: bool,
    /// Gurmukhi addak: the first consonant is doubled.
    doubled: bool,
    /// A Malayalam chillu (ൻ, or ന്‍ with a joiner): a final consonant
    /// with no `u` after it.
    chillu: bool,
}

impl Syllable {
    fn new(consonants: Vec<Consonant>, vowel: Vowel) -> Self {
        Self {
            consonants,
            vowel,
            nasal: false,
            chandrabindu: false,
            visarga: false,
            doubled: false,
            chillu: false,
        }
    }
}

/// Reads a word of one script into syllables.
fn syllables(word: &[char], script: Script) -> Vec<Syllable> {
    let mut out: Vec<Syllable> = Vec::new();
    let mut addak = false;

    for &c in word {
        if c == '\u{200D}' {
            // Virama + ZWJ is the old way to write a Malayalam chillu.
            if let Some(last) = out.last_mut()
                && last.vowel == Vowel::Killed
            {
                last.chillu = true;
            }
            continue;
        }
        if c == '\u{200C}' {
            continue;
        }
        let Some(offset) = letter_offset(c) else {
            continue;
        };
        match (script, offset) {
            // Gurmukhi tippi and addak.
            (Script::Gurmukhi, 0x70) => set_nasal(&mut out),
            (Script::Gurmukhi, 0x71) => addak = true,
            // Gurmukhi vowel bearers ੲ and ੳ: a vowel sign follows.
            (Script::Gurmukhi, 0x72) => out.push(Syllable::new(Vec::new(), Vowel::Sign(0x07))),
            (Script::Gurmukhi, 0x73) => out.push(Syllable::new(Vec::new(), Vowel::Sign(0x09))),
            // Assamese ৰ and ৱ, Odia ୱ: consonants outside the shared table.
            (Script::Bengali | Script::Odia, 0x70 | 0x71) => {
                push_consonant(
                    &mut out,
                    Consonant {
                        offset,
                        nukta: false,
                    },
                    &mut addak,
                );
            }
            // Malayalam chillus ൺ ൻ ർ ൽ ൾ ൿ.
            (Script::Malayalam, 0x7A..=0x7F) => {
                let base = match offset {
                    0x7A => 0x23,
                    0x7B => 0x28,
                    0x7C => 0x30,
                    0x7D => 0x32,
                    0x7E => 0x33,
                    _ => 0x15,
                };
                push_consonant(
                    &mut out,
                    Consonant {
                        offset: base,
                        nukta: false,
                    },
                    &mut addak,
                );
                if let Some(last) = out.last_mut() {
                    last.vowel = Vowel::Killed;
                    last.chillu = true;
                }
            }
            // Bengali khanda ta (ৎ): a final t.
            (Script::Bengali, 0x4E) => {
                push_consonant(
                    &mut out,
                    Consonant {
                        offset: 0x24,
                        nukta: false,
                    },
                    &mut addak,
                );
                if let Some(last) = out.last_mut() {
                    last.vowel = Vowel::Killed;
                }
            }
            (_, 0x01) => {
                if let Some(last) = out.last_mut() {
                    last.chandrabindu = true;
                }
            }
            (_, 0x02) => set_nasal(&mut out),
            (_, 0x03) => {
                if let Some(last) = out.last_mut() {
                    last.visarga = true;
                }
            }
            // Vowel letters.
            (_, 0x04..=0x14) | (_, 0x60 | 0x61) => {
                let vowel = if offset == 0x05 {
                    Vowel::Inherent
                } else {
                    Vowel::Sign(offset)
                };
                out.push(Syllable::new(Vec::new(), vowel));
            }
            // Consonants, including the extra ones at 0x58–0x5F (क़, ड़, য়).
            (_, 0x15..=0x39) | (_, 0x58..=0x5F) => {
                push_consonant(
                    &mut out,
                    Consonant {
                        offset,
                        nukta: false,
                    },
                    &mut addak,
                );
            }
            (_, 0x3C) => {
                if let Some(consonant) = out.last_mut().and_then(|s| s.consonants.last_mut()) {
                    consonant.nukta = true;
                }
            }
            // Vowel signs.
            (_, 0x3E..=0x4C) | (_, 0x62 | 0x63) => {
                let letter = if offset >= 0x62 {
                    offset - 0x02
                } else {
                    offset - 0x38
                };
                if let Some(last) = out.last_mut() {
                    last.vowel = match (last.vowel, letter) {
                        // Tamil and Malayalam two-part o: ெ + ா, ே + ா.
                        (Vowel::Sign(0x0E), 0x06) => Vowel::Sign(0x12),
                        (Vowel::Sign(0x0F), 0x06) => Vowel::Sign(0x13),
                        _ => Vowel::Sign(letter),
                    };
                } else {
                    out.push(Syllable::new(Vec::new(), Vowel::Sign(letter)));
                }
            }
            // Virama.
            (_, 0x4D) => {
                if let Some(last) = out.last_mut() {
                    last.vowel = Vowel::Killed;
                }
            }
            // Length marks: the au of Tamil ௌ and Malayalam ൗ.
            (_, 0x57) => {
                if let Some(last) = out.last_mut() {
                    last.vowel = Vowel::Sign(0x14);
                }
            }
            _ => {}
        }
    }
    out
}

fn set_nasal(out: &mut [Syllable]) {
    if let Some(last) = out.last_mut() {
        last.nasal = true;
    }
}

/// A consonant after a virama joins the previous syllable's cluster
/// (क् + ष = क्ष); otherwise it starts a syllable.
fn push_consonant(out: &mut Vec<Syllable>, consonant: Consonant, addak: &mut bool) {
    if let Some(last) = out.last_mut()
        && last.vowel == Vowel::Killed
        && !last.chillu
        && !last.consonants.is_empty()
    {
        last.consonants.push(consonant);
        last.vowel = Vowel::Inherent;
        return;
    }
    let mut syllable = Syllable::new(vec![consonant], Vowel::Inherent);
    syllable.doubled = std::mem::take(addak);
    out.push(syllable);
}

/// Leaves out inherent vowels nobody says (Hindi and its neighbours):
/// always at the end of a word of two or more syllables (नाम → naam), and in
/// the middle between a vowel and a consonant that has a vowel of its own
/// (करना → karna). A final vowel after ya, ra or va in a cluster stays
/// (धन्य → dhanya, मित्र → mitra, সর্ব → sorbo).
fn drop_silent_vowels(syllables: &mut [Syllable], script: Script) {
    let count = syllables.len();
    if count < 2 {
        return;
    }
    let last = &mut syllables[count - 1];
    let keeps_final = last.consonants.len() > 1
        && last.consonants.last().is_some_and(|c| {
            matches!(c.offset, 0x2F | 0x30 | 0x35)
                    // Bengali writes v with ব.
                    || (script == Script::Bengali && c.offset == 0x2C)
        });
    if last.vowel == Vowel::Inherent
        && !last.consonants.is_empty()
        && !last.nasal
        && !last.chandrabindu
        && !last.visarga
        && !keeps_final
    {
        last.vowel = Vowel::Silent;
    }
    for index in (1..count - 1).rev() {
        let sounded = |vowel: Vowel| matches!(vowel, Vowel::Inherent | Vowel::Sign(_));
        let candidate = &syllables[index];
        if candidate.vowel == Vowel::Inherent
            && candidate.consonants.len() == 1
            && !candidate.nasal
            && !candidate.chandrabindu
            && !candidate.visarga
            && sounded(syllables[index - 1].vowel)
            && !syllables[index + 1].consonants.is_empty()
            && sounded(syllables[index + 1].vowel)
        {
            syllables[index].vowel = Vowel::Silent;
        }
    }
}

// ── Writing a word in English letters ────────────────────────────────────

/// What came just before a consonant, for the sound rules of Tamil.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Before {
    WordStart,
    Vowel,
    Consonant(u32),
}

fn word_to_latin(word: &[char], script: Script) -> String {
    let mut parts = syllables(word, script);
    if script.drops_silent_vowel() {
        drop_silent_vowels(&mut parts, script);
    }

    let mut out = String::new();
    let count = parts.len();
    let mut before = Before::WordStart;

    for (index, syllable) in parts.iter().enumerate() {
        let final_syllable = index + 1 == count;
        let consonants = &syllable.consonants;
        for (position, consonant) in consonants.iter().enumerate() {
            let next = consonants
                .get(position + 1)
                .copied()
                .or_else(|| {
                    // A consonant ending a syllable with no vowel is followed
                    // by the next syllable's first consonant.
                    (syllable.vowel == Vowel::Killed && position + 1 == consonants.len())
                        .then(|| {
                            parts
                                .get(index + 1)
                                .and_then(|s| s.consonants.first().copied())
                        })
                        .flatten()
                })
                .map(|c| c.offset);
            let in_cluster = position > 0;
            let mut sound = consonant_sound(script, *consonant, before, next, in_cluster);
            if position == 0 && syllable.doubled {
                let first: String = sound.chars().take(1).collect();
                sound = format!("{first}{sound}");
            }
            out.push_str(&sound);
            before = Before::Consonant(consonant.offset);
        }

        let next_offset = parts
            .get(index + 1)
            .and_then(|s| s.consonants.first())
            .map(|c| c.offset);
        match syllable.vowel {
            Vowel::Inherent => out.push_str(script.inherent()),
            Vowel::Sign(letter) => out.push_str(vowel_sound(script, letter, final_syllable)),
            Vowel::Killed => {
                // Malayalam: a word ending on a virama is said with a short u.
                if script == Script::Malayalam && final_syllable && !syllable.chillu {
                    out.push('u');
                }
            }
            Vowel::Silent => {}
        }
        if matches!(syllable.vowel, Vowel::Inherent | Vowel::Sign(_)) {
            before = Before::Vowel;
        }
        if syllable.nasal {
            out.push_str(nasal_sound(script, next_offset, final_syllable));
        } else if syllable.chandrabindu {
            out.push('n');
        }
        if syllable.visarga {
            out.push('h');
        }
    }

    // Tamil writes Yesu as இயேசு: the leading i is not said.
    if script == Script::Tamil && out.starts_with("iy") && out.len() > 3 {
        out.remove(0);
    }
    out
}

fn vowel_sound(script: Script, letter: u32, final_syllable: bool) -> &'static str {
    match letter {
        0x05 => script.inherent(),
        0x06 => {
            if final_syllable {
                "a"
            } else {
                "aa"
            }
        }
        0x07 => "i",
        0x08 => {
            if final_syllable {
                "i"
            } else {
                "ee"
            }
        }
        0x09 => "u",
        0x0A => {
            if final_syllable {
                "u"
            } else {
                "oo"
            }
        }
        // Vocalic r: kri in Hindi, Punjabi and Bengali; kru elsewhere.
        0x0B | 0x60 => match script {
            Script::Devanagari | Script::Gurmukhi | Script::Bengali => "ri",
            _ => "ru",
        },
        0x0C | 0x61 => "li",
        0x0D..=0x0F => "e",
        0x10 => "ai",
        0x11..=0x13 => "o",
        0x14 => "au",
        _ => "",
    }
}

fn nasal_sound(script: Script, next: Option<u32>, final_syllable: bool) -> &'static str {
    match next {
        // Before p, ph, b, bh, m.
        Some(0x2A..=0x2E) => "m",
        Some(_) => {
            if script == Script::Bengali {
                "ng"
            } else {
                "n"
            }
        }
        None if final_syllable && (script.southern() || script == Script::Odia) => "m",
        None if script == Script::Bengali => "ng",
        None => "n",
    }
}

/// The English letters for one consonant.
fn consonant_sound(
    script: Script,
    consonant: Consonant,
    before: Before,
    next: Option<u32>,
    in_cluster: bool,
) -> String {
    let Consonant { offset, nukta } = consonant;

    if script == Script::Tamil {
        return tamil_sound(offset, before, next).to_owned();
    }
    if script == Script::Malayalam {
        match (offset, before, next) {
            // റ്റ is tt, ന്റ is nt.
            (0x31, _, Some(0x31)) => return "t".into(),
            (0x31, Before::Consonant(0x31 | 0x28 | 0x29), _) => return "t".into(),
            (0x1E, _, Some(0x1E)) => return "n".into(),
            (0x19, _, Some(0x19)) => return "n".into(),
            (0x19, Before::Consonant(0x19), _) => return "g".into(),
            _ => {}
        }
    }
    // ङ before k, kh, g, gh is just n (ঙ্ক → nk).
    if offset == 0x19 && matches!(next, Some(0x15..=0x18)) {
        return "n".into();
    }
    // ज्ञ: gy in the north, gn in the south.
    if offset == 0x1E && before == Before::Consonant(0x1C) {
        return if script.southern() {
            "n".into()
        } else {
            "y".into()
        };
    }
    if offset == 0x1C && next == Some(0x1E) {
        return "g".into();
    }

    if nukta {
        let sound = match offset {
            0x15 => Some("q"),
            0x16 => Some("kh"),
            0x17 => Some("gh"),
            0x1C => Some("z"),
            0x21 => Some("r"),
            0x22 => Some("rh"),
            0x2B => Some("f"),
            0x2F => Some("y"),
            _ => None,
        };
        if let Some(sound) = sound {
            return sound.into();
        }
    }

    let sound = match (script, offset) {
        (Script::Bengali, 0x2F) | (Script::Odia, 0x2F) => {
            if in_cluster {
                "y"
            } else {
                "j"
            }
        }
        (Script::Bengali, 0x70) => "r",
        (Script::Bengali | Script::Odia, 0x71) => "w",
        (Script::Bengali, 0x1E) => "n",
        (Script::Bengali, 0x2C) => {
            if in_cluster && before != Before::Consonant(0x30) {
                "w"
            } else {
                "b"
            }
        }
        (s, 0x24 | 0x25) if s.southern() => "th",
        (_, 0x35) if in_cluster && before != Before::Consonant(0x30) => "w",
        (s, 0x1E) if s.southern() => "nj",
        (_, offset) => base_sound(offset),
    };
    // A doubled aspirate is written once with its first letter doubled:
    // त्थ, த்த → tth.
    if next == Some(offset) && sound.len() == 2 && sound.ends_with('h') {
        return sound[..1].to_owned();
    }
    sound.to_owned()
}

fn base_sound(offset: u32) -> &'static str {
    match offset {
        0x15 => "k",
        0x16 => "kh",
        0x17 => "g",
        0x18 => "gh",
        0x19 => "ng",
        0x1A => "ch",
        0x1B => "chh",
        0x1C => "j",
        0x1D => "jh",
        0x1E => "ny",
        0x1F => "t",
        0x20 => "th",
        0x21 => "d",
        0x22 => "dh",
        0x23 => "n",
        0x24 => "t",
        0x25 => "th",
        0x26 => "d",
        0x27 => "dh",
        0x28 | 0x29 => "n",
        0x2A => "p",
        0x2B => "ph",
        0x2C => "b",
        0x2D => "bh",
        0x2E => "m",
        0x2F => "y",
        0x30 | 0x31 => "r",
        0x32 | 0x33 => "l",
        0x34 => "zh",
        0x35 => "v",
        0x36 | 0x37 => "sh",
        0x38 => "s",
        0x39 => "h",
        0x58 => "q",
        0x59 => "kh",
        0x5A => "gh",
        0x5B => "z",
        0x5C => "r",
        0x5D => "rh",
        0x5E => "f",
        0x5F => "y",
        _ => "",
    }
}

/// Tamil has one letter for k and g, one for ch, s and j, and so on: the
/// sound depends on where the letter is.
fn tamil_sound(offset: u32, before: Before, next: Option<u32>) -> &'static str {
    use Before::{Consonant as After, Vowel as AfterVowel, WordStart};
    match offset {
        // க: k, but g between vowels and after ங.
        0x15 => match (before, next) {
            (_, Some(0x15)) => "k",
            (AfterVowel | After(0x19), _) => "g",
            _ => "k",
        },
        // ங: n before க (எங்கள் → engal).
        0x19 => {
            if next == Some(0x15) {
                "n"
            } else {
                "ng"
            }
        }
        // ச: s at the start and between vowels, j after ஞ, ch when doubled.
        0x1A => match (before, next) {
            (_, Some(0x1A)) => "",
            (After(0x1A), _) => "ch",
            (After(0x1E), _) => "j",
            (WordStart | AfterVowel, _) => "s",
            _ => "ch",
        },
        // ஞ: nj, or n before ச (மஞ்சள் → manjal).
        0x1E => {
            if next == Some(0x1A) {
                "n"
            } else {
                "nj"
            }
        }
        // ட: d, but t at the start and when doubled.
        0x1F => match (before, next) {
            (_, Some(0x1F)) | (After(0x1F), _) | (WordStart, _) => "t",
            _ => "d",
        },
        // த: th, tth when doubled.
        0x24 => {
            if next == Some(0x24) {
                "t"
            } else {
                "th"
            }
        }
        // ப: p, but b between vowels and after a nasal (அன்பு → anbu).
        0x2A => match (before, next) {
            (_, Some(0x2A)) | (After(0x2A), _) => "p",
            (AfterVowel | After(0x2E | 0x28 | 0x29 | 0x23), _) => "b",
            _ => "p",
        },
        // ற: r, tr when doubled, dr after ன (நன்றி → nandri).
        0x31 => match (before, next) {
            (_, Some(0x31)) => "t",
            (After(0x28 | 0x29), _) => "dr",
            _ => "r",
        },
        other => base_sound(other),
    }
}

// ── Tidying ──────────────────────────────────────────────────────────────

fn tidy_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == ' ' && out.ends_with(' ') {
            continue;
        }
        out.push(c);
    }
    out.trim_end().to_owned()
}

fn capitalize_first(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut done = false;
    for c in text.chars() {
        if !done && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            done = true;
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latin(text: &str) -> String {
        to_latin(text)
    }

    #[test]
    fn tamil_as_song_sheets_spell_it() {
        assert_eq!(latin("நன்றி"), "Nandri");
        assert_eq!(latin("நன்றி நன்றி நன்றி"), "Nandri nandri nandri");
        assert_eq!(latin("இயேசு"), "Yesu");
        assert_eq!(latin("ஆராதனை"), "Aaraathanai");
        assert_eq!(latin("தேவன்"), "Thevan");
        assert_eq!(latin("அன்பு"), "Anbu");
        assert_eq!(latin("எங்கள்"), "Engal");
        assert_eq!(latin("வெற்றி"), "Vetri");
        assert_eq!(latin("பாடல்"), "Paadal");
        assert_eq!(latin("மஞ்சள்"), "Manjal");
        assert_eq!(latin("சந்தோஷம்"), "Santhosham");
        assert_eq!(latin("பச்சை"), "Pachai");
        assert_eq!(latin("துதி"), "Thuthi");
        assert_eq!(latin("ஸ்தோத்திரம்"), "Sthotthiram");
        assert_eq!(latin("தமிழ்"), "Thamizh");
        assert_eq!(latin("நம்பிக்கை"), "Nambikkai");
        assert_eq!(latin("ஜெபம்"), "Jebam");
        assert_eq!(latin("காப்பாற்றும்"), "Kaappaatrum");
    }

    #[test]
    fn hindi_leaves_out_the_silent_vowel() {
        assert_eq!(latin("यीशु मसीह"), "Yeeshu maseeh");
        assert_eq!(latin("प्रभु"), "Prabhu");
        assert_eq!(latin("नाम"), "Naam");
        assert_eq!(latin("तेरा नाम"), "Tera naam");
        assert_eq!(latin("करना"), "Karna");
        assert_eq!(latin("धन्यवाद"), "Dhanyavaad");
        assert_eq!(latin("परमेश्वर"), "Parmeshwar");
        assert_eq!(latin("आराधना"), "Aaraadhna");
        assert_eq!(latin("जय"), "Jay");
        assert_eq!(latin("स्वर्ग"), "Swarg");
        assert_eq!(latin("मैं"), "Main");
        assert_eq!(latin("ज़िन्दगी"), "Zindagi");
        assert_eq!(latin("ज्ञान"), "Gyaan");
        assert_eq!(latin("कृपा"), "Kripa");
    }

    #[test]
    fn the_other_languages_of_india() {
        // Malayalam
        assert_eq!(latin("എന്റെ ദൈവം"), "Ente daivam");
        assert_eq!(latin("ഒന്ന്"), "Onnu");
        assert_eq!(latin("യേശു"), "Yeshu");
        assert_eq!(latin("ഞാൻ"), "Njaan");
        assert_eq!(latin("ഞാന്‍"), "Njaan");
        // Telugu and Kannada
        assert_eq!(latin("యేసు క్రీస్తు"), "Yesu kreesthu");
        assert_eq!(latin("స్తుతి"), "Sthuthi");
        assert_eq!(latin("కృప"), "Krupa");
        assert_eq!(latin("ಯೇಸು"), "Yesu");
        assert_eq!(latin("ಸ್ತೋತ್ರ"), "Sthothra");
        // Bengali and Assamese
        assert_eq!(latin("যীশু"), "Jeeshu");
        assert_eq!(latin("আমার"), "Aamaar");
        assert_eq!(latin("তাঁর"), "Taanr");
        assert_eq!(latin("সর্ব"), "Sorbo");
        // Punjabi and Gujarati
        assert_eq!(latin("ਯਿਸੂ ਮਸੀਹ"), "Yisu maseeh");
        assert_eq!(latin("ਸੱਚ"), "Sacch");
        assert_eq!(latin("ઈસુ"), "Eesu");
        // Marathi and Odia
        assert_eq!(latin("येशू"), "Yeshu");
        assert_eq!(latin("ପ୍ରଭୁ"), "Prabhu");
        assert_eq!(latin("ତାହାଙ୍କ"), "Taahaanka");
        assert_eq!(latin("ହଁ"), "Han");
        assert_eq!(latin("सर्वांना"), "Sarvaanna");
    }

    #[test]
    fn keeps_english_numbers_and_punctuation() {
        assert_eq!(latin("நன்றி, Lord!"), "Nandri, Lord!");
        assert_eq!(latin("Hallelujah"), "Hallelujah");
        assert_eq!(latin("भजन १२३।"), "Bhajan 123");
    }

    #[test]
    fn applies_line_by_line() {
        let lyrics = "நன்றி நன்றி\nThank you Lord\n\nஇயேசு";
        assert_eq!(apply(lyrics, Transliteration::Off), lyrics);
        assert_eq!(
            apply(lyrics, Transliteration::Below),
            "நன்றி நன்றி\nNandri nandri\nThank you Lord\n\nஇயேசு\nYesu"
        );
        assert_eq!(
            apply(lyrics, Transliteration::Instead),
            "Nandri nandri\nThank you Lord\n\nYesu"
        );
        assert_eq!(
            apply("[Chorus]\nAmazing grace", Transliteration::Below),
            "[Chorus]\nAmazing grace"
        );
    }
}
